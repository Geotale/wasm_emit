use crate::backwards_vec::BVec;

/// Implements `value`
mod macro_wrapper {
    macro_rules! impl_enum_discriminant {
        ($impl_type:ident, $repr_type:ty) => {
            impl $impl_type {
                /// Extracts the enum discriminant value for an `Opcode`
                pub fn discriminant(&self) -> $repr_type {
                    // SAFETY: Because each of these use `repr(T)`, their layout is repr(C).
                    // This means to get the type `T` discriminant, we read the first field,
                    // being that which can be found at the pointer itself
                    unsafe { *(self as *const _ as *const $repr_type) }
                }
            }
        };

        // So annoying that this basically has to be copy-pasted it seems.
        ($impl_type:ident < $( $gen:tt ),+ >, $repr_type:ty) => {
            impl<$($gen,)+> $impl_type<$($gen,)+> {
                /// Extracts the enum discriminant value for an `Opcode`
                pub fn discriminant(&self) -> $repr_type {
                    // SAFETY: Because each of these use `repr(T)`, their layout is repr(C).
                    // This means to get the type `T` discriminant, we read the first field,
                    // being that which can be found at the pointer itself
                    unsafe { *(self as *const _ as *const $repr_type) }
                }
            }
        };
    }

    pub(crate) use impl_enum_discriminant;
}
pub(crate) use macro_wrapper::*;

// We assume the maximum total possible integer is a u128!
const TOTAL_MAX_UNSIGNED_LEB128_SIZE: usize = ((u128::BITS + 6) / 7) as usize;
const TOTAL_MAX_SIGNED_LEB128_SIZE: usize = ((u128::BITS + 7) / 7) as usize;

/// Pushes an unsigned LEB128 value in a BVec.
#[inline(always)]
pub fn push_unsigned_leb128<T>(mut value: T, vec: &mut BVec)
where
    T: std::ops::Shr<Output = T>
        + std::ops::BitAnd<Output = T>
        + std::cmp::PartialEq
        + Copy
        + From<u8>,
    u8: TryFrom<T>,
{
    let mut result_arr = [0; TOTAL_MAX_UNSIGNED_LEB128_SIZE];
    let mut cur_len = 0;

    loop {
        // SAFETY: The only way this fails is if you implement a custom type
        //         which is smaller than a u8 then pass that into this function, which this library does not do.
        //         There is no reason to do so when building a WASM file in the first place.
        let byte = unsafe { (value & T::from(0x7fu8)).try_into().unwrap_unchecked() };
        value = value >> T::from(0x07u8);

        if value == T::from(0u8) {
            // No more data, push the byte and leave!
            result_arr[cur_len] = byte;
            cur_len += 1;
            break;
        } else {
            // More data, so push the byte and the hi bit and continue!
            result_arr[cur_len] = byte | 0x80;
            cur_len += 1;
        }
    }

    vec.extend_from_slice(&result_arr[0..cur_len]);
}

/// Pushes a signed LEB128 value in a Vec<u8>.
#[inline(always)]
pub fn push_signed_leb128<T>(mut value: T, vec: &mut BVec)
where
    T: std::ops::Shr<Output = T>
        + std::ops::BitAnd<Output = T>
        + std::cmp::PartialEq
        + Copy
        + From<i8>,
    u8: TryFrom<T>,
{
    // SAFETY: We only read up to `cur_len` bits -- because of this we can guarentee the slice at the end
    //           doesn't read any uninitialized data.
    let mut result_arr = [0; TOTAL_MAX_SIGNED_LEB128_SIZE];
    let mut cur_len = 0;

    loop {
        // SAFETY: See comment in `push_unsigned_leb128`
        let byte = unsafe { (value & T::from(0x7fi8)).try_into().unwrap_unchecked() };
        value = value >> T::from(0x07i8);

        let sign_bit = byte & 0x40;

        if (value == T::from(-1i8) && sign_bit != 0x00)
            || (value == T::from(0i8) && sign_bit == 0x00)
        {
            // No more data (including the sign!), push the byte and leave!
            result_arr[cur_len] = byte;
            cur_len += 1;
            break;
        } else {
            // More data, so push the byte and the hi bit and continue!
            result_arr[cur_len] = byte | 0x80;
            cur_len += 1;
        }
    }

    vec.extend_from_slice(&result_arr[0..cur_len]);
}

/// A variation of `push_signed_leb128` which works properly on unsigned values.
#[inline(always)]
pub fn push_unsigned_as_signed_leb128<T>(mut value: T, vec: &mut BVec)
where
    T: std::ops::Shr<Output = T>
        + std::ops::BitAnd<Output = T>
        + std::cmp::PartialEq
        + Copy
        + From<u8>,
    u8: TryFrom<T>,
{
    let mut result_arr = [0; TOTAL_MAX_SIGNED_LEB128_SIZE];
    let mut cur_len = 0;

    loop {
        // SAFETY: See comment in `push_unsigned_leb128`
        let byte = unsafe { (value & T::from(0x7fu8)).try_into().unwrap_unchecked() };
        value = value >> T::from(0x07u8);

        let sign_bit = byte & 0x40;
        if value == T::from(0u8) && sign_bit == 0x00 {
            // No more data (including the sign!), push the byte and leave!
            result_arr[cur_len] = byte;
            cur_len += 1;
            break;
        } else {
            // More data, so push the byte and the hi bit and continue!
            result_arr[cur_len] = byte | 0x80;
            cur_len += 1;
        }
    }

    vec.extend_from_slice(&result_arr[0..cur_len]);
}
