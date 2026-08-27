use crate::backwards_vec::BVec;
use crate::common::{impl_enum_discriminant, push_signed_leb128, push_unsigned_leb128};
use crate::encoding::types::*;

// NOTE: If instructions have multiple operands, the order in which they appear is equivalent to the order they are emitted
//       For example, br_table takes a VecType<'a, u32> and a u32 -- that being, the list of possible branches for the list,
//         then the default branch

const GC_STR_OPCODE_VALUE: u8 = 0xfb;
const FC_OPCODE_VALUE: u8 = 0xfc;
const SIMD_OPCODE_VALUE: u8 = 0xfd;
const THREAD_OPCODE_VALUE: u8 = 0xfe;

/// Opcodes from the Garbage Collection / String proposal!
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum GCStrOpcode {
    // 0xfb 0x__
    // GC
    StructNew(TypeIdx) = 0x00,
    StructNewDefault(TypeIdx) = 0x01,
    StructGet(TypeIdx, FieldIdx) = 0x02,
    StructGetS(TypeIdx, FieldIdx) = 0x03,
    StructGetU(TypeIdx, FieldIdx) = 0x04,
    StructSet(TypeIdx, FieldIdx) = 0x05,
    ArrayNew(TypeIdx) = 0x06,
    ArrayNewDefault(TypeIdx) = 0x07,
    ArrayNewFixed(TypeIdx, u32) = 0x08,
    ArrayNewData(TypeIdx, DataIdx) = 0x09,
    ArrayNewElem(TypeIdx, ElemIdx) = 0x0a,
    ArrayGet(TypeIdx) = 0x0b,
    ArrayGetS(TypeIdx) = 0x0c,
    ArrayGetU(TypeIdx) = 0x0d,
    ArraySet(TypeIdx) = 0x0e,
    ArrayLen = 0x0f,
    ArrayFill(TypeIdx) = 0x10,
    ArrayCopy(TypeIdx, TypeIdx) = 0x11,
    ArrayInitData(TypeIdx, DataIdx) = 0x12,
    ArrayInitElem(TypeIdx, ElemIdx) = 0x13,
    RefTest(HeapType) = 0x14,
    RefTestNull(HeapType) = 0x15,
    RefCast(HeapType) = 0x16,
    RefCastNull(HeapType) = 0x17,
    BrOnCast(LabelIdx) = 0x18,
    BrOnCastFail(LabelIdx) = 0x19,
    AnyConvertExtern = 0x1a,
    ExternConvertAny = 0x1b,
    RefI31 = 0x1c,
    I31GetS = 0x1d,
    I31GetU = 0x1e,

    // String reference types
    StringNewUtf8(u32) = 0x80,
    StringNewMtf16(u32) = 0x81,
    StringConst(u32) = 0x82,
    StringMeasureUtf8 = 0x83,
    StringMeasureMtf8 = 0x84,
    StringMeasureMtf16 = 0x85,
    StringEncodeUtf8(u32) = 0x86,
    StringEncodeMtf16(u32) = 0x87,
    StringConcat = 0x88,
    StringEq = 0x89,
    StringIsUsvSequence = 0x8a,
    StringNewLossyUtf8(u32) = 0x8b,
    StringNewMtf8(u32) = 0x8c,
    StringEncodeLossyUtf8(u32) = 0x8d,
    StringEncodeMtf8(u32) = 0x8e,
    StringAsMtf8 = 0x90,
    StringviewMtf8Advance = 0x91,
    StringviewMtf8EncodeUtf8(u32) = 0x92,
    StringviewMtf8Slice = 0x93,
    StringviewMtf8EncodeLossyUtf8(u32) = 0x94,
    StringviewMtf8EncodeMtf8(u32) = 0x95,
    StringAsMtf16 = 0x98,
    StringviewMtf16Length = 0x99,
    StringviewMtf16GetCodeunit = 0x9a,
    StringviewMtf16Encode(u32) = 0x9b,
    StringviewMtf16Slice = 0x9c,
    StringAsIter = 0xa0,
    StringviewIterNext = 0xa1,
    StringviewIterAdvance = 0xa2,
    StringviewIterRewind = 0xa3,
    StringviewIterSlice = 0xa4,
    StringNewUtf8Array = 0xb0,
    StringNewMtf16Array = 0xb1,
    StringEncodeUtf8Array = 0xb2,
    StringEncodeMtf16Array = 0xb3,
    StringNewLossyUtf8Array = 0xb4,
    StringNewMtf8Array = 0xb5,
    StringEncodeLossyUtf8Array = 0xb6,
    StringEncodeMtf8Array = 0xb7,
}
impl_enum_discriminant!(GCStrOpcode, u8);

impl GCStrOpcode {
    pub fn push_bytes(&self, vec: &mut BVec) {
        let subop = self.discriminant();

        match self {
            Self::StructNew(idx)
            | Self::StructNewDefault(idx)
            | Self::ArrayNew(idx)
            | Self::ArrayGet(idx)
            | Self::ArrayGetS(idx)
            | Self::ArrayGetU(idx)
            | Self::ArraySet(idx)
            | Self::ArrayFill(idx)
            | Self::BrOnCast(idx)
            | Self::BrOnCastFail(idx)
            | Self::StringNewUtf8(idx)
            | Self::StringNewMtf16(idx)
            | Self::StringConst(idx)
            | Self::StringEncodeUtf8(idx)
            | Self::StringEncodeMtf16(idx)
            | Self::StringNewLossyUtf8(idx)
            | Self::StringNewMtf8(idx)
            | Self::StringEncodeLossyUtf8(idx)
            | Self::StringEncodeMtf8(idx)
            | Self::StringviewMtf8EncodeUtf8(idx)
            | Self::StringviewMtf8EncodeLossyUtf8(idx)
            | Self::StringviewMtf8EncodeMtf8(idx)
            | Self::StringviewMtf16Encode(idx) => {
                // 0xfb subop typeidx
                // or more generally:
                // 0xfb subop i32
                push_unsigned_leb128(*idx, vec);
                vec.extend_from_slice(&[GC_STR_OPCODE_VALUE, subop]);
            }

            Self::StructGet(type_idx, idx2)
            | Self::StructGetS(type_idx, idx2)
            | Self::StructGetU(type_idx, idx2)
            | Self::StructSet(type_idx, idx2)
            | Self::ArrayNewFixed(type_idx, idx2)
            | Self::ArrayNewData(type_idx, idx2)
            | Self::ArrayNewElem(type_idx, idx2)
            | Self::ArrayCopy(type_idx, idx2)
            | Self::ArrayInitData(type_idx, idx2)
            | Self::ArrayInitElem(type_idx, idx2) => {
                // 0xfb subop typeidx i32
                // The last value is used for various purposes, but is generally another index
                push_unsigned_leb128(*idx2, vec);
                push_unsigned_leb128(*type_idx, vec);
                vec.extend_from_slice(&[GC_STR_OPCODE_VALUE, subop]);
            }

            _ => {
                // The remaining are just:
                // 0xfb subop
                vec.extend_from_slice(&[GC_STR_OPCODE_VALUE, subop]);
            }
        }
    }

    pub fn byte_size(&self) -> usize {
        match self {
            Self::StructNew(idx)
            | Self::StructNewDefault(idx)
            | Self::ArrayNew(idx)
            | Self::ArrayGet(idx)
            | Self::ArrayGetS(idx)
            | Self::ArrayGetU(idx)
            | Self::ArraySet(idx)
            | Self::ArrayFill(idx)
            | Self::BrOnCast(idx)
            | Self::BrOnCastFail(idx)
            | Self::StringNewUtf8(idx)
            | Self::StringNewMtf16(idx)
            | Self::StringConst(idx)
            | Self::StringEncodeUtf8(idx)
            | Self::StringEncodeMtf16(idx)
            | Self::StringNewLossyUtf8(idx)
            | Self::StringNewMtf8(idx)
            | Self::StringEncodeLossyUtf8(idx)
            | Self::StringEncodeMtf8(idx)
            | Self::StringviewMtf8EncodeUtf8(idx)
            | Self::StringviewMtf8EncodeLossyUtf8(idx)
            | Self::StringviewMtf8EncodeMtf8(idx)
            | Self::StringviewMtf16Encode(idx) => {
                // 0xfb subop typeidx
                // or more generally:
                // 0xfb subop i32
                2 + idx.unsigned_leb128_size()
            }

            Self::StructGet(type_idx, idx2)
            | Self::StructGetS(type_idx, idx2)
            | Self::StructGetU(type_idx, idx2)
            | Self::StructSet(type_idx, idx2)
            | Self::ArrayNewFixed(type_idx, idx2)
            | Self::ArrayNewData(type_idx, idx2)
            | Self::ArrayNewElem(type_idx, idx2)
            | Self::ArrayCopy(type_idx, idx2)
            | Self::ArrayInitData(type_idx, idx2)
            | Self::ArrayInitElem(type_idx, idx2) => {
                // 0xfb subop typeidx i32
                // The last value is used for various purposes, but is generally another index
                2 + type_idx.unsigned_leb128_size() + idx2.unsigned_leb128_size()
            }

            _ => {
                // The remaining are just:
                // 0xfb subop
                2
            }
        }
    }
}
copy_push_bytes!(GCStrOpcode);
copy_byte_size!(GCStrOpcode);

/// Opcodes from the Saturating Integer Truncation, Bulk Memory, and Reference Types proposals!
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FcOpcode {
    // 0xfc 0x__
    // FC opcode proposals (WASM 1.1)
    I32TruncSatF32S = 0x00,
    I32TruncSatF32U = 0x01,
    I32TruncSatF64S = 0x02,
    I32TruncSatF64U = 0x03,
    I64TruncSatF32S = 0x04,
    I64TruncSatF32U = 0x05,
    I64TruncSatF64S = 0x06,
    I64TruncSatF64U = 0x07,

    // Bulk memory operations
    MemoryInit(DataIdx, DataIdx) = 0x08,
    DataDrop(DataIdx) = 0x09,
    MemoryCopy(MemIdx, MemIdx) = 0x0a,
    MemoryFill(MemIdx) = 0x0b,
    TableInit(ElemIdx, TableIdx) = 0x0c,
    ElemDrop(ElemIdx) = 0x0d,
    TableCopy(TableIdx, TableIdx) = 0x0e,

    // Reference types
    TableGrow = 0x0f,
    TableSize = 0x10,
    TableFill = 0x11,
}
impl_enum_discriminant!(FcOpcode, u8);

impl FcOpcode {
    pub fn push_bytes(&self, vec: &mut BVec) {
        let subop = self.discriminant();

        match self {
            Self::MemoryInit(idx1, idx2)
            | Self::MemoryCopy(idx1, idx2)
            | Self::TableInit(idx1, idx2)
            | Self::TableCopy(idx1, idx2) => {
                // 0xfc subop idx idx
                // The indices vary very much per instruction, but the general theme is the same
                push_unsigned_leb128(*idx2, vec);
                push_unsigned_leb128(*idx1, vec);
                vec.extend_from_slice(&[FC_OPCODE_VALUE, subop]);
            }

            Self::DataDrop(idx) | Self::MemoryFill(idx) | Self::ElemDrop(idx) => {
                // 0xfc subop idx
                // The indices vary for every single one of these instructions
                push_unsigned_leb128(*idx, vec);
                vec.extend_from_slice(&[FC_OPCODE_VALUE, subop]);
            }

            _ => {
                // The remaining instructions don't have any other parts to their encoding!
                // 0xfc subop
                vec.extend_from_slice(&[FC_OPCODE_VALUE, subop]);
            }
        }
    }

    pub fn byte_size(&self) -> usize {
        match self {
            Self::MemoryInit(idx1, idx2)
            | Self::MemoryCopy(idx1, idx2)
            | Self::TableInit(idx1, idx2)
            | Self::TableCopy(idx1, idx2) => {
                // 0xfc subop idx idx
                // The indices vary very much per instruction, but the general theme is the same
                2 + idx1.unsigned_leb128_size() + idx2.unsigned_leb128_size()
            }

            Self::DataDrop(idx) | Self::MemoryFill(idx) | Self::ElemDrop(idx) => {
                // 0xfc subop idx
                // The indices vary for every single one of these instructions
                2 + idx.unsigned_leb128_size()
            }

            _ => {
                // The remaining instructions don't have any other parts to their encoding!
                // 0xfc subop
                2
            }
        }
    }
}
copy_push_bytes!(FcOpcode);
copy_byte_size!(FcOpcode);

/// Opcodes for the SIMD proposal!
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum SimdOpcode {
    // 0xfd 0x__
    // SIMD
    V128Load(MemArg) = 0x00,
    V128Load8x8S(MemArg) = 0x01,
    V128Load8x8U(MemArg) = 0x02,
    V128Load16x4S(MemArg) = 0x03,
    V128Load16x4U(MemArg) = 0x04,
    V128Load32x2S(MemArg) = 0x05,
    V128Load32x2U(MemArg) = 0x06,
    V128Load8Splat(MemArg) = 0x07,
    V128Load16Splat(MemArg) = 0x08,
    V128Load32Splat(MemArg) = 0x09,
    V128Load64Splat(MemArg) = 0x0a,
    V128Store(MemArg) = 0x0b,
    V128Const([u8; 16]) = 0x0c,
    I8x16Shuffle([LaneIdx; 16]) = 0x0d,
    I8x16Swizzle = 0x0e,
    I8x16Splat = 0x0f,
    I16x8Splat = 0x10,
    I32x4Splat = 0x11,
    I64x2Splat = 0x12,
    F32x4Splat = 0x13,
    F64x2Splat = 0x14,
    I8x16ExtractLaneS(LaneIdx) = 0x15,
    I8x16ExtractLaneU(LaneIdx) = 0x16,
    I8x16ReplaceLane(LaneIdx) = 0x17,
    I16x8ExtractLaneS(LaneIdx) = 0x18,
    I16x8ExtractLaneU(LaneIdx) = 0x19,
    I16x8ReplaceLane(LaneIdx) = 0x1a,
    I32x4ExtractLane(LaneIdx) = 0x1b,
    I32x4ReplaceLane(LaneIdx) = 0x1c,
    I64x2ExtractLane(LaneIdx) = 0x1d,
    I64x2ReplaceLane(LaneIdx) = 0x1e,
    F32x4ExtractLane(LaneIdx) = 0x1f,
    F32x4ReplaceLane(LaneIdx) = 0x20,
    F64x2ExtractLane(LaneIdx) = 0x21,
    F64x2ReplaceLane(LaneIdx) = 0x22,
    I8x16Eq = 0x23,
    I8x16Ne = 0x24,
    I8x16LtS = 0x25,
    I8x16LtU = 0x26,
    I8x16GtS = 0x27,
    I8x16GtU = 0x28,
    I8x16LeS = 0x29,
    I8x16LeU = 0x2a,
    I8x16GeS = 0x2b,
    I8x16GeU = 0x2c,
    I16x8Eq = 0x2d,
    I16x8Ne = 0x2e,
    I16x8LtS = 0x2f,
    I16x8LtU = 0x30,
    I16x8GtS = 0x31,
    I16x8GtU = 0x32,
    I16x8LeS = 0x33,
    I16x8LeU = 0x34,
    I16x8GeS = 0x35,
    I16x8GeU = 0x36,
    I32x4Eq = 0x37,
    I32x4Ne = 0x38,
    I32x4LtS = 0x39,
    I32x4LtU = 0x3a,
    I32x4GtS = 0x3b,
    I32x4GtU = 0x3c,
    I32x4LeS = 0x3d,
    I32x4LeU = 0x3e,
    I32x4GeS = 0x3f,
    I32x4GeU = 0x40,
    F32x4Eq = 0x41,
    F32x4Ne = 0x42,
    F32x4LtU = 0x43,
    F32x4GtU = 0x44,
    F32x4LeU = 0x45,
    F32x4GeU = 0x46,
    F64x4Eq = 0x47,
    F64x4Ne = 0x48,
    F64x4LtU = 0x49,
    F64x4GtU = 0x4a,
    F64x4LeU = 0x4b,
    F64x4GeU = 0x4c,
    V128Not = 0x4d,
    V128And = 0x4e,
    V128AndNot = 0x4f,
    V128Or = 0x50,
    V128Xor = 0x51,
    V128Bitselect = 0x52,
    V128AnyTrue = 0x53,
    V128Load8Lane(MemArg, LaneIdx) = 0x54,
    V128Load16Lane(MemArg, LaneIdx) = 0x55,
    V128Load32Lane(MemArg, LaneIdx) = 0x56,
    V128Load64Lane(MemArg, LaneIdx) = 0x57,
    V128Store8Lane(MemArg, LaneIdx) = 0x58,
    V128Store16Lane(MemArg, LaneIdx) = 0x59,
    V128Store32Lane(MemArg, LaneIdx) = 0x5a,
    V128Store64Lane(MemArg, LaneIdx) = 0x5b,
    V128Load32Zero(MemArg) = 0x5c,
    V128Load64Zero(MemArg) = 0x5d,
    F32x4DemoteF64x2Zero = 0x5e,
    F64x2PromoteLowF32x4 = 0x5f,
    I8x16Abs = 0x60,
    I8x16Neg = 0x61,
    I8x16Popcnt = 0x62,
    I8x16AllTrue = 0x63,
    I8x16Bitmask = 0x64,
    I8x16NarrowI16x8S = 0x65,
    I8x16NarrowI16x8U = 0x66,
    F32x4Ceil = 0x67,
    F32x4Floor = 0x68,
    F32x4Trunc = 0x69,
    F32x4Nearest = 0x6a,
    I8x16Shl = 0x6b,
    I8x16ShrS = 0x6c,
    I8x16ShrU = 0x6d,
    I8x16Add = 0x6e,
    I8x16AddSatS = 0x6f,
    I8x16AddSatU = 0x70,
    I8x16Sub = 0x71,
    I8x16SubSatS = 0x72,
    I8x16SubSatU = 0x73,
    F64x2Ceil = 0x74,
    F64x2Floor = 0x75,
    I8x16MinS = 0x76,
    I8x16MinU = 0x77,
    I8x16SMaxS = 0x78,
    I8x16SMaxU = 0x79,
    F64x2Trunc = 0x7a,
    I8x16AvgrU = 0x7b,
    I16x8ExtaddPairwiseI8x16S = 0x7c,
    I16x8ExtaddPairwiseI8x16U = 0x7d,
    I32x4ExtaddPairwiseI16x8S = 0x7e,
    I32x4ExtaddPairwiseI16x8U = 0x7f,
    I16x8Abs = 0x80,
    I16x8Neg = 0x81,
    I16x8Q15MulrSatS = 0x82,
    I16x8AllTrue = 0x83,
    I16x8Bitmask = 0x84,
    I16x8NarrowI32x4S = 0x85,
    I16x8NarrowI32x4U = 0x86,
    I16x8ExtendLowI8x16S = 0x87,
    I16x8ExtendHighI8x16S = 0x88,
    I16x8ExtendLowI8x16U = 0x89,
    I16x8ExtendHighI8x16U = 0x8a,
    I16x8Shl = 0x8b,
    I16x8ShrS = 0x8c,
    I16x8ShrU = 0x8d,
    I16x8Add = 0x8e,
    I16x8AddSatS = 0x8f,
    I16x8AddSatU = 0x90,
    I16x8Sub = 0x91,
    I16x8SubSatS = 0x92,
    I16x8SubSatU = 0x93,
    F64x2Nearest = 0x94,
    I16x8Mul = 0x95,
    I16x8MinS = 0x96,
    I16x8MinU = 0x97,
    I16x8MaxS = 0x98,
    I16x8MaxU = 0x99,
    I16x8AvgrU = 0x9b,
    I16x8ExtmulLowI8x16S = 0x9c,
    I16x8ExtmulHighI8x16S = 0x9d,
    I16x8ExtmulLowI8x16U = 0x9e,
    I16x8ExtmulHighI8x16U = 0x9f,
    I32x4Abs = 0xa0,
    I32x4Neg = 0xa1,
    I32x4AllTrue = 0xa3,
    I32x4Bitmask = 0xa4,
    I32x4ExtendLowI16x8S = 0xa7,
    I32x4ExtendHighI16x8S = 0xa8,
    I32x4ExtendLowI16x8U = 0xa9,
    I32x4ExtendHighI16x8U = 0xaa,
    I32x4Shl = 0xab,
    I32x4ShrS = 0xac,
    I32x4ShrU = 0xad,
    I32x4Add = 0xae,
    I32x4Sub = 0xb1,
    I32x4Mul = 0xb5,
    I32x4MinS = 0xb6,
    I32x4MinU = 0xb7,
    I32x4MaxS = 0xb8,
    I32x4MaxU = 0xb9,
    I32x4DotI16x8S = 0xba,
    I32x4ExtmulLowI16x8S = 0xbc,
    I32x4ExtmulHighI16x8S = 0xbd,
    I32x4ExtmulLowI16x8U = 0xbe,
    I32x4ExtmulHighI16x8U = 0xbf,
    I64x2Abs = 0xc0,
    I64x2Neg = 0xc1,
    I64x2AllTrue = 0xc3,
    I64x2Bitmask = 0xc4,
    I64x2ExtendLowI32x4S = 0xc7,
    I64x2ExtendHighI32x4S = 0xc8,
    I64x2ExtendLowI32x4U = 0xc9,
    I64x2ExtendHighI32x4U = 0xca,
    I64x2Shl = 0xcb,
    I64x2ShrS = 0xcc,
    I64x2ShrU = 0xcd,
    I64x2Add = 0xce,
    I64x2Sub = 0xd1,
    I64x2Mul = 0xd5,
    I64x2Eq = 0xd6,
    I64x2Ne = 0xd7,
    I64x2LtS = 0xd8,
    I64x2GtU = 0xd9,
    I64x2LeS = 0xda,
    I64x2GeU = 0xdb,
    I64x2ExtmulLowI32x4S = 0xdc,
    I64x2ExtmulHighI32x4S = 0xdd,
    I64x2ExtmulLowI32x4U = 0xde,
    I64x2ExtmulHighI32x4U = 0xdf,
    F32x4Abs = 0xe0,
    F32x4Neg = 0xe1,
    F32x4Sqrt = 0xe3,
    F32x4Add = 0xe4,
    F32x4Sub = 0xe5,
    F32x4Mul = 0xe6,
    F32x4Div = 0xe7,
    F32x4Min = 0xe8,
    F32x4Max = 0xe9,
    F32x4Pmin = 0xea,
    F32x4Pmax = 0xeb,
    F64x2Abs = 0xec,
    F64x2Neg = 0xed,
    F64x2Sqrt = 0xef,
    F64x2Add = 0xf0,
    F64x2Sub = 0xf1,
    F64x2Mul = 0xf2,
    F64x2Div = 0xf3,
    F64x2Min = 0xf4,
    F64x2Max = 0xf5,
    F64x2Pmin = 0xf6,
    F64x2Pmax = 0xf7,
    I32x4TruncSatF32x4S = 0xf8,
    I32x4TruncSatF32x4U = 0xf9,
    F32x4ConvertI32x4S = 0xfa,
    F32x4ConvertI32x4U = 0xfb,
    I32x4TruncSatF64x2SZero = 0xfc,
    I32x4TruncSatF64x2UZero = 0xfd,
    F64x2ConvertLowI32x4S = 0xfe,
    F64x2ConvertLowI32x4U = 0xff,

    // Relaxed SIMD
    I8x16RelaxedSwizzle = 0x100,
    I32x4RelaxedTruncF32x4S = 0x101,
    I32x4RelaxedTruncF32x4U = 0x102,
    I32x4RelaxedTruncF32x2SZero = 0x103,
    I32x4RelaxedTruncF32x2UZero = 0x104,
    F32x4RelaxedMadd = 0x105,
    F32x4RelaxedNmadd = 0x106,
    F64x2RelaxedMadd = 0x107,
    F64x2RelaxedNmadd = 0x108,
    I8x16RelaxedLaneSelect = 0x109,
    I16x8RelaxedLaneSelect = 0x10a,
    I32x4RelaxedLaneSelect = 0x10b,
    I64x2RelaxedLaneSelect = 0x10c,
    F32x4RelaxedMin = 0x10d,
    F32x4RelaxedMax = 0x10e,
    F64x2RelaxedMin = 0x10f,
    F64x2RelaxedMax = 0x110,
    I16x8RelaxedQ15MulrS = 0x111,
    I16x8RelaxedDotI8x16I7x16S = 0x112,
    I32x4RelaxedDotI8x16I7x16AddS = 0x113,
    F32x4RelaxedDotBf16x8AddF32x4 = 0x114,
}
impl_enum_discriminant!(SimdOpcode, u16);

impl SimdOpcode {
    pub fn push_bytes(&self, vec: &mut BVec) {
        let subop = self.discriminant();

        match self {
            Self::V128Load(mem_arg)
            | Self::V128Load8x8S(mem_arg)
            | Self::V128Load8x8U(mem_arg)
            | Self::V128Load16x4S(mem_arg)
            | Self::V128Load16x4U(mem_arg)
            | Self::V128Load32x2S(mem_arg)
            | Self::V128Load32x2U(mem_arg)
            | Self::V128Load8Splat(mem_arg)
            | Self::V128Load16Splat(mem_arg)
            | Self::V128Load32Splat(mem_arg)
            | Self::V128Load64Splat(mem_arg)
            | Self::V128Store(mem_arg)
            | Self::V128Load32Zero(mem_arg)
            | Self::V128Load64Zero(mem_arg) => {
                // 0xfd subop memarg
                mem_arg.push_bytes(vec);
            }

            Self::I8x16ExtractLaneS(lane_idx)
            | Self::I8x16ExtractLaneU(lane_idx)
            | Self::I8x16ReplaceLane(lane_idx)
            | Self::I16x8ExtractLaneS(lane_idx)
            | Self::I16x8ExtractLaneU(lane_idx)
            | Self::I16x8ReplaceLane(lane_idx)
            | Self::I32x4ExtractLane(lane_idx)
            | Self::I32x4ReplaceLane(lane_idx)
            | Self::I64x2ExtractLane(lane_idx)
            | Self::I64x2ReplaceLane(lane_idx)
            | Self::F32x4ExtractLane(lane_idx)
            | Self::F32x4ReplaceLane(lane_idx)
            | Self::F64x2ExtractLane(lane_idx)
            | Self::F64x2ReplaceLane(lane_idx) => {
                // 0xfd subop laneidx
                vec.push(*lane_idx);
            }

            Self::V128Load8Lane(mem_arg, lane_idx)
            | Self::V128Load16Lane(mem_arg, lane_idx)
            | Self::V128Load32Lane(mem_arg, lane_idx)
            | Self::V128Load64Lane(mem_arg, lane_idx)
            | Self::V128Store8Lane(mem_arg, lane_idx)
            | Self::V128Store16Lane(mem_arg, lane_idx)
            | Self::V128Store32Lane(mem_arg, lane_idx)
            | Self::V128Store64Lane(mem_arg, lane_idx) => {
                // 0xfd subop memarg laneidx
                vec.push(*lane_idx);
                mem_arg.push_bytes(vec);
            }

            Self::V128Const(bytes) | Self::I8x16Shuffle(bytes) => {
                // 0xfd subop u8^16
                vec.extend_from_slice(bytes);
            }

            _ => {
                // No other instructions have anything encoded past the subop
            }
        }

        // In reality all extension subops are LEB128 encoded, but only once you reach SIMD opcodes
        //   do you begin to realize this in actuality, because it's the only extension which ended up
        //   using opcodes >= 0x80, let along >= 0x100
        // ...Other than the string references proposal. Which does not LEB128 encode things anyways.
        push_unsigned_leb128(subop, vec);
        vec.push(SIMD_OPCODE_VALUE);
    }

    pub fn byte_size(&self) -> usize {
        let subop = self.discriminant();
        let op_size = 1 + subop.unsigned_leb128_size();

        match self {
            Self::V128Load(mem_arg)
            | Self::V128Load8x8S(mem_arg)
            | Self::V128Load8x8U(mem_arg)
            | Self::V128Load16x4S(mem_arg)
            | Self::V128Load16x4U(mem_arg)
            | Self::V128Load32x2S(mem_arg)
            | Self::V128Load32x2U(mem_arg)
            | Self::V128Load8Splat(mem_arg)
            | Self::V128Load16Splat(mem_arg)
            | Self::V128Load32Splat(mem_arg)
            | Self::V128Load64Splat(mem_arg)
            | Self::V128Store(mem_arg)
            | Self::V128Load32Zero(mem_arg)
            | Self::V128Load64Zero(mem_arg) => {
                // 0xfd subop memarg
                op_size + mem_arg.byte_size()
            }

            Self::I8x16ExtractLaneS(_lane_idx)
            | Self::I8x16ExtractLaneU(_lane_idx)
            | Self::I8x16ReplaceLane(_lane_idx)
            | Self::I16x8ExtractLaneS(_lane_idx)
            | Self::I16x8ExtractLaneU(_lane_idx)
            | Self::I16x8ReplaceLane(_lane_idx)
            | Self::I32x4ExtractLane(_lane_idx)
            | Self::I32x4ReplaceLane(_lane_idx)
            | Self::I64x2ExtractLane(_lane_idx)
            | Self::I64x2ReplaceLane(_lane_idx)
            | Self::F32x4ExtractLane(_lane_idx)
            | Self::F32x4ReplaceLane(_lane_idx)
            | Self::F64x2ExtractLane(_lane_idx)
            | Self::F64x2ReplaceLane(_lane_idx) => {
                // 0xfd subop laneidx
                op_size + 1
            }

            Self::V128Load8Lane(mem_arg, _lane_idx)
            | Self::V128Load16Lane(mem_arg, _lane_idx)
            | Self::V128Load32Lane(mem_arg, _lane_idx)
            | Self::V128Load64Lane(mem_arg, _lane_idx)
            | Self::V128Store8Lane(mem_arg, _lane_idx)
            | Self::V128Store16Lane(mem_arg, _lane_idx)
            | Self::V128Store32Lane(mem_arg, _lane_idx)
            | Self::V128Store64Lane(mem_arg, _lane_idx) => {
                // 0xfd subop memarg laneidx
                op_size + mem_arg.byte_size() + 1
            }

            Self::V128Const(_bytes) | Self::I8x16Shuffle(_bytes) => {
                // 0xfd subop u8^16
                op_size + 16
            }

            _ => {
                // No other instructions have anything encoded past the subop
                op_size
            }
        }
    }
}
copy_push_bytes!(SimdOpcode);
copy_byte_size!(SimdOpcode);

/// Opcodes for the Threads proposal!
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ThreadOpcode {
    // 0xfe 0x__
    // Threads
    MemoryAtomicNotify(MemArg) = 0x00,
    MemoryAtomicWait32(MemArg) = 0x01,
    MemoryAtomicWait64(MemArg) = 0x02,
    AtomicFence = 0x03, // Followed by 0x00
    I32AtomicLoad(MemArg) = 0x10,
    I64AtomicLoad(MemArg) = 0x11,
    I32AtomicLoad8U(MemArg) = 0x12,
    I32AtomicLoad16U(MemArg) = 0x13,
    I64AtomicLoad8U(MemArg) = 0x14,
    I64AtomicLoad16U(MemArg) = 0x15,
    I64AtomicLoad32U(MemArg) = 0x16,
    I32AtomicStore(MemArg) = 0x17,
    I64AtomicStore(MemArg) = 0x18,
    I32AtomicStore8U(MemArg) = 0x19,
    I32AtomicStore16U(MemArg) = 0x1a,
    I64AtomicStore8U(MemArg) = 0x1b,
    I64AtomicStore16U(MemArg) = 0x1c,
    I64AtomicStore32U(MemArg) = 0x1d,
    I32AtomicRmwAdd(MemArg) = 0x1e,
    I64AtomicRmwAdd(MemArg) = 0x1f,
    I32AtomicRmw8AddU(MemArg) = 0x20,
    I32AtomicRmw16AddU(MemArg) = 0x21,
    I64AtomicRmw8AddU(MemArg) = 0x22,
    I64AtomicRmw16AddU(MemArg) = 0x23,
    I64AtomicRmw32AddU(MemArg) = 0x24,
    I32AtomicRmwSub(MemArg) = 0x25,
    I64AtomicRmwSub(MemArg) = 0x26,
    I32AtomicRmw8SubU(MemArg) = 0x27,
    I32AtomicRmw16SubU(MemArg) = 0x28,
    I64AtomicRmw8SubU(MemArg) = 0x29,
    I64AtomicRmw16SubU(MemArg) = 0x2a,
    I64AtomicRmw32SubU(MemArg) = 0x2b,
    I32AtomicRmwAnd(MemArg) = 0x2c,
    I64AtomicRmwAnd(MemArg) = 0x2d,
    I32AtomicRmw8AndU(MemArg) = 0x2e,
    I32AtomicRmw16AndU(MemArg) = 0x2f,
    I64AtomicRmw8AndU(MemArg) = 0x30,
    I64AtomicRmw16AndU(MemArg) = 0x31,
    I64AtomicRmw32AndU(MemArg) = 0x32,
    I32AtomicRmwOr(MemArg) = 0x33,
    I64AtomicRmwOr(MemArg) = 0x34,
    I32AtomicRmw8OrU(MemArg) = 0x35,
    I32AtomicRmw16OrU(MemArg) = 0x36,
    I64AtomicRmw8OrU(MemArg) = 0x37,
    I64AtomicRmw16OrU(MemArg) = 0x38,
    I64AtomicRmw32OrU(MemArg) = 0x39,
    I32AtomicRmwXor(MemArg) = 0x3a,
    I64AtomicRmwXor(MemArg) = 0x3b,
    I32AtomicRmw8XorU(MemArg) = 0x3c,
    I32AtomicRmw16XorU(MemArg) = 0x3d,
    I64AtomicRmw8XorU(MemArg) = 0x3e,
    I64AtomicRmw16XorU(MemArg) = 0x3f,
    I64AtomicRmw32XorU(MemArg) = 0x40,
    I32AtomicRmwXchg(MemArg) = 0x41,
    I64AtomicRmwXchg(MemArg) = 0x42,
    I32AtomicRmw8XchgU(MemArg) = 0x43,
    I32AtomicRmw16XchgU(MemArg) = 0x44,
    I64AtomicRmw8XchgU(MemArg) = 0x45,
    I64AtomicRmw16XchgU(MemArg) = 0x46,
    I64AtomicRmw32XchgU(MemArg) = 0x47,
    I32AtomicRmwCmpxchg(MemArg) = 0x48,
    I64AtomicRmwCmpxchg(MemArg) = 0x49,
    I32AtomicRmw8CmpxchgU(MemArg) = 0x4a,
    I32AtomicRmw16CmpxchgU(MemArg) = 0x4b,
    I64AtomicRmw8CmpxchgU(MemArg) = 0x4c,
    I64AtomicRmw16CmpxchgU(MemArg) = 0x4d,
    I64AtomicRmw32CmpxchgU(MemArg) = 0x4e,
}
impl_enum_discriminant!(ThreadOpcode, u8);

impl ThreadOpcode {
    pub fn push_bytes(&self, vec: &mut BVec) {
        let subop = self.discriminant();

        if matches!(self, Self::AtomicFence) {
            // The only instruction without a MemArg
            vec.extend_from_slice(&[THREAD_OPCODE_VALUE, subop, 0x00]);
        } else {
            // We may forever wish Rust had a cleaner way to do this. That wasn't unsafe, of course.
            match self {
                Self::MemoryAtomicNotify(mem_arg)
                | Self::MemoryAtomicWait32(mem_arg)
                | Self::MemoryAtomicWait64(mem_arg)
                | Self::I32AtomicLoad(mem_arg)
                | Self::I64AtomicLoad(mem_arg)
                | Self::I32AtomicLoad8U(mem_arg)
                | Self::I32AtomicLoad16U(mem_arg)
                | Self::I64AtomicLoad8U(mem_arg)
                | Self::I64AtomicLoad16U(mem_arg)
                | Self::I64AtomicLoad32U(mem_arg)
                | Self::I32AtomicStore(mem_arg)
                | Self::I64AtomicStore(mem_arg)
                | Self::I32AtomicStore8U(mem_arg)
                | Self::I32AtomicStore16U(mem_arg)
                | Self::I64AtomicStore8U(mem_arg)
                | Self::I64AtomicStore16U(mem_arg)
                | Self::I64AtomicStore32U(mem_arg)
                | Self::I32AtomicRmwAdd(mem_arg)
                | Self::I64AtomicRmwAdd(mem_arg)
                | Self::I32AtomicRmw8AddU(mem_arg)
                | Self::I32AtomicRmw16AddU(mem_arg)
                | Self::I64AtomicRmw8AddU(mem_arg)
                | Self::I64AtomicRmw16AddU(mem_arg)
                | Self::I64AtomicRmw32AddU(mem_arg)
                | Self::I32AtomicRmwSub(mem_arg)
                | Self::I64AtomicRmwSub(mem_arg)
                | Self::I32AtomicRmw8SubU(mem_arg)
                | Self::I32AtomicRmw16SubU(mem_arg)
                | Self::I64AtomicRmw8SubU(mem_arg)
                | Self::I64AtomicRmw16SubU(mem_arg)
                | Self::I64AtomicRmw32SubU(mem_arg)
                | Self::I32AtomicRmwAnd(mem_arg)
                | Self::I64AtomicRmwAnd(mem_arg)
                | Self::I32AtomicRmw8AndU(mem_arg)
                | Self::I32AtomicRmw16AndU(mem_arg)
                | Self::I64AtomicRmw8AndU(mem_arg)
                | Self::I64AtomicRmw16AndU(mem_arg)
                | Self::I64AtomicRmw32AndU(mem_arg)
                | Self::I32AtomicRmwOr(mem_arg)
                | Self::I64AtomicRmwOr(mem_arg)
                | Self::I32AtomicRmw8OrU(mem_arg)
                | Self::I32AtomicRmw16OrU(mem_arg)
                | Self::I64AtomicRmw8OrU(mem_arg)
                | Self::I64AtomicRmw16OrU(mem_arg)
                | Self::I64AtomicRmw32OrU(mem_arg)
                | Self::I32AtomicRmwXor(mem_arg)
                | Self::I64AtomicRmwXor(mem_arg)
                | Self::I32AtomicRmw8XorU(mem_arg)
                | Self::I32AtomicRmw16XorU(mem_arg)
                | Self::I64AtomicRmw8XorU(mem_arg)
                | Self::I64AtomicRmw16XorU(mem_arg)
                | Self::I64AtomicRmw32XorU(mem_arg)
                | Self::I32AtomicRmwXchg(mem_arg)
                | Self::I64AtomicRmwXchg(mem_arg)
                | Self::I32AtomicRmw8XchgU(mem_arg)
                | Self::I32AtomicRmw16XchgU(mem_arg)
                | Self::I64AtomicRmw8XchgU(mem_arg)
                | Self::I64AtomicRmw16XchgU(mem_arg)
                | Self::I64AtomicRmw32XchgU(mem_arg)
                | Self::I32AtomicRmwCmpxchg(mem_arg)
                | Self::I64AtomicRmwCmpxchg(mem_arg)
                | Self::I32AtomicRmw8CmpxchgU(mem_arg)
                | Self::I32AtomicRmw16CmpxchgU(mem_arg)
                | Self::I64AtomicRmw8CmpxchgU(mem_arg)
                | Self::I64AtomicRmw16CmpxchgU(mem_arg)
                | Self::I64AtomicRmw32CmpxchgU(mem_arg) => {
                    mem_arg.push_bytes(vec);
                    vec.extend_from_slice(&[THREAD_OPCODE_VALUE, subop]);
                }

                // Completely unreachable
                Self::AtomicFence => unsafe {
                    std::hint::unreachable_unchecked();
                },
            }
        }
    }

    pub fn byte_size(&self) -> usize {
        if matches!(self, Self::AtomicFence) {
            // The only instruction without a MemArg
            3
        } else {
            // We may forever wish Rust had a cleaner way to do this. That wasn't unsafe, of course.
            match self {
                Self::MemoryAtomicNotify(mem_arg)
                | Self::MemoryAtomicWait32(mem_arg)
                | Self::MemoryAtomicWait64(mem_arg)
                | Self::I32AtomicLoad(mem_arg)
                | Self::I64AtomicLoad(mem_arg)
                | Self::I32AtomicLoad8U(mem_arg)
                | Self::I32AtomicLoad16U(mem_arg)
                | Self::I64AtomicLoad8U(mem_arg)
                | Self::I64AtomicLoad16U(mem_arg)
                | Self::I64AtomicLoad32U(mem_arg)
                | Self::I32AtomicStore(mem_arg)
                | Self::I64AtomicStore(mem_arg)
                | Self::I32AtomicStore8U(mem_arg)
                | Self::I32AtomicStore16U(mem_arg)
                | Self::I64AtomicStore8U(mem_arg)
                | Self::I64AtomicStore16U(mem_arg)
                | Self::I64AtomicStore32U(mem_arg)
                | Self::I32AtomicRmwAdd(mem_arg)
                | Self::I64AtomicRmwAdd(mem_arg)
                | Self::I32AtomicRmw8AddU(mem_arg)
                | Self::I32AtomicRmw16AddU(mem_arg)
                | Self::I64AtomicRmw8AddU(mem_arg)
                | Self::I64AtomicRmw16AddU(mem_arg)
                | Self::I64AtomicRmw32AddU(mem_arg)
                | Self::I32AtomicRmwSub(mem_arg)
                | Self::I64AtomicRmwSub(mem_arg)
                | Self::I32AtomicRmw8SubU(mem_arg)
                | Self::I32AtomicRmw16SubU(mem_arg)
                | Self::I64AtomicRmw8SubU(mem_arg)
                | Self::I64AtomicRmw16SubU(mem_arg)
                | Self::I64AtomicRmw32SubU(mem_arg)
                | Self::I32AtomicRmwAnd(mem_arg)
                | Self::I64AtomicRmwAnd(mem_arg)
                | Self::I32AtomicRmw8AndU(mem_arg)
                | Self::I32AtomicRmw16AndU(mem_arg)
                | Self::I64AtomicRmw8AndU(mem_arg)
                | Self::I64AtomicRmw16AndU(mem_arg)
                | Self::I64AtomicRmw32AndU(mem_arg)
                | Self::I32AtomicRmwOr(mem_arg)
                | Self::I64AtomicRmwOr(mem_arg)
                | Self::I32AtomicRmw8OrU(mem_arg)
                | Self::I32AtomicRmw16OrU(mem_arg)
                | Self::I64AtomicRmw8OrU(mem_arg)
                | Self::I64AtomicRmw16OrU(mem_arg)
                | Self::I64AtomicRmw32OrU(mem_arg)
                | Self::I32AtomicRmwXor(mem_arg)
                | Self::I64AtomicRmwXor(mem_arg)
                | Self::I32AtomicRmw8XorU(mem_arg)
                | Self::I32AtomicRmw16XorU(mem_arg)
                | Self::I64AtomicRmw8XorU(mem_arg)
                | Self::I64AtomicRmw16XorU(mem_arg)
                | Self::I64AtomicRmw32XorU(mem_arg)
                | Self::I32AtomicRmwXchg(mem_arg)
                | Self::I64AtomicRmwXchg(mem_arg)
                | Self::I32AtomicRmw8XchgU(mem_arg)
                | Self::I32AtomicRmw16XchgU(mem_arg)
                | Self::I64AtomicRmw8XchgU(mem_arg)
                | Self::I64AtomicRmw16XchgU(mem_arg)
                | Self::I64AtomicRmw32XchgU(mem_arg)
                | Self::I32AtomicRmwCmpxchg(mem_arg)
                | Self::I64AtomicRmwCmpxchg(mem_arg)
                | Self::I32AtomicRmw8CmpxchgU(mem_arg)
                | Self::I32AtomicRmw16CmpxchgU(mem_arg)
                | Self::I64AtomicRmw8CmpxchgU(mem_arg)
                | Self::I64AtomicRmw16CmpxchgU(mem_arg)
                | Self::I64AtomicRmw32CmpxchgU(mem_arg) => 2 + mem_arg.byte_size(),

                // Completely unreachable
                Self::AtomicFence => unsafe { std::hint::unreachable_unchecked() },
            }
        }
    }
}
copy_push_bytes!(ThreadOpcode);
copy_byte_size!(ThreadOpcode);

// TODO: `impl Eq` for `Opcode`!
/// All standard opcodes for WebAssembly, along with some for various extensions!
#[derive(Clone, Debug, PartialEq)]
#[repr(u8)]
pub enum Opcode<'a> {
    Unreachable = 0x00,
    Nop = 0x01,
    Block(BlockType) = 0x02,
    Loop(BlockType) = 0x03,
    If(BlockType) = 0x04,
    Else = 0x05,
    Try = 0x06,           // Exception handling
    Catch = 0x07,         // Exception handling
    Throw(TagIdx) = 0x08, // Exception handling
    Rethrow = 0x09,       // Exception handling
    ThrowRef = 0x0a,      // Exception handling
    End = 0x0b,
    Br(LabelIdx) = 0x0c,
    BrIf(LabelIdx) = 0x0d,
    BrTable(VecType<'a, LabelIdx>, LabelIdx) = 0x0e,
    Return = 0x0f,
    Call(FuncIdx) = 0x10,
    CallIndirect(TypeIdx, TableIdx) = 0x11,
    ReturnCall(FuncIdx) = 0x12,                   // Tail calls
    ReturnCallIndirect(TypeIdx, TableIdx) = 0x13, // Tail calls
    CallRef(TypeIdx) = 0x14,                      // Typed function references
    ReturnCallRef(TypeIdx) = 0x15,                // Typed function references
    CatchAll = 0x19,                              // Exception handling
    Drop = 0x1a,
    Select = 0x1b,
    SelectTyped = 0x1c,                                    // Reference types
    TryTable(BlockType, VecType<'a, CatchHandler>) = 0x1f, // Exception handling
    LocalGet(LocalIdx) = 0x20,
    LocalSet(LocalIdx) = 0x21,
    LocalTee(LocalIdx) = 0x22,
    GlobalGet(GlobalIdx) = 0x23,
    GlobalSet(GlobalIdx) = 0x24,
    TableGet(TableIdx) = 0x25, // Reference types
    TableSet(TableIdx) = 0x26, // Reference types
    I32Load(MemArg) = 0x28,
    I64Load(MemArg) = 0x29,
    F32Load(MemArg) = 0x2a,
    F64Load(MemArg) = 0x2b,
    I32Load8S(MemArg) = 0x2c,
    I32Load8U(MemArg) = 0x2d,
    I32Load16S(MemArg) = 0x2e,
    I32Load16U(MemArg) = 0x2f,
    I64Load8S(MemArg) = 0x30,
    I64Load8U(MemArg) = 0x31,
    I64Load16S(MemArg) = 0x32,
    I64Load16U(MemArg) = 0x33,
    I64Load32S(MemArg) = 0x34,
    I64Load32U(MemArg) = 0x35,
    I32Store(MemArg) = 0x36,
    I64Store(MemArg) = 0x37,
    F32Store(MemArg) = 0x38,
    F64Store(MemArg) = 0x39,
    I32Store8(MemArg) = 0x3a,
    I32Store16(MemArg) = 0x3b,
    I64Store8(MemArg) = 0x3c,
    I64Store16(MemArg) = 0x3d,
    I64Store32(MemArg) = 0x3e,
    MemorySize = 0x3f,
    MemoryGrow = 0x40,
    I32Const(i32) = 0x41,
    I64Const(i64) = 0x42,
    F32Const(f32) = 0x43,
    F64Const(f64) = 0x44,
    I32Eqz = 0x45,
    I32Eq = 0x46,
    I32Ne = 0x47,
    I32LtS = 0x48,
    I32LtU = 0x49,
    I32GtS = 0x4a,
    I32GtU = 0x4b,
    I32LeS = 0x4c,
    I32LeU = 0x4d,
    I32GeS = 0x4e,
    I32GeU = 0x4f,
    I64Eqz = 0x50,
    I64Eq = 0x51,
    I64Ne = 0x52,
    I64LtS = 0x53,
    I64LtU = 0x54,
    I64GtS = 0x55,
    I64GtU = 0x56,
    I64LeS = 0x57,
    I64LeU = 0x58,
    I64GeS = 0x59,
    I64GeU = 0x5a,
    F32Eq = 0x5b,
    F32Ne = 0x5c,
    F32Lt = 0x5d,
    F32Gt = 0x5e,
    F32Le = 0x5f,
    F32Ge = 0x60,
    F64Eq = 0x61,
    F64Ne = 0x62,
    F64Lt = 0x63,
    F64Gt = 0x64,
    F64Le = 0x65,
    F64Ge = 0x66,
    I32Clz = 0x67,
    I32Ctz = 0x68,
    I32Popcnt = 0x69,
    I32Add = 0x6a,
    I32Sub = 0x6b,
    I32Mul = 0x6c,
    I32DivS = 0x6d,
    I32DivU = 0x6e,
    I32RemS = 0x6f,
    I32RemU = 0x70,
    I32And = 0x71,
    I32Or = 0x72,
    I32Xor = 0x73,
    I32Shl = 0x74,
    I32ShrS = 0x75,
    I32ShrU = 0x76,
    I32Rotl = 0x77,
    I32Rotr = 0x78,
    I64Clz = 0x79,
    I64Ctz = 0x7a,
    I64Popcnt = 0x7b,
    I64Add = 0x7c,
    I64Sub = 0x7d,
    I64Mul = 0x7e,
    I64DivS = 0x7f,
    I64DivU = 0x80,
    I64RemS = 0x81,
    I64RemU = 0x82,
    I64And = 0x83,
    I64Or = 0x84,
    I64Xor = 0x85,
    I64Shl = 0x86,
    I64ShrS = 0x87,
    I64ShrU = 0x88,
    I64Rotl = 0x89,
    I64Rotr = 0x8a,
    F32Abs = 0x8b,
    F32Neg = 0x8c,
    F32Ceil = 0x8d,
    F32Floor = 0x8e,
    F32Trunc = 0x8f,
    F32Nearest = 0x90,
    F32Sqrt = 0x91,
    F32Add = 0x92,
    F32Sub = 0x93,
    F32Mul = 0x94,
    F32Div = 0x95,
    F32Min = 0x96,
    F32Max = 0x97,
    F32Copysign = 0x98,
    F64Abs = 0x99,
    F64Neg = 0x9a,
    F64Ceil = 0x9b,
    F64Floor = 0x9c,
    F64Trunc = 0x9d,
    F64Nearest = 0x9e,
    F64Sqrt = 0x9f,
    F64Add = 0xa0,
    F64Sub = 0xa1,
    F64Mul = 0xa2,
    F64Div = 0xa3,
    F64Min = 0xa4,
    F64Max = 0xa5,
    F64Copysign = 0xa6,
    I32WrapI64 = 0xa7,
    I32TruncF32S = 0xa8,
    I32TruncF32U = 0xa9,
    I32TruncF64S = 0xaa,
    I32TruncF64U = 0xab,
    I64ExtendI32S = 0xac,
    I64ExtendI32U = 0xad,
    I64TruncF32S = 0xae,
    I64TruncF32U = 0xaf,
    I64TruncF64S = 0xb0,
    I64TruncF64U = 0xb1,
    F32ConvertI32S = 0xb2,
    F32ConvertI32U = 0xb3,
    F32ConvertI64S = 0xb4,
    F32ConvertI64U = 0xb5,
    F32DemoteF64 = 0xb6,
    F64ConvertI32S = 0xb7,
    F64ConvertI32U = 0xb8,
    F64ConvertI64S = 0xb9,
    F64ConvertI64U = 0xba,
    F64PromoteF32 = 0xbb,
    I32ReinterpretF32 = 0xbc,
    I64ReinterpretF64 = 0xbd,
    F32ReinterpretI32 = 0xbe,
    F64ReinterpretI64 = 0xbf,
    I32Extend8S = 0xc0,           // Sign extension operators
    I32Extend16S = 0xc1,          // Sign extension operators
    I64Extend8S = 0xc2,           // Sign extension operators
    I64Extend16S = 0xc3,          // Sign extension operators
    I64Extend32S = 0xc4,          // Sign extension operators
    RefNull(HeapType) = 0xd0,     // Reference types
    RefIsNull = 0xd1,             // Reference types
    RefFunc(FuncIdx) = 0xd2,      // Reference types
    RefEq = 0xd3,                 // Reference types
    RefAsNonNull = 0xd4,          // Typed function references
    BrOnNull(LabelIdx) = 0xd5,    // Reference types
    BrOnNonNull(LabelIdx) = 0xd6, // Reference types

    GCStr(GCStrOpcode) = 0xfb, // Garbage collection, string reference types
    Fc(FcOpcode) = 0xfc,
    Simd(SimdOpcode) = 0xfd,     // SIMD
    Thread(ThreadOpcode) = 0xfe, // Thread opcodes
}

impl<'a> Opcode<'a> {
    pub const fn discriminant(&self) -> u8 {
        // SAFETY: Because each of these use `repr(T)`, their layout is repr(C).
        // This means to get the type `T` discriminant, we read the first field,
        // being that which can be found at the pointer itself
        unsafe { *(self as *const _ as *const u8) }
    }

    pub fn push_bytes(&self, vec: &mut BVec) {
        let opcode = self.discriminant();

        match self {
            // Groups of similar instructions
            Self::Block(block_type) | Self::Loop(block_type) | Self::If(block_type) => {
                // opcode blocktype
                block_type.push_bytes(vec);
                vec.push(opcode);
            }

            Self::Throw(idx)
            | Self::Br(idx)
            | Self::BrIf(idx)
            | Self::Call(idx)
            | Self::ReturnCall(idx)
            | Self::CallRef(idx)
            | Self::LocalGet(idx)
            | Self::LocalSet(idx)
            | Self::LocalTee(idx)
            | Self::GlobalGet(idx)
            | Self::GlobalSet(idx)
            | Self::TableGet(idx)
            | Self::TableSet(idx)
            | Self::RefFunc(idx)
            | Self::BrOnNull(idx)
            | Self::BrOnNonNull(idx) => {
                // opcode (idx: u32)
                // This doesn't apply for i32.const, but it's still a u32 so it's fine
                push_unsigned_leb128(*idx, vec);
                vec.push(opcode);
            }

            Self::I32Load(arg)
            | Self::I64Load(arg)
            | Self::F32Load(arg)
            | Self::F64Load(arg)
            | Self::I32Load8S(arg)
            | Self::I32Load8U(arg)
            | Self::I32Load16S(arg)
            | Self::I32Load16U(arg)
            | Self::I64Load8S(arg)
            | Self::I64Load8U(arg)
            | Self::I64Load16S(arg)
            | Self::I64Load16U(arg)
            | Self::I64Load32S(arg)
            | Self::I64Load32U(arg)
            | Self::I32Store(arg)
            | Self::I64Store(arg)
            | Self::F32Store(arg)
            | Self::F64Store(arg)
            | Self::I32Store8(arg)
            | Self::I32Store16(arg)
            | Self::I64Store8(arg)
            | Self::I64Store16(arg)
            | Self::I64Store32(arg) => {
                // opcode memarg
                arg.push_bytes(vec);
                vec.push(opcode);
            }

            Self::CallIndirect(type_idx, table_idx)
            | Self::ReturnCallIndirect(type_idx, table_idx) => {
                // opcode typeidx tableidx
                push_unsigned_leb128(*table_idx, vec);
                push_unsigned_leb128(*type_idx, vec);
                vec.push(opcode);
            }

            // Individual instructions
            Self::BrTable(opts, def) => {
                // opcode labelidx^n labelidx
                // The default branch!
                push_unsigned_leb128(*def, vec);
                // The individual other options
                opts.push_unsigned_leb128(vec);
                vec.push(opcode);
            }

            Self::TryTable(block_type, catches) => {
                // opcode blocktype catch*
                // The handlers...
                catches.push_bytes(vec);
                block_type.push_bytes(vec);
                vec.push(opcode);
            }

            Self::I32Const(value) => {
                // opcode i32
                // i32 is of course signed
                push_signed_leb128(*value, vec);
                vec.push(opcode);
            }

            Self::I64Const(value) => {
                // opcode i64
                push_signed_leb128(*value, vec);
                vec.push(opcode);
            }

            Self::F32Const(value) => {
                // opcode f32
                vec.extend_from_slice(&value.to_le_bytes());
                vec.push(opcode);
            }

            Self::F64Const(value) => {
                // opcode f64
                vec.extend_from_slice(&value.to_le_bytes());
                vec.push(opcode);
            }

            // Instruction groups
            Self::GCStr(instr) => {
                instr.push_bytes(vec);
            }
            Self::Fc(instr) => {
                instr.push_bytes(vec);
            }
            Self::Simd(instr) => {
                instr.push_bytes(vec);
            }
            Self::Thread(instr) => {
                instr.push_bytes(vec);
            }

            _ => {
                // Everything else has no instruction arguments!
                // opcode
                vec.push(opcode);
            }
        }
    }

    pub fn byte_size(&self) -> usize {
        match self {
            // Groups of similar instructions
            Self::Block(block_type) | Self::Loop(block_type) | Self::If(block_type) => {
                // opcode blocktype
                1 + block_type.byte_size()
            }

            Self::Throw(idx)
            | Self::Br(idx)
            | Self::BrIf(idx)
            | Self::Call(idx)
            | Self::ReturnCall(idx)
            | Self::CallRef(idx)
            | Self::LocalGet(idx)
            | Self::LocalSet(idx)
            | Self::LocalTee(idx)
            | Self::GlobalGet(idx)
            | Self::GlobalSet(idx)
            | Self::TableGet(idx)
            | Self::TableSet(idx)
            | Self::RefFunc(idx)
            | Self::BrOnNull(idx)
            | Self::BrOnNonNull(idx) => {
                // opcode (idx: u32)
                // This doesn't apply for i32.const, but it's still a u32 so it's fine
                1 + idx.unsigned_leb128_size()
            }

            Self::I32Load(arg)
            | Self::I64Load(arg)
            | Self::F32Load(arg)
            | Self::F64Load(arg)
            | Self::I32Load8S(arg)
            | Self::I32Load8U(arg)
            | Self::I32Load16S(arg)
            | Self::I32Load16U(arg)
            | Self::I64Load8S(arg)
            | Self::I64Load8U(arg)
            | Self::I64Load16S(arg)
            | Self::I64Load16U(arg)
            | Self::I64Load32S(arg)
            | Self::I64Load32U(arg)
            | Self::I32Store(arg)
            | Self::I64Store(arg)
            | Self::F32Store(arg)
            | Self::F64Store(arg)
            | Self::I32Store8(arg)
            | Self::I32Store16(arg)
            | Self::I64Store8(arg)
            | Self::I64Store16(arg)
            | Self::I64Store32(arg) => {
                // opcode memarg
                1 + arg.byte_size()
            }

            Self::CallIndirect(type_idx, table_idx)
            | Self::ReturnCallIndirect(type_idx, table_idx) => {
                // opcode typeidx tableidx
                1 + type_idx.unsigned_leb128_size() + table_idx.unsigned_leb128_size()
            }

            // Individual instructions
            Self::BrTable(opts, def) => {
                // opcode labelidx^n labelidx
                1 + opts.unsigned_leb128_size() + def.unsigned_leb128_size()
            }

            Self::TryTable(block_type, catches) => {
                // opcode blocktype catch*
                1 + block_type.byte_size() + catches.byte_size()
            }

            Self::I32Const(value) => {
                // opcode i32
                // i32 is of course signed
                1 + value.signed_leb128_size()
            }

            Self::I64Const(value) => {
                // opcode i64
                1 + value.signed_leb128_size()
            }

            Self::F32Const(_value) => {
                // opcode f32
                5
            }

            Self::F64Const(_value) => {
                // opcode f64
                9
            }

            // Instruction groups
            Self::GCStr(instr) => instr.byte_size(),
            Self::Fc(instr) => instr.byte_size(),
            Self::Simd(instr) => instr.byte_size(),
            Self::Thread(instr) => instr.byte_size(),

            _ => {
                // Everything else has no instruction arguments!
                // opcode
                1
            }
        }
    }
}
copy_push_bytes!(Opcode<'a>);
copy_byte_size!(Opcode<'a>);
