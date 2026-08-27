use std::alloc::{GlobalAlloc, Layout, System, handle_alloc_error};

/// A backwards Vec -- this is almost crucial for quickly emitting WASM files, as it allows for zero-cost size extraction
///   and plays incredibly nicely with LEB128, which may encode such sizes with variable bytes.
/// The point of this vector is to be able to push any type easily as well.
pub struct BVec<A: GlobalAlloc = System> {
    ptr: *mut u8,
    len: usize,
    capacity: usize,
    alloc: A,
}

impl BVec<System> {
    #[inline(always)]
    pub const fn new() -> BVec {
        BVec {
            // We create a non-null value for this solely so empty slices can be made
            ptr: 1 as *mut u8,
            len: 0,
            capacity: 0,
            alloc: System,
        }
    }
}

impl<A: GlobalAlloc> BVec<A> {
    /// Creates a new `BVec` with a provided allocator.
    #[inline(always)]
    pub const fn new_with_alloc(alloc: A) -> BVec<A> {
        BVec {
            ptr: 1 as *mut u8,
            len: 0,
            capacity: 0,
            alloc,
        }
    }

    /// Returns the current length of the `BVec`.
    #[inline(always)]
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns the current capacity of the `BVec`.
    #[inline(always)]
    pub const fn capacity(&self) -> usize {
        self.capacity
    }

    /// Pushes a single byte to the front of the allocated vector.
    pub fn push(&mut self, value: u8) {
        let new_len = self.len + 1;

        if new_len > self.capacity {
            // Update the capacity to fit!
            let new_capacity = (self.capacity * 3 / 2).max(new_len);
            // SAFETY: Unless `self.capacity * 3` overflows, which should literally never happen reasonably,
            //           this value will always be >= self.capacity
            unsafe { self.grow(new_capacity) };
        }

        // SAFETY: The only way for this operation to give a pointer not residing in our provided memory range is:
        //         - new_len == 0:            This is impossible unless `self.len + 1` overflows, which is absurd
        //         - self.capacity < new_len: This cannot happen due to the previous check which allocates more
        //                                      memory in this exact situation, guaranteeing that we have
        //                                      a great enough capacity for the new length
        unsafe {
            let cur_ptr = self.ptr.add(self.capacity - new_len);
            *cur_ptr = value;
        };

        // Update the length!
        self.len = new_len;
    }

    /// Pushes an entire slice to the front of the allocated vector.
    /// This means it's pushed in "backwards" order, compared to if you just repeatedly used `push`.
    ///
    /// For example, if a `BVec` held the data `[3, 2, 1]` and you performed `vec.extend_from_slice(&[4, 5, 6])`,
    ///   it would become `[4, 5, 6, 3, 2, 1]` (when reading forwards rather than backwards).
    pub fn extend_from_slice(&mut self, slice: &[u8]) {
        if slice.len() == 0 {
            // Don't do any work in this case
            // The compiler should be able to optimize this check away in most cases
            return;
        }

        let new_len = self.len + slice.len();

        if new_len > self.capacity {
            // Update the capacity to fit!
            let new_capacity = (self.capacity * 3 / 2).max(new_len);
            // SAFETY: Unless `self.capacity * 3` overflows, which should literally never happen reasonably,
            //           this value will always be >= self.capacity
            unsafe { self.grow(new_capacity) };
        }

        // SAFETY: See `push` for why `self.ptr.add` is safe here
        // SAFETY: If these pointers were overlapping then that means someone's managed to make a slice which
        //           refers to uninitialized memory and are attempting to push it. Which is not really our problem
        unsafe {
            let cur_ptr = self.ptr.add(self.capacity - new_len);
            let slice_ptr = slice.as_ptr();
            std::ptr::copy_nonoverlapping(slice_ptr, cur_ptr, slice.len());
        };

        // Update the length!
        self.len = new_len;
    }

    /// Increases the current capacity of the vector and copies.
    /// The `new_capacity` is required to be >= the current capacity, or else arbitrary memory could get overwritten.
    pub unsafe fn grow(&mut self, new_capacity: usize) {
        // SAFETY: Whatever is calling this should guarentee `new_capacity >= self.capacity`

        // We really don't need more than an align of 1 for the purposes of individual bytes
        let new_layout = Layout::from_size_align(new_capacity, 1).unwrap();
        let new_ptr = unsafe { self.alloc.alloc(new_layout) };

        if new_ptr == std::ptr::null_mut() {
            handle_alloc_error(new_layout);
        }

        // Perform the realloc based on the end! (Which is in reality closest to the start of the allocation)
        if self.len == 0 {
            // Nothing to copy over! Exit early!
            self.ptr = new_ptr;
            self.capacity = new_capacity;
            return;
        }

        // SAFETY: This new pointer will be guarenteed to be either within the range we have allocated,
        //           or it will be at the very end of this range, only if the length is currently 0.
        //         In the case the length is 0 we've already exited, so this issue will not occur.
        let old_end_ptr = unsafe { self.ptr.add(self.capacity - self.len) };
        let new_end_ptr = unsafe { new_ptr.add(new_capacity - self.len) };

        // SAFETY: We can guarentee that:
        //         1. The pointers are from separate allocations and therefore will not be overlapping
        //         2. Neither pointer is null (if `self.ptr` was null, `self.len` would be 0, therefore we would've exited)
        //         3. Both pointers are aligned (because they're of bytes)
        unsafe { std::ptr::copy_nonoverlapping(old_end_ptr, new_end_ptr, self.len) };

        // Update the pointer and capacity!
        self.ptr = new_ptr;
        self.capacity = new_capacity;
    }

    pub const fn as_slice(&self) -> &[u8] {
        unsafe {
            // SAFETY: See `push` for why `self.ptr.add` is safe here in the general case.
            //         In this specific one, we either haven't pushed anything, or our length and capacity are 0,
            //           in which case this will still point to the start of the data which works fine
            //         That is, if we haven't done anything, our length will be 0 and our pointer will be nonzero,
            //           meaning we do *technically* meet the requirements, even if not in a nice way.
            //
            //         Furthermore, we cannot get an out of bounds read here without modifying the vector,
            //           which should be unable to occur while this reference exists.
            let cur_ptr = self.ptr.add(self.capacity - self.len);
            std::slice::from_raw_parts(cur_ptr, self.len)
        }
    }

    pub const fn as_mut_slice(&mut self) -> &mut [u8] {
        unsafe {
            // SAFETY: Like with `as_slice`, we could not write out of bounds without modifying the vector content,
            //           which should be impossible so long as the reference exists!
            let cur_ptr = self.ptr.add(self.capacity - self.len);
            std::slice::from_raw_parts_mut(cur_ptr, self.len)
        }
    }
}

impl<A: GlobalAlloc> AsRef<[u8]> for BVec<A> {
    fn as_ref(&self) -> &[u8] {
        self.as_slice()
    }
}

impl<A: GlobalAlloc> AsMut<[u8]> for BVec<A> {
    fn as_mut(&mut self) -> &mut [u8] {
        self.as_mut_slice()
    }
}

impl<A: GlobalAlloc> std::ops::Deref for BVec<A> {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        self.as_slice()
    }
}

impl<A: GlobalAlloc> std::ops::DerefMut for BVec<A> {
    fn deref_mut(&mut self) -> &mut [u8] {
        self.as_mut_slice()
    }
}
