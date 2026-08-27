use crate::backwards_vec::BVec;
use crate::common::{
    impl_enum_discriminant, push_signed_leb128, push_unsigned_as_signed_leb128,
    push_unsigned_leb128,
};
use crate::encoding::opcodes::Opcode;

/// A trait which means that you can easily push the bytes from its form to a resulting vector.
/// This trait is *not* implemented for integer types, because it would be vague. The only time
///   this would really be relevant is for vectors of integers, which instead get their own
///   uniquely-named function.
pub trait PushBytes {
    fn push_bytes(&self, vec: &mut BVec);
}
pub trait ByteSize {
    fn byte_size(&self) -> usize;
}

mod macro_wrapper {
    macro_rules! copy_push_bytes {
        ($impl_type:ident) => {
            impl PushBytes for $impl_type {
                fn push_bytes(&self, vec: &mut BVec) {
                    self.push_bytes(vec);
                }
            }
        };
        // Support for lifetimes
        ($impl_type:ident < $( $gen:tt ),+ >) => {
            impl<$($gen,)+> PushBytes for $impl_type<$($gen,)+> {
                fn push_bytes(&self, vec: &mut BVec) {
                    self.push_bytes(vec);
                }
            }
        };
    }

    macro_rules! copy_byte_size {
        ($impl_type:ident) => {
            impl ByteSize for $impl_type {
                fn byte_size(&self) -> usize {
                    self.byte_size()
                }
            }
        };
        // Support for lifetimes
        ($impl_type:ident < $( $gen:tt ),+ >) => {
            impl<$($gen,)+> ByteSize for $impl_type<$($gen,)+> {
                fn byte_size(&self) -> usize {
                    self.byte_size()
                }
            }
        };
    }

    pub(crate) use copy_byte_size;
    pub(crate) use copy_push_bytes;
}
pub(crate) use macro_wrapper::*;

/// A trait which simply states the ability to push an unsigned LEB128 byte counterpart of oneself.
/// Although this can be implemented for more complex types, it's intended to be used simply for individual integers.
pub trait PushUnsignedLeb128 {
    fn push_unsigned_leb128(&self, vec: &mut BVec);
}

macro_rules! copy_push_unsigned_leb128 {
    ($impl_type:ty) => {
        impl PushUnsignedLeb128 for $impl_type {
            fn push_unsigned_leb128(&self, vec: &mut BVec) {
                push_unsigned_leb128(*self, vec);
            }
        }
    };
}

/// The signed counterpart of `PushUnsignedLeb128`, with the similar expectations, except with signed LEB128 encoding.
pub trait PushSignedLeb128 {
    fn push_signed_leb128(&self, vec: &mut BVec);
}

macro_rules! copy_push_signed_leb128 {
    ($impl_type:ty) => {
        impl PushSignedLeb128 for $impl_type {
            fn push_signed_leb128(&self, vec: &mut BVec) {
                push_signed_leb128(*self, vec);
            }
        }
    };
}

// Implement the common default functions for builtin integers
copy_push_unsigned_leb128!(u8);
copy_push_unsigned_leb128!(u16);
copy_push_unsigned_leb128!(u32);
copy_push_unsigned_leb128!(u64);
copy_push_unsigned_leb128!(u128);
copy_push_unsigned_leb128!(usize);

copy_push_signed_leb128!(i8);
copy_push_signed_leb128!(i16);
copy_push_signed_leb128!(i32);
copy_push_signed_leb128!(i64);
copy_push_signed_leb128!(i128);
copy_push_signed_leb128!(isize);

// u8 and i8 could technically just be `push_bytes` as is, because they're literally bytes,
//   but it's better to instead implement it on the vector type itself so we can use the raw slices

// Contrary to pushing LEB128 values, we actually handle the implementation here
// This is because it's just less convenient to have them as generic functions
/// Trait which means a value can have its unsigned and signed representations when encoded as LEB128 decoded.
pub trait UnsignedLeb128Size {
    const MAX_UNSIGNED_LEB128_SIZE: usize;
    fn unsigned_leb128_size(&self) -> usize;
}

/// The signed counterpart of `UnsignedLeb128Size`, with the similar expectations, except with signed LEB128 encoding.
pub trait SignedLeb128Size {
    const MAX_SIGNED_LEB128_SIZE: usize;
    fn signed_leb128_size(&self) -> usize;
}

macro_rules! unsigned_leb128_size {
    ($impl_type:ty) => {
        impl UnsignedLeb128Size for $impl_type {
            const MAX_UNSIGNED_LEB128_SIZE: usize = ((Self::BITS + 6) / 7) as usize;

            fn unsigned_leb128_size(&self) -> usize {
                if *self == 0 {
                    1
                } else {
                    ((Self::BITS + 6 - self.leading_zeros()) / 7) as usize
                }
            }
        }

        // We actually DO want to implement the signed variation of this as well, just
        //   without negative checks
        impl SignedLeb128Size for $impl_type {
            const MAX_SIGNED_LEB128_SIZE: usize = ((Self::BITS + 7) / 7) as usize;

            fn signed_leb128_size(&self) -> usize {
                if *self == 0 {
                    1
                } else {
                    ((Self::BITS + 7 - self.leading_zeros()) / 7) as usize
                }
            }
        }
    };
}

unsigned_leb128_size!(u8);
unsigned_leb128_size!(u16);
unsigned_leb128_size!(u32);
unsigned_leb128_size!(u64);
unsigned_leb128_size!(u128);
unsigned_leb128_size!(usize);

macro_rules! signed_leb128_size {
    ($impl_type:ty) => {
        impl SignedLeb128Size for $impl_type {
            const MAX_SIGNED_LEB128_SIZE: usize = ((Self::BITS + 7) / 7) as usize;

            fn signed_leb128_size(&self) -> usize {
                if *self == 0 {
                    1
                } else if *self < 0 {
                    ((Self::BITS + 7 - (*self + 1).leading_ones()) / 7) as usize
                } else {
                    ((Self::BITS + 7 - self.leading_zeros()) / 7) as usize
                }
            }
        }
    };
}

signed_leb128_size!(i8);
signed_leb128_size!(i16);
signed_leb128_size!(i32);
signed_leb128_size!(i64);
signed_leb128_size!(i128);

// The types making up opcodes
pub type DataIdx = u32;
pub type ElemIdx = u32;
pub type FieldIdx = u32;
pub type FuncIdx = u32;
pub type GlobalIdx = u32;
pub type LabelIdx = u32;
pub type LaneIdx = u8;
pub type LocalIdx = u32;

// Only one memory is allowed currently, so any `MemIdx` should have a value of 0
pub type MemIdx = u32;

pub type TableIdx = u32;
pub type TagIdx = u32;
pub type TypeIdx = u32;

/// Represents a numeric type in WASM.
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum NumType {
    I32 = -0x01,
    I64 = -0x02,
    F32 = -0x03,
    F64 = -0x04,
}

/// Represents an abstract heap type in WASM.
/// Only available with the garbage collection proposal.
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum AbsHeapType {
    Exn = -0x17,
    Array = -0x16,
    Struct = -0x15,
    I31 = -0x14,
    Eq = -0x13,
    Any = -0x12,
    Extern = -0x11,
    Func = -0x10,
    HeapNone = -0x0f,
    NoExtern = -0x0e,
    NoFunc = -0x0d,
    NoExn = -0x0c,
}

/// Represents either a positive or zero type index or a negative abstract heap type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HeapType {
    // Either negative (type) or a type index
    Ht(AbsHeapType),
    Idx(u32),
}

impl HeapType {
    pub fn push_bytes(&self, vec: &mut BVec) {
        match self {
            Self::Ht(abs_heap_type) => push_signed_leb128(abs_heap_type.clone() as i8, vec),
            Self::Idx(idx) => push_unsigned_as_signed_leb128(*idx, vec),
        }
    }

    pub fn byte_size(&self) -> usize {
        match self {
            Self::Ht(_abs_heap_type) => 1,
            Self::Idx(idx) => idx.signed_leb128_size(),
        }
    }
}
copy_push_bytes!(HeapType);

/// Represents a reftype in the WASM documentation.
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum RefType {
    RefNull(HeapType) = -0x1d,
    Ref(HeapType) = -0x1c,

    // AbsHeapType
    Exn = -0x17,
    Array = -0x16,
    Struct = -0x15,
    I31 = -0x14,
    Eq = -0x13,
    Any = -0x12,
    Extern = -0x11,
    Func = -0x10,
    HeapNone = -0x0f,
    NoExtern = -0x0e,
    NoFunc = -0x0d,
    NoExn = -0x0c,
}
impl_enum_discriminant!(RefType, i8);

impl RefType {
    pub fn push_bytes(&self, vec: &mut BVec) {
        let value = self.discriminant();

        match self {
            Self::RefNull(heap_type) | Self::Ref(heap_type) => heap_type.push_bytes(vec),
            _ => {}
        }
        push_signed_leb128(value, vec);
    }

    pub fn byte_size(&self) -> usize {
        self.discriminant().signed_leb128_size()
            + match self {
                Self::RefNull(heap_type) | Self::Ref(heap_type) => heap_type.byte_size(),
                _ => 0,
            }
    }
}
copy_push_bytes!(RefType);
copy_byte_size!(RefType);

macro_rules! impl_push_index_with_ref_byte_size {
    ($impl_type:ident) => {
        impl $impl_type {
            pub fn push_bytes(&self, vec: &mut BVec) {
                let value = self.discriminant();

                match self {
                    // Indices push their signed positive or 0 value
                    Self::Idx(idx) => push_signed_leb128(*idx as i64, vec),
                    // References push their HeapType
                    Self::RefNull(heap_type) | Self::Ref(heap_type) => {
                        heap_type.push_bytes(vec);
                        push_signed_leb128(value, vec);
                    }
                    // Everything else pushes their signed negative value
                    _ => push_signed_leb128(value, vec),
                }
            }
        }
        copy_push_bytes!($impl_type);

        impl $impl_type {
            pub fn byte_size(&self) -> usize {
                match self {
                    // Indices push their signed positive or 0 value
                    Self::Idx(idx) => idx.unsigned_leb128_size(),
                    // References push their HeapType
                    Self::RefNull(heap_type) | Self::Ref(heap_type) => 1 + heap_type.byte_size(),
                    // Everything else pushes their signed negative value
                    _ => 1,
                }
            }
        }
        copy_byte_size!($impl_type);
    };
}

/// Represents a negative value type, or a positive or zero type index.
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum ValType {
    // Type index
    Idx(u32) = 0x00,

    // NumType
    I32 = -0x01,
    I64 = -0x02,
    F32 = -0x03,
    F64 = -0x04,

    // VecType
    V128 = -0x05,

    // RefType
    RefNull(HeapType) = -0x1d,
    Ref(HeapType) = -0x1c,

    // AbsHeapType
    Exn = -0x17,
    Array = -0x16,
    Struct = -0x15,
    I31 = -0x14,
    Eq = -0x13,
    Any = -0x12,
    Extern = -0x11,
    Func = -0x10,
    HeapNone = -0x0f,
    NoExtern = -0x0e,
    NoFunc = -0x0d,
    NoExn = -0x0c,
}
impl_enum_discriminant!(ValType, i8);
impl_push_index_with_ref_byte_size!(ValType);

/// Represents a negative storage type, or a positive or zero type index.
/// This is just ValType with I8 and I16 included.
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum StorageType {
    // Type index
    Idx(u32) = 0x00,

    // NumType
    I32 = -0x01,
    I64 = -0x02,
    F32 = -0x03,
    F64 = -0x04,

    // PackedType
    I16 = -0x08,
    I8 = -0x09,

    // VecType
    V128 = -0x05,

    // RefType
    RefNull(HeapType) = -0x1d,
    Ref(HeapType) = -0x1c,

    // AbsHeapType
    Exn = -0x17,
    Array = -0x16,
    Struct = -0x15,
    I31 = -0x14,
    Eq = -0x13,
    Any = -0x12,
    Extern = -0x11,
    Func = -0x10,
    HeapNone = -0x0f,
    NoExtern = -0x0e,
    NoFunc = -0x0d,
    NoExn = -0x0c,
}
impl_enum_discriminant!(StorageType, i8);
impl_push_index_with_ref_byte_size!(StorageType);

/// Represents a block type, being negative for native types, or otherwise a type index.
/// This enum is just ValType with `None`
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum BlockType {
    Idx(u32) = 0x00,

    // None
    None = -0x40,

    // NumType
    I32 = -0x01,
    I64 = -0x02,
    F32 = -0x03,
    F64 = -0x04,

    // VecType
    V128 = -0x05,

    // RefType
    RefNull(HeapType) = -0x1d,
    Ref(HeapType) = -0x1c,

    // AbsHeapType
    Exn = -0x17,
    Array = -0x16,
    Struct = -0x15,
    I31 = -0x14,
    Eq = -0x13,
    Any = -0x12,
    Extern = -0x11,
    Func = -0x10,
    HeapNone = -0x0f,
    NoExtern = -0x0e,
    NoFunc = -0x0d,
    NoExn = -0x0c,
}
impl_enum_discriminant!(BlockType, i8);
impl_push_index_with_ref_byte_size!(BlockType);

/// Represents a catch handler type, which is part of TryTable instructions.
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CatchHandler {
    Catch(TagIdx, LabelIdx) = 0x00,
    CatchRef(TagIdx, LabelIdx) = 0x01,
    CatchAll(LabelIdx) = 0x02,
    CatchAllRef(LabelIdx) = 0x03,
}
impl_enum_discriminant!(CatchHandler, u8);

impl CatchHandler {
    pub fn push_bytes(&self, vec: &mut BVec) {
        vec.push(self.discriminant());

        match self {
            Self::Catch(tag, label) | Self::CatchRef(tag, label) => {
                push_unsigned_leb128(*label, vec);
                push_unsigned_leb128(*tag, vec);
            }
            Self::CatchAll(label) | Self::CatchAllRef(label) => {
                push_unsigned_leb128(*label, vec);
            }
        }
    }

    pub fn byte_size(&self) -> usize {
        match self {
            Self::Catch(tag, label) | Self::CatchRef(tag, label) => {
                1 + tag.unsigned_leb128_size() + label.unsigned_leb128_size()
            }
            Self::CatchAll(label) | Self::CatchAllRef(label) => 1 + label.unsigned_leb128_size(),
        }
    }
}
copy_push_bytes!(CatchHandler);
copy_byte_size!(CatchHandler);

/// Represents an argument in memory -- for WASM32 `offset` should only be 32-bit in reality.
/// The `u32` alignments are log2 of the true alignment, and must be less than 0x40.
/// For example, a byte align is represented as 0x00, and a u32 alignment is represented a 0x04.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MemArg {
    NoMemIdx(u32, u64),
    MemIdx(u32, MemIdx, u64),
}

impl MemArg {
    pub fn push_bytes(&self, vec: &mut BVec) {
        match self {
            MemArg::NoMemIdx(align, offset) => {
                push_unsigned_leb128(*offset, vec);
                push_unsigned_leb128(*align, vec);
            }
            MemArg::MemIdx(align, idx, offset) => {
                push_unsigned_leb128(*offset, vec);
                push_unsigned_leb128(*idx, vec);
                // Add a hi bit
                push_unsigned_leb128(*align + 0x40, vec);
            }
        }
    }

    pub fn byte_size(&self) -> usize {
        match self {
            MemArg::NoMemIdx(align, offset) => {
                align.unsigned_leb128_size() + offset.unsigned_leb128_size()
            }
            MemArg::MemIdx(align, idx, offset) => {
                (align + 0x40).unsigned_leb128_size()
                    + idx.unsigned_leb128_size()
                    + offset.unsigned_leb128_size()
            }
        }
    }
}
copy_push_bytes!(MemArg);
copy_byte_size!(MemArg);

/// A generic wrapper for either a slice or a vector, to not require extra unnecessary heap allocation work,
///   but also not use generics to make code which may use this code more flexible.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VecType<'a, T> {
    Slice(&'a [T]),
    Vec(Vec<T>),
}

impl<'a, T> VecType<'a, T> {
    /// Gets the length of this `VecType`!
    pub fn len(&self) -> usize {
        match &self {
            Self::Vec(elems) => elems.len(),
            Self::Slice(elems) => elems.len(),
        }
    }
}

impl<'a, T: PushBytes> VecType<'a, T> {
    /// Pushes the length of this `VecType` followed by pushing each individual value.
    pub fn push_bytes(&self, vec: &mut BVec) {
        fn push_slice<T: PushBytes>(slice: &[T], vec: &mut BVec) {
            let mut idx = slice.len();
            while idx != 0 {
                idx -= 1;
                slice[idx].push_bytes(vec);
            }

            push_unsigned_leb128(slice.len(), vec);
        }

        match &self {
            Self::Vec(elems) => push_slice(elems.as_slice(), vec),
            Self::Slice(elems) => push_slice(elems, vec),
        }
    }

    /// Pushes only the values of the VecType.
    /// This is important when pushing `Expr`s as they just use `Opcode::End`, rather than a byte length.
    pub fn push_no_len(&self, vec: &mut BVec) {
        fn push_slice<T: PushBytes>(slice: &[T], vec: &mut BVec) {
            let mut idx = slice.len();
            while idx != 0 {
                idx -= 1;
                slice[idx].push_bytes(vec);
            }
        }

        match &self {
            Self::Vec(elems) => push_slice(elems.as_slice(), vec),
            Self::Slice(elems) => push_slice(elems, vec),
        }
    }
}
impl<'a, T: PushBytes> PushBytes for VecType<'a, T> {
    fn push_bytes(&self, vec: &mut BVec) {
        self.push_bytes(vec);
    }
}

impl<'a, T: ByteSize> VecType<'a, T> {
    pub fn byte_size(&self) -> usize {
        fn slice_size<T: ByteSize>(slice: &[T]) -> usize {
            let mut count = (slice.len() as u32).unsigned_leb128_size();
            for elem in slice {
                count += elem.byte_size();
            }
            count
        }

        match &self {
            Self::Vec(elems) => slice_size(elems.as_slice()),
            Self::Slice(elems) => slice_size(elems),
        }
    }

    pub fn byte_size_no_len(&self) -> usize {
        fn slice_size<T: ByteSize>(slice: &[T]) -> usize {
            let mut count = 0;
            for elem in slice {
                count += elem.byte_size();
            }
            count
        }

        match &self {
            Self::Vec(elems) => slice_size(elems.as_slice()),
            Self::Slice(elems) => slice_size(elems),
        }
    }
}
impl<'a, T: ByteSize> ByteSize for VecType<'a, T> {
    fn byte_size(&self) -> usize {
        self.byte_size()
    }
}

// Unsigned and signed LEB128 options to remove ambiguity for integer types!
impl<'a, T: PushUnsignedLeb128> VecType<'a, T> {
    pub fn push_unsigned_leb128(&self, vec: &mut BVec) {
        fn push_slice<T: PushUnsignedLeb128>(slice: &[T], vec: &mut BVec) {
            let mut idx = slice.len();
            while idx != 0 {
                idx -= 1;
                slice[idx].push_unsigned_leb128(vec);
            }

            push_unsigned_leb128(slice.len(), vec);
        }

        match &self {
            Self::Vec(elems) => push_slice(elems.as_slice(), vec),
            Self::Slice(elems) => push_slice(elems, vec),
        }
    }
}
impl<'a, T: PushUnsignedLeb128> PushUnsignedLeb128 for VecType<'a, T> {
    fn push_unsigned_leb128(&self, vec: &mut BVec) {
        self.push_unsigned_leb128(vec);
    }
}

impl<'a, T: UnsignedLeb128Size> VecType<'a, T> {
    pub fn unsigned_leb128_size(&self) -> usize {
        fn slice_size<T: UnsignedLeb128Size>(slice: &[T]) -> usize {
            let mut count = (slice.len() as u32).unsigned_leb128_size();
            for elem in slice {
                count += elem.unsigned_leb128_size();
            }
            count
        }

        match &self {
            Self::Vec(elems) => slice_size(elems.as_slice()),
            Self::Slice(elems) => slice_size(elems),
        }
    }
}
impl<'a, T: UnsignedLeb128Size> UnsignedLeb128Size for VecType<'a, T> {
    // We do not want this to be pushed by any means
    const MAX_UNSIGNED_LEB128_SIZE: usize = 0;

    fn unsigned_leb128_size(&self) -> usize {
        self.unsigned_leb128_size()
    }
}

impl<'a, T: PushSignedLeb128> VecType<'a, T> {
    pub fn push_signed_leb128(&self, vec: &mut BVec) {
        fn push_slice<T: PushSignedLeb128>(slice: &[T], vec: &mut BVec) {
            let mut idx = slice.len();
            while idx != 0 {
                idx -= 1;
                slice[idx].push_signed_leb128(vec);
            }

            push_unsigned_leb128(slice.len(), vec);
        }

        match &self {
            Self::Vec(elems) => push_slice(elems.as_slice(), vec),
            Self::Slice(elems) => push_slice(elems, vec),
        }
    }
}
impl<'a, T: PushSignedLeb128> PushSignedLeb128 for VecType<'a, T> {
    fn push_signed_leb128(&self, vec: &mut BVec) {
        self.push_signed_leb128(vec);
    }
}

impl<'a, T: SignedLeb128Size> VecType<'a, T> {
    pub fn signed_leb128_size(&self) -> usize {
        fn slice_size<T: SignedLeb128Size>(slice: &[T]) -> usize {
            let mut count = (slice.len() as u32).unsigned_leb128_size();
            for elem in slice {
                count += elem.signed_leb128_size();
            }
            count
        }

        match &self {
            Self::Vec(elems) => slice_size(elems.as_slice()),
            Self::Slice(elems) => slice_size(elems),
        }
    }
}
impl<'a, T: SignedLeb128Size> SignedLeb128Size for VecType<'a, T> {
    const MAX_SIGNED_LEB128_SIZE: usize = 0;

    fn signed_leb128_size(&self) -> usize {
        self.signed_leb128_size()
    }
}

// Special case u8, we can just `extend_from_slice`
impl<'a> VecType<'a, u8> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        match &self {
            Self::Vec(elems) => {
                vec.extend_from_slice(elems.as_slice());
                push_unsigned_leb128(elems.len(), vec);
            }
            Self::Slice(elems) => {
                vec.extend_from_slice(elems);
                push_unsigned_leb128(elems.len(), vec);
            }
        }
    }

    pub fn push_no_len(&self, vec: &mut BVec) {
        match &self {
            Self::Vec(elems) => vec.extend_from_slice(elems.as_slice()),
            Self::Slice(elems) => vec.extend_from_slice(elems),
        }
    }

    pub fn byte_size(&self) -> usize {
        let len = match &self {
            Self::Vec(elems) => elems.len(),
            Self::Slice(elems) => elems.len(),
        };
        len + len.unsigned_leb128_size()
    }
}
impl<'a> PushBytes for VecType<'a, u8> {
    fn push_bytes(&self, vec: &mut BVec) {
        self.push_bytes(vec);
    }
}
impl<'a> ByteSize for VecType<'a, u8> {
    fn byte_size(&self) -> usize {
        self.byte_size()
    }
}

/// Similarly to VecType, this implements a name -- a UTF-8 encoded string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NameType<'a> {
    Str(&'a str),
    String(String),
}

impl<'a> NameType<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        match &self {
            Self::Str(value) => {
                let bytes = value.as_bytes();
                vec.extend_from_slice(bytes);
                push_unsigned_leb128(bytes.len(), vec);
            }
            Self::String(value) => {
                let bytes = value.as_bytes();
                vec.extend_from_slice(bytes);
                push_unsigned_leb128(bytes.len(), vec);
            }
        }
    }

    pub fn byte_size(&self) -> usize {
        match &self {
            Self::Str(value) => {
                let bytes = value.as_bytes();
                bytes.len() + bytes.len().unsigned_leb128_size()
            }
            Self::String(value) => {
                let bytes = value.as_bytes();
                bytes.len() + bytes.len().unsigned_leb128_size()
            }
        }
    }
}
copy_push_bytes!(NameType<'a>);

/// An expression used for initialization. In reality it's just a list of opcodes, ending in Opcode::End
#[derive(Clone, Debug, PartialEq)]
pub struct Expr<'a> {
    pub instrs: VecType<'a, Opcode<'a>>,
}

impl<'a> Expr<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        self.instrs.push_no_len(vec);
    }
    pub fn byte_size(&self) -> usize {
        self.instrs.byte_size_no_len()
    }
}
copy_push_bytes!(Expr<'a>);
copy_byte_size!(Expr<'a>);

/// A field type, used for representing the fields of arrays and structs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldType {
    pub storage: StorageType,
    pub is_mut: bool,
}

impl FieldType {
    pub fn push_bytes(&self, vec: &mut BVec) {
        self.storage.push_bytes(vec);
        vec.push(self.is_mut as u8);
    }

    pub fn byte_size(&self) -> usize {
        1 + self.storage.byte_size()
    }
}
copy_push_bytes!(FieldType);
copy_byte_size!(FieldType);

/// A type which represents the parameters and result values of a function.
pub type ResultType<'a> = VecType<'a, ValType>;

// This would be more accurate as `ArrayType(FieldType)`, but ArrayType doesn't have any special behavior either
pub type ArrayType = FieldType;
// Similarly to `ArrayType`, there's no real reason `StructType` needs to be anything more than a type alias
pub type StructType<'a> = VecType<'a, FieldType>;

/// A type that holds all parameters and return types of a function!
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FuncType<'a> {
    pub param_types: ResultType<'a>,
    pub result_types: ResultType<'a>,
}

impl<'a> FuncType<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        self.param_types.push_bytes(vec);
        self.result_types.push_bytes(vec);
    }

    pub fn byte_size(&self) -> usize {
        self.param_types.byte_size() + self.result_types.byte_size()
    }
}
copy_push_bytes!(FuncType<'a>);
copy_byte_size!(FuncType<'a>);

/// A composite type, being either an array, a struct, or a function!
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum CompType<'a> {
    Array(ArrayType) = -0x22,
    Struct(StructType<'a>) = -0x21,
    Func(FuncType<'a>) = -0x20,
}
impl_enum_discriminant!(CompType<'a>, i8);

impl<'a> CompType<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        match self {
            Self::Array(value) => value.push_bytes(vec),
            Self::Struct(value) => value.push_bytes(vec),
            Self::Func(value) => value.push_bytes(vec),
        }

        push_signed_leb128(self.discriminant(), vec);
    }

    pub fn byte_size(&self) -> usize {
        let body_size = match self {
            Self::Array(value) => value.byte_size(),
            Self::Struct(value) => value.byte_size(),
            Self::Func(value) => value.byte_size(),
        };

        self.discriminant().signed_leb128_size() + body_size
    }
}
copy_push_bytes!(CompType<'a>);
copy_byte_size!(CompType<'a>);

/// A subtype for a recursive type! If `SubFinal`, it cannot be recursed further.
/// If `SubFinalNone`, you are just providing a single, non-recursive type!
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum SubType<'a> {
    Sub(VecType<'a, TypeIdx>, CompType<'a>) = -0x30,
    SubFinal(VecType<'a, TypeIdx>, CompType<'a>) = -0x31,
    SubFinalNone(CompType<'a>) = 0x00,
}
impl_enum_discriminant!(SubType<'a>, i8);

impl<'a> SubType<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        match self {
            Self::Sub(types, comp_type) | Self::SubFinal(types, comp_type) => {
                comp_type.push_bytes(vec);
                types.push_unsigned_leb128(vec);
                push_signed_leb128(self.discriminant(), vec);
            }
            Self::SubFinalNone(comp_type) => comp_type.push_bytes(vec),
        }
    }

    pub fn byte_size(&self) -> usize {
        match self {
            Self::Sub(types, comp_type) | Self::SubFinal(types, comp_type) => {
                self.discriminant().signed_leb128_size()
                    + types.unsigned_leb128_size()
                    + comp_type.byte_size()
            }
            Self::SubFinalNone(comp_type) => comp_type.byte_size(),
        }
    }
}
copy_push_bytes!(SubType<'a>);
copy_byte_size!(SubType<'a>);

/// A recursive type! Can either by `One` (not recursive), or `Rec` (recursive!)
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum RecType<'a> {
    Rec(VecType<'a, SubType<'a>>) = -0x32,
    One(SubType<'a>),
}
impl_enum_discriminant!(RecType<'a>, i8);

impl<'a> RecType<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        let value = self.discriminant();

        match self {
            Self::Rec(rec) => {
                rec.push_bytes(vec);
                push_signed_leb128(value, vec);
            }
            Self::One(sub) => {
                sub.push_bytes(vec);
            }
        }
    }

    pub fn byte_size(&self) -> usize {
        match self {
            Self::Rec(rec) => self.discriminant().signed_leb128_size() + rec.byte_size(),
            Self::One(sub) => sub.byte_size(),
        }
    }
}
copy_push_bytes!(RecType<'a>);
copy_byte_size!(RecType<'a>);

/// Values representing at least the minimum, and potenitally the maximum size of something.
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Limits {
    Min32(u64) = 0x00,
    MinMax32(u64, u64) = 0x01,
    Min64(u64) = 0x04,
    MinMax64(u64, u64) = 0x05,
}
impl_enum_discriminant!(Limits, u8);

impl Limits {
    pub fn push_bytes(&self, vec: &mut BVec) {
        match self {
            Self::Min32(min) | Self::Min64(min) => {
                push_unsigned_leb128(*min, vec);
            }
            Self::MinMax32(min, max) | Self::MinMax64(min, max) => {
                push_unsigned_leb128(*max, vec);
                push_unsigned_leb128(*min, vec);
            }
        }

        vec.push(self.discriminant());
    }

    pub fn byte_size(&self) -> usize {
        1 + match self {
            Self::Min32(min) | Self::Min64(min) => min.unsigned_leb128_size(),
            Self::MinMax32(min, max) | Self::MinMax64(min, max) => {
                min.unsigned_leb128_size() + max.unsigned_leb128_size()
            }
        }
    }
}
copy_push_bytes!(Limits);
copy_byte_size!(Limits);

/// Declares a table type! This will provide its elements and the limits on its size!
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableType {
    pub el_type: RefType,
    pub limits: Limits,
}

impl TableType {
    pub fn push_bytes(&self, vec: &mut BVec) {
        self.el_type.push_bytes(vec);
        self.limits.push_bytes(vec);
    }

    pub fn byte_size(&self) -> usize {
        self.el_type.byte_size() + self.limits.byte_size()
    }
}
copy_push_bytes!(TableType);
copy_byte_size!(TableType);

/// Just some Limits, with the size representing the amount of memory in 64KiB pages.
pub type MemType = Limits;

/// Declares the type of a global! Namely, its actual value type, and if it's mutable or not!
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlobalType {
    pub global_type: ValType,
    pub is_mut: bool,
}

impl GlobalType {
    pub fn push_bytes(&self, vec: &mut BVec) {
        vec.push(self.is_mut as u8);
        self.global_type.push_bytes(vec);
    }

    pub fn byte_size(&self) -> usize {
        self.global_type.byte_size() + 1
    }
}
copy_push_bytes!(GlobalType);
copy_byte_size!(GlobalType);

/// Only stores a type index -- is its own struct because in reality a 0x00 is stored beforehand,
///   being a reserved byte which may be used in the future.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TagType {
    pub type_idx: TypeIdx,
}

impl TagType {
    pub fn push_bytes(&self, vec: &mut BVec) {
        push_unsigned_leb128(self.type_idx, vec);
    }

    pub fn byte_size(&self) -> usize {
        self.type_idx.unsigned_leb128_size()
    }
}
copy_push_bytes!(TagType);
copy_byte_size!(TagType);
