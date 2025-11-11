use crate::instruction::Instruction;

use super::Processor;

pub trait ExecOn {
    fn exec_on(&self, proc: &mut Processor);
}

mod math {
    use super::{ExecOn, Processor};
    use crate::instruction::math::*;

    impl ExecOn for Add {
        fn exec_on(&self, proc: &mut Processor) {
            proc[self.result] = proc[self.a] + proc[self.b];
            proc.inc_ip();
        }
    }

    impl ExecOn for AddImmediate<u32> {
        fn exec_on(&self, proc: &mut Processor) {
            proc[self.result] = proc[self.a] + self.b.0;
            proc.inc_ip();
        }
    }
}

impl ExecOn for Instruction<u32> {
    fn exec_on(&self, proc: &mut Processor) {
        match self {
            Instruction::Add(op) => op.exec_on(proc),
            Instruction::AddImmediate(op) => op.exec_on(proc),
        }
    }
}
