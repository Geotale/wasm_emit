pub mod api;
pub mod backwards_vec;
mod common;
pub mod encoding;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_encode_decode() {
        use api::*;
        use backwards_vec::BVec;
        use encoding::file::*;
        use encoding::opcodes::*;
        use encoding::types::*;

        // Create the Type section for a void function
        let type_sec = TypeSec {
            types: VecType::Slice(&[RecType::One(SubType::SubFinalNone(CompType::Func(
                // Type 0: func () -> ()
                FuncType {
                    param_types: VecType::Slice(&[]),
                    result_types: VecType::Slice(&[]),
                },
            )))]),
        };

        // Create a Function section for the type
        let func_sec = FuncSec {
            // Func 0: Type 0: func () -> ()
            funcs: VecType::Slice(&[0]),
        };

        // Initialize the Memory with mostly all 0s!
        let mut memory_vec = Vec::new();
        let len = 10;
        for _i in 0..len {
            memory_vec.push(MemType::Min64(0));
        }
        // Fun extra value for experimentation
        memory_vec.push(MemType::Min64(0xffffffffffffffff));

        // Append the Memory section!
        let mem_sec = MemorySec {
            memories: VecType::Vec(memory_vec),
        };

        // Export this function we've created
        let export_sec = ExportSec {
            exports: VecType::Slice(&[Export {
                name: NameType::Str("empty_func"),
                // Func 0
                desc: ExportDesc::Func(0),
            }]),
        };

        // Add some code for this function--
        let mut instr_vec = Vec::new();
        let got_local = local_get(0);
        let operation = local_set(0, &got_local);
        operation.emit_ops_to_vec(&mut instr_vec);

        let func0_code = Func {
            // One singular unused local
            locals: VecType::Slice(&[Locals {
                num: 1,
                local_type: ValType::I32,
            }]),

            // Code is just some super complex instruction, then `end`
            expr: Expr {
                instrs: VecType::Slice(&[
                    Opcode::Simd(SimdOpcode::V128Load8Lane(
                        MemArg::MemIdx(0x10, len, 0xffffffffffffffff),
                        0x0f,
                    )),
                    Opcode::End,
                ]),
            },
        };

        let code_sec = CodeSec {
            codes: VecType::Slice(&[Code { code: func0_code }]),
        };

        // Build the module!
        let module = WASMModule {
            sections: vec![
                WASMSection::Type(type_sec),
                WASMSection::Func(func_sec),
                WASMSection::Memory(mem_sec),
                WASMSection::Export(export_sec),
                WASMSection::Code(code_sec),
            ],
        };

        let mut result_vec = BVec::new();
        module.push_bytes(&mut result_vec);

        // The expected result!
        const EXPECTED_RESULT: [u8; 91] = [
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x04, 0x01, 0x60, 0x00, 0x00,
            0x03, 0x02, 0x01, 0x00, 0x05, 0x20, 0x0b, 0x04, 0x00, 0x04, 0x00, 0x04, 0x00, 0x04,
            0x00, 0x04, 0x00, 0x04, 0x00, 0x04, 0x00, 0x04, 0x00, 0x04, 0x00, 0x04, 0x00, 0x04,
            0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x01, 0x07, 0x0e, 0x01, 0x0a,
            0x65, 0x6d, 0x70, 0x74, 0x79, 0x5f, 0x66, 0x75, 0x6e, 0x63, 0x00, 0x00, 0x0a, 0x15,
            0x01, 0x13, 0x01, 0x01, 0x7f, 0xfd, 0x54, 0x50, 0x0a, 0xff, 0xff, 0xff, 0xff, 0xff,
            0xff, 0xff, 0xff, 0xff, 0x01, 0x0f, 0x0b,
        ];

        assert_eq!(module, module, "Module is somehow not equal to itself!");
        assert_eq!(
            module.byte_size(),
            result_vec.len(),
            "Byte size of created module did not have matching length!"
        );
        assert_eq!(
            &EXPECTED_RESULT,
            result_vec.as_slice(),
            "Unsuccessful in building simple WASM file!"
        );
    }
}
