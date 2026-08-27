// NOTE: While many things of this file should be imported, so `use [module]::encoding::*` may not be an awful idae,
//         the naming convention used matches that of the WASM manual. This allows for the most direct contorl over
//         files, but it can take up some pretty generic names such as `Import` or `Elem`

use crate::backwards_vec::BVec;
use crate::common::{impl_enum_discriminant, push_unsigned_leb128};
use crate::encoding::types::*;

/// A Custom section! Gets a name, then custom data!
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomSec<'a> {
    pub name: NameType<'a>,
    pub data: VecType<'a, u8>,
}

impl<'a> CustomSec<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        self.data.push_bytes(vec);
        self.name.push_bytes(vec);
    }

    pub fn byte_size(&self) -> usize {
        self.data.byte_size() + self.name.byte_size()
    }
}
copy_push_bytes!(CustomSec<'a>);
copy_byte_size!(CustomSec<'a>);

/// The Tpe section, declaring various types for functions, tables, structs, arrays, and more!
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeSec<'a> {
    pub types: VecType<'a, RecType<'a>>,
}

impl<'a> TypeSec<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        self.types.push_bytes(vec);
    }

    pub fn byte_size(&self) -> usize {
        self.types.byte_size()
    }
}
copy_push_bytes!(TypeSec<'a>);

/// The type an import can be, along with the information necessary to complete its information!
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ImportDesc {
    Func(TypeIdx) = 0x00,
    Table(TableType) = 0x01,
    Mem(MemType) = 0x02,
    Global(GlobalType) = 0x03,
    Tag(TagType) = 0x04,
}
impl_enum_discriminant!(ImportDesc, u8);

impl ImportDesc {
    pub fn push_bytes(&self, vec: &mut BVec) {
        match self {
            Self::Func(idx) => push_unsigned_leb128(*idx, vec),
            Self::Table(tbl) => tbl.push_bytes(vec),
            Self::Mem(mem) => mem.push_bytes(vec),
            Self::Global(global) => global.push_bytes(vec),
            Self::Tag(tag) => tag.push_bytes(vec),
        }

        vec.push(self.discriminant());
    }

    pub fn byte_size(&self) -> usize {
        1 + match self {
            Self::Func(idx) => idx.unsigned_leb128_size(),
            Self::Table(tbl) => tbl.byte_size(),
            Self::Mem(mem) => mem.byte_size(),
            Self::Global(global) => global.byte_size(),
            Self::Tag(tag) => tag.byte_size(),
        }
    }
}
copy_push_bytes!(ImportDesc);
copy_byte_size!(ImportDesc);

/// A singular import for the WebAssembly file! Lists the Module it comes from, the Name of the import, and its type!
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Import<'a> {
    pub module: NameType<'a>,
    pub name: NameType<'a>,
    pub desc: ImportDesc,
}

impl<'a> Import<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        self.desc.push_bytes(vec);
        self.name.push_bytes(vec);
        self.module.push_bytes(vec);
    }

    pub fn byte_size(&self) -> usize {
        self.module.byte_size() + self.name.byte_size() + self.desc.byte_size()
    }
}
copy_push_bytes!(Import<'a>);
copy_byte_size!(Import<'a>);

/// The Import section! Lists everything that should imported externally for this program to work!
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportSec<'a> {
    pub imports: VecType<'a, Import<'a>>,
}

impl<'a> ImportSec<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        self.imports.push_bytes(vec);
    }

    pub fn byte_size(&self) -> usize {
        self.imports.byte_size()
    }
}
copy_push_bytes!(ImportSec<'a>);
copy_byte_size!(ImportSec<'a>);

/// The Function section! Contains type indices for each function!
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FuncSec<'a> {
    pub funcs: VecType<'a, TypeIdx>,
}

impl<'a> FuncSec<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        self.funcs.push_unsigned_leb128(vec);
    }

    pub fn byte_size(&self) -> usize {
        self.funcs.unsigned_leb128_size()
    }
}
copy_push_bytes!(FuncSec<'a>);
copy_byte_size!(FuncSec<'a>);

/// A specified Table, with an optional expression to initialize it with!
#[derive(Clone, Debug, PartialEq)]
pub struct Table<'a> {
    tbl_type: TableType,
    expr: Option<Expr<'a>>,
}

impl<'a> Table<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        if let Some(expr) = &self.expr {
            // We have an expression!
            expr.push_bytes(vec);
            self.tbl_type.push_bytes(vec);
            // 0x40 can't be gotten from any table types, 0x00 reserved for flags
            vec.extend_from_slice(&[0x40, 0x00]);
        } else {
            // We have no expression, so only push the type!
            self.tbl_type.push_bytes(vec);
        }
    }

    pub fn byte_size(&self) -> usize {
        if let Some(expr) = &self.expr {
            2 + self.tbl_type.byte_size() + expr.byte_size()
        } else {
            self.tbl_type.byte_size()
        }
    }
}
copy_push_bytes!(Table<'a>);
copy_byte_size!(Table<'a>);

/// The Table section! Contains a list of tables and their setup!
#[derive(Clone, Debug, PartialEq)]
pub struct TableSec<'a> {
    pub tables: VecType<'a, Table<'a>>,
}

impl<'a> TableSec<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        self.tables.push_bytes(vec);
    }
    pub fn byte_size(&self) -> usize {
        self.tables.byte_size()
    }
}
copy_push_bytes!(TableSec<'a>);
copy_byte_size!(TableSec<'a>);

/// The Memory section! Contains a list of memories and their setup!
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemorySec<'a> {
    pub memories: VecType<'a, MemType>,
}

impl<'a> MemorySec<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        self.memories.push_bytes(vec);
    }
    pub fn byte_size(&self) -> usize {
        self.memories.byte_size()
    }
}
copy_push_bytes!(MemorySec<'a>);
copy_byte_size!(MemorySec<'a>);

/// A global variable and what it should be initialized to!
#[derive(Clone, Debug, PartialEq)]
pub struct Global<'a> {
    pub global_type: GlobalType,
    pub expr: Expr<'a>,
}

impl<'a> Global<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        self.expr.push_bytes(vec);
        self.global_type.push_bytes(vec);
    }
    pub fn byte_size(&self) -> usize {
        self.global_type.byte_size() + self.expr.byte_size()
    }
}
copy_push_bytes!(Global<'a>);
copy_byte_size!(Global<'a>);

#[derive(Clone, Debug, PartialEq)]
pub struct GlobalSec<'a> {
    pub globals: VecType<'a, Global<'a>>,
}

impl<'a> GlobalSec<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        self.globals.push_bytes(vec);
    }
    pub fn byte_size(&self) -> usize {
        self.globals.byte_size()
    }
}
copy_push_bytes!(GlobalSec<'a>);
copy_byte_size!(GlobalSec<'a>);

/// A specified type for an export, along with the means in which it will be exported!
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ExportDesc {
    Func(FuncIdx) = 0x00,
    Table(TableIdx) = 0x01,
    Mem(MemIdx) = 0x02,
    Global(GlobalIdx) = 0x03,
    Tag(TagIdx) = 0x04,
}
impl_enum_discriminant!(ExportDesc, u8);

impl ExportDesc {
    pub fn push_bytes(&self, vec: &mut BVec) {
        match self {
            Self::Func(idx)
            | Self::Table(idx)
            | Self::Mem(idx)
            | Self::Global(idx)
            | Self::Tag(idx) => push_unsigned_leb128(*idx, vec),
        }

        vec.push(self.discriminant());
    }

    pub fn byte_size(&self) -> usize {
        1 + match self {
            Self::Func(idx)
            | Self::Table(idx)
            | Self::Mem(idx)
            | Self::Global(idx)
            | Self::Tag(idx) => idx.unsigned_leb128_size(),
        }
    }
}
copy_push_bytes!(ExportDesc);
copy_byte_size!(ExportDesc);

/// A singular export from this WebAssembly file, providing a name and export descriptor!
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Export<'a> {
    pub name: NameType<'a>,
    pub desc: ExportDesc,
}

impl<'a> Export<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        self.desc.push_bytes(vec);
        self.name.push_bytes(vec);
    }
    pub fn byte_size(&self) -> usize {
        self.name.byte_size() + self.desc.byte_size()
    }
}
copy_push_bytes!(Export<'a>);
copy_byte_size!(Export<'a>);

/// The Export section, used to refer which functions should be exported and with what names!
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportSec<'a> {
    pub exports: VecType<'a, Export<'a>>,
}

impl<'a> ExportSec<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        self.exports.push_bytes(vec);
    }
    pub fn byte_size(&self) -> usize {
        self.exports.byte_size()
    }
}
copy_push_bytes!(ExportSec<'a>);
copy_byte_size!(ExportSec<'a>);

/// The Start section. Represents an optional starting function!
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartSec {
    pub start: FuncIdx,
}

impl StartSec {
    pub fn push_bytes(&self, vec: &mut BVec) {
        push_unsigned_leb128(self.start, vec);
    }
    pub fn byte_size(&self) -> usize {
        self.start.unsigned_leb128_size()
    }
}
copy_push_bytes!(StartSec);
copy_byte_size!(StartSec);

/// A value which represents an `Elem` in an `ElemSec` -- the element section!
/// In reality 0x01-0x03 of these would have an `ElemKind` before the final VecType,
///   but that's currently forced to 0x00 (ref func)
///
/// If Active, these will be copied during instantiation. If Passive, they will be copied
///   upon `table.init`. If Declarative, the specified value does not exist at runtime, but is
///   simply used to declare such for e.g. `ref.func`!
/// `Expr` means that instead of a `FuncIdx` being provided, an `Expr` is used as reference instead!
#[derive(Clone, Debug, PartialEq)]
#[repr(u8)]
pub enum Elem<'a> {
    Active(Expr<'a>, VecType<'a, FuncIdx>) = 0x00,
    Passive(VecType<'a, FuncIdx>) = 0x01,
    ActiveIdx(TableIdx, Expr<'a>, VecType<'a, FuncIdx>) = 0x02,
    Declarative(VecType<'a, FuncIdx>) = 0x03,
    ActiveExpr(Expr<'a>, VecType<'a, Expr<'a>>) = 0x04,
    PassiveExpr(RefType, VecType<'a, Expr<'a>>) = 0x05,
    ActiveIdxExpr(TableIdx, Expr<'a>, RefType, VecType<'a, Expr<'a>>) = 0x06,
    DeclarativeExpr(RefType, VecType<'a, Expr<'a>>) = 0x07,
}
impl_enum_discriminant!(Elem<'a>, u8);

impl<'a> Elem<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        let discriminant = self.discriminant();

        match self {
            Self::Active(offset, funcs) => {
                funcs.push_unsigned_leb128(vec);
                offset.push_bytes(vec);
                vec.push(discriminant);
            }
            Self::Passive(funcs) | Self::Declarative(funcs) => {
                funcs.push_unsigned_leb128(vec);
                vec.extend_from_slice(&[discriminant, 0x00]);
            }
            Self::ActiveIdx(tbl_idx, offset, funcs) => {
                funcs.push_unsigned_leb128(vec);
                vec.push(0x00);
                offset.push_bytes(vec);
                push_unsigned_leb128(*tbl_idx, vec);
                vec.push(discriminant);
            }
            Self::ActiveExpr(offset, init) => {
                init.push_bytes(vec);
                offset.push_bytes(vec);
                vec.push(discriminant);
            }
            Self::PassiveExpr(ref_type, init) | Self::DeclarativeExpr(ref_type, init) => {
                init.push_bytes(vec);
                ref_type.push_bytes(vec);
                vec.push(discriminant);
            }
            Self::ActiveIdxExpr(idx, offset, ref_type, init) => {
                init.push_bytes(vec);
                ref_type.push_bytes(vec);
                offset.push_bytes(vec);
                push_unsigned_leb128(*idx, vec);
                vec.push(discriminant);
            }
        }
    }

    pub fn byte_size(&self) -> usize {
        match self {
            Self::Active(offset, funcs) => 1 + offset.byte_size() + funcs.unsigned_leb128_size(),
            Self::Passive(funcs) | Self::Declarative(funcs) => 2 + funcs.unsigned_leb128_size(),
            Self::ActiveIdx(tbl_idx, offset, funcs) => {
                2 + tbl_idx.unsigned_leb128_size()
                    + offset.byte_size()
                    + funcs.unsigned_leb128_size()
            }
            Self::ActiveExpr(offset, init) => 1 + offset.byte_size() + init.byte_size(),
            Self::PassiveExpr(ref_type, init) | Self::DeclarativeExpr(ref_type, init) => {
                1 + ref_type.byte_size() + init.byte_size()
            }
            Self::ActiveIdxExpr(idx, offset, ref_type, init) => {
                1 + idx.unsigned_leb128_size()
                    + offset.byte_size()
                    + ref_type.byte_size()
                    + init.byte_size()
            }
        }
    }
}
copy_push_bytes!(Elem<'a>);
copy_byte_size!(Elem<'a>);

/// The Element section, used to initialize specific parts of lists to known values!
#[derive(Clone, Debug, PartialEq)]
pub struct ElemSec<'a> {
    pub elems: VecType<'a, Elem<'a>>,
}

impl<'a> ElemSec<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        self.elems.push_bytes(vec);
    }
    pub fn byte_size(&self) -> usize {
        self.elems.byte_size()
    }
}
copy_push_bytes!(ElemSec<'a>);
copy_byte_size!(ElemSec<'a>);

/// A count for the number of locals of a specific type, along with what type is being specified!
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Locals {
    pub num: u32,
    pub local_type: ValType,
}

impl Locals {
    pub fn push_bytes(&self, vec: &mut BVec) {
        self.local_type.push_bytes(vec);
        push_unsigned_leb128(self.num, vec);
    }

    pub fn byte_size(&self) -> usize {
        self.num.unsigned_leb128_size() + self.local_type.byte_size()
    }
}
copy_push_bytes!(Locals);
copy_byte_size!(Locals);

/// A Function, specifying locals and the code for execution!
#[derive(Clone, Debug, PartialEq)]
pub struct Func<'a> {
    pub locals: VecType<'a, Locals>,
    pub expr: Expr<'a>,
}

impl<'a> Func<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        self.expr.push_bytes(vec);
        self.locals.push_bytes(vec);
    }

    pub fn byte_size(&self) -> usize {
        self.locals.byte_size() + self.expr.byte_size()
    }
}
copy_push_bytes!(Func<'a>);
copy_byte_size!(Func<'a>);

/// A Code, which holds various individual "functions" for the code!
#[derive(Clone, Debug, PartialEq)]
pub struct Code<'a> {
    pub code: Func<'a>,
}

impl<'a> Code<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        // By doing this, we don't need to use `byte_size`, saving much computation!
        // This is the entire motivation behind using `BVec`
        let start_size = vec.len();
        self.code.push_bytes(vec);
        let end_size = vec.len();
        push_unsigned_leb128(end_size - start_size, vec);
    }

    pub fn byte_size(&self) -> usize {
        let len = self.code.byte_size();
        len + len.unsigned_leb128_size()
    }
}
copy_push_bytes!(Code<'a>);
copy_byte_size!(Code<'a>);

/// The Code section! Used for storing all of the! Code! within functions!
#[derive(Clone, Debug, PartialEq)]
pub struct CodeSec<'a> {
    pub codes: VecType<'a, Code<'a>>,
}

impl<'a> CodeSec<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        self.codes.push_bytes(vec);
    }
    pub fn byte_size(&self) -> usize {
        self.codes.byte_size()
    }
}
copy_push_bytes!(CodeSec<'a>);
copy_byte_size!(CodeSec<'a>);

/// A Data! If Active, it will be initialized at runtime, optionally with a specified Memory index.
/// If Passive, it will be initialized whenever `memory.init` is executed!
#[derive(Clone, Debug, PartialEq)]
#[repr(u8)]
pub enum Data<'a> {
    Active(Expr<'a>, VecType<'a, u8>),
    Passive(VecType<'a, u8>),

    // As commented on `MemIdx` itself, only one memory is currently allowed right now, so this
    //   first value should remain 0x00 to confirm to the standards
    // Despite this, prohibiting control of this value doesn't feel right if one knows what they're doing
    ActiveIdx(MemIdx, Expr<'a>, VecType<'a, u8>),
}

impl<'a> Data<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        match self {
            Self::Active(offset, data) => {
                data.push_bytes(vec);
                offset.push_bytes(vec);
            }
            Self::Passive(data) => {
                data.push_bytes(vec);
            }
            Self::ActiveIdx(mem_idx, offset, data) => {
                data.push_bytes(vec);
                offset.push_bytes(vec);
                push_unsigned_leb128(*mem_idx, vec);
            }
        }
    }

    pub fn byte_size(&self) -> usize {
        match self {
            Self::Active(offset, data) => offset.byte_size() + data.byte_size(),
            Self::Passive(data) => data.byte_size(),
            Self::ActiveIdx(mem_idx, offset, data) => {
                mem_idx.unsigned_leb128_size() + offset.byte_size() + data.byte_size()
            }
        }
    }
}
copy_push_bytes!(Data<'a>);
copy_byte_size!(Data<'a>);

/// The Data section! Used to initialize various parts of memory!
#[derive(Clone, Debug, PartialEq)]
pub struct DataSec<'a> {
    pub datas: VecType<'a, Data<'a>>,
}

impl<'a> DataSec<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        self.datas.push_bytes(vec);
    }
    pub fn byte_size(&self) -> usize {
        self.datas.byte_size()
    }
}
copy_push_bytes!(DataSec<'a>);
copy_byte_size!(DataSec<'a>);

/// The Data Count Section, which should store how many segments are in the Data section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataCountSec {
    // WASM is an awful creation
    pub count: u32,
}

impl DataCountSec {
    pub fn push_bytes(&self, vec: &mut BVec) {
        push_unsigned_leb128(self.count, vec);
    }
    pub fn byte_size(&self) -> usize {
        self.count.unsigned_leb128_size()
    }
}
copy_push_bytes!(DataCountSec);
copy_byte_size!(DataCountSec);

/// The Tag section! Used for WebAssembly exception types!
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TagSec<'a> {
    pub tags: VecType<'a, TagType>,
}

impl<'a> TagSec<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        self.tags.push_bytes(vec);
    }
    pub fn byte_size(&self) -> usize {
        self.tags.byte_size()
    }
}
copy_push_bytes!(TagSec<'a>);
copy_byte_size!(TagSec<'a>);

/// A single WebAssembly section!
#[derive(Clone, Debug, PartialEq)]
#[repr(u8)]
pub enum WASMSection<'a> {
    Custom(CustomSec<'a>) = 0x00,
    Type(TypeSec<'a>) = 0x01,
    Import(ImportSec<'a>) = 0x02,
    Func(FuncSec<'a>) = 0x03,
    Table(TableSec<'a>) = 0x04,
    Memory(MemorySec<'a>) = 0x05,
    Global(GlobalSec<'a>) = 0x06,
    Export(ExportSec<'a>) = 0x07,
    Start(StartSec) = 0x08,
    Element(ElemSec<'a>) = 0x09,
    Code(CodeSec<'a>) = 0x0a,
    Data(DataSec<'a>) = 0x0b,
    DataCount(DataCountSec) = 0x0c,
    Tag(TagSec<'a>) = 0x0d,
}
impl_enum_discriminant!(WASMSection<'a>, u8);

impl<'a> WASMSection<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        // Type of this section
        let start_len = vec.len();

        match self {
            Self::Custom(sec) => sec.push_bytes(vec),
            Self::Type(sec) => sec.push_bytes(vec),
            Self::Import(sec) => sec.push_bytes(vec),
            Self::Func(sec) => sec.push_bytes(vec),
            Self::Table(sec) => sec.push_bytes(vec),
            Self::Memory(sec) => sec.push_bytes(vec),
            Self::Global(sec) => sec.push_bytes(vec),
            Self::Export(sec) => sec.push_bytes(vec),
            Self::Start(sec) => sec.push_bytes(vec),
            Self::Element(sec) => sec.push_bytes(vec),
            Self::Code(sec) => sec.push_bytes(vec),
            Self::Data(sec) => sec.push_bytes(vec),
            Self::DataCount(sec) => sec.push_bytes(vec),
            Self::Tag(sec) => sec.push_bytes(vec),
        }

        let end_len = vec.len();

        // Push the length!
        // This is like the entire reason BVecs are used at all
        push_unsigned_leb128(end_len - start_len, vec);

        vec.push(self.discriminant());
    }

    pub fn byte_size(&self) -> usize {
        let section_len = match self {
            Self::Custom(sec) => sec.byte_size(),
            Self::Type(sec) => sec.byte_size(),
            Self::Import(sec) => sec.byte_size(),
            Self::Func(sec) => sec.byte_size(),
            Self::Table(sec) => sec.byte_size(),
            Self::Memory(sec) => sec.byte_size(),
            Self::Global(sec) => sec.byte_size(),
            Self::Export(sec) => sec.byte_size(),
            Self::Start(sec) => sec.byte_size(),
            Self::Element(sec) => sec.byte_size(),
            Self::Code(sec) => sec.byte_size(),
            Self::Data(sec) => sec.byte_size(),
            Self::DataCount(sec) => sec.byte_size(),
            Self::Tag(sec) => sec.byte_size(),
        };

        1 + section_len.unsigned_leb128_size() + section_len
    }
}
copy_push_bytes!(WASMSection<'a>);
copy_byte_size!(WASMSection<'a>);

/// A whole WebAssembly module, containing all sections!
#[derive(Clone, Debug, PartialEq)]
pub struct WASMModule<'a> {
    pub sections: Vec<WASMSection<'a>>,
}

impl<'a> WASMModule<'a> {
    pub fn push_bytes(&self, vec: &mut BVec) {
        let mut idx = self.sections.len();
        while idx != 0 {
            idx -= 1;
            self.sections[idx].push_bytes(vec);
        }

        vec.extend_from_slice(&[
            0x00, 0x61, 0x73, 0x6d, // Magic
            0x01, 0x00, 0x00, 0x00, // Version (little endian)
        ]);
    }

    pub fn byte_size(&self) -> usize {
        let mut total_len = 8; // Magic + version

        for section in &self.sections {
            total_len += section.byte_size();
        }

        total_len
    }
}

copy_push_bytes!(WASMModule<'a>);
copy_byte_size!(WASMModule<'a>);
