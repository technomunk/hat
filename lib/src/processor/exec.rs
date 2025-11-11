use crate::instruction::Instruction;

use super::Processor;

type Hardware = Processor;

/// Trait for individual instruction implementation
///
/// Takes hardware to be executed on
pub trait ExecOn {
    fn exec_on(&self, hw: &mut Hardware);
}

mod math {
    use super::{ExecOn, Hardware};
    use crate::instruction::math::*;

    impl ExecOn for Add {
        fn exec_on(&self, hw: &mut Hardware) {
            hw[self.result] = hw[self.a] + hw[self.b];
            hw.inc_ip();
        }
    }

    impl ExecOn for AddImmediate<u32> {
        fn exec_on(&self, hw: &mut Hardware) {
            hw[self.result] = hw[self.a] + self.b.0;
            hw.inc_ip();
        }
    }
}

mod io {
    use super::{ExecOn, Processor};
    use crate::instruction::io::*;

    impl ExecOn for Get {
        fn exec_on(&self, hw: &mut super::Hardware) {
            todo!("Implement hardware ports")
        }
    }

    impl ExecOn for GetImmediate<u16> {
        fn exec_on(&self, hw: &mut super::Hardware) {
            todo!("Implement hardware ports")
        }
    }

    impl ExecOn for Put {
        fn exec_on(&self, hw: &mut super::Hardware) {
            todo!("Implement hardware ports")
        }
    }

    impl ExecOn for PutImmediate<u16> {
        fn exec_on(&self, hw: &mut super::Hardware) {
            todo!("Implement hardware ports")
        }
    }
}

impl ExecOn for Instruction<u32, u16> {
    fn exec_on(&self, hw: &mut Hardware) {
        match self {
            Instruction::Add(op) => op.exec_on(hw),
            Instruction::AddImmediate(op) => op.exec_on(hw),
            Instruction::Get(op) => op.exec_on(hw),
            Instruction::GetImmediate(op) => op.exec_on(hw),
            Instruction::Put(op) => op.exec_on(hw),
            Instruction::PutImmediate(op) => op.exec_on(hw),
        }
    }
}
