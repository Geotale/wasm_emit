#![allow(dead_code)]

use crate::encoding::opcodes::*;

#[derive(Clone, Debug, PartialEq)]
enum ArgCount<'a> {
    None,
    One(&'a Instruction<'a>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Instruction<'a> {
    opcode: Opcode<'a>,
    operands: ArgCount<'a>,
}

impl<'a> Instruction<'a> {
    pub fn emit_ops_to_vec(&self, vec: &mut Vec<Opcode<'a>>) {
        match self.operands {
            ArgCount::None => {}
            ArgCount::One(arg0) => arg0.emit_ops_to_vec(vec),
        }

        vec.push(self.opcode.clone());
    }
}

pub fn local_get<'a>(idx: u32) -> Instruction<'a> {
    Instruction {
        opcode: Opcode::LocalGet(idx),
        operands: ArgCount::None,
    }
}

pub fn local_set<'a>(idx: u32, value: &'a Instruction<'a>) -> Instruction<'a> {
    Instruction {
        opcode: Opcode::LocalSet(idx),
        operands: ArgCount::One(value),
    }
}
