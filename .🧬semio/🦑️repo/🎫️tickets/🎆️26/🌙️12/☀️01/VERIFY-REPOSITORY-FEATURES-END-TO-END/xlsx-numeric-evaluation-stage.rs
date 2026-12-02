//! 🧮 Resumable numeric expression execution using the existing scalar calculator.
use super::{binary_value, finite, Fail, Val};

/// 🔢 Scalar operands that require no retained string ownership.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum NumericValue { Number(f64), Boolean(bool), Empty }

impl NumericValue {
    fn into_val(self) -> Val { match self { Self::Number(n)=>Val::Num(n), Self::Boolean(b)=>Val::Bool(b), Self::Empty=>Val::Empty } }
}

/// 🧾 Immutable, left-to-right postfix instructions for a validated numeric expression.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum NumericInstruction { Push(NumericValue), Binary(char), Negate, Percent }

/// 🚦 The caller admits and initializes stack slots separately from work grants.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum NumericStatus { Progress, NeedSlots(usize), Value(NumericValue), Failure(Fail) }

/// 🧭 Retains instruction and stack positions without allocating or borrowing the program.
#[derive(Default)]
pub(super) struct NumericCursor { next: usize, depth: usize, terminal: Option<NumericStatus> }

impl NumericCursor {
    /// ⏭ Executes one instruction, preserving left-before-right failure ordering.
    pub fn advance(&mut self, program: &[NumericInstruction], stack: &mut [Option<NumericValue>], fuel: usize) -> Result<(usize, NumericStatus), &'static str> {
        use NumericInstruction as I;
        use NumericStatus as S;
        if let Some(result)=&self.terminal { return Ok((0,result.clone())); }
        if fuel==0 { return Ok((0,S::Progress)); }
        if self.depth>stack.len() || self.next>program.len() { return Err("numeric inputs changed"); }
        let Some(instruction)=program.get(self.next).copied() else {
            if self.depth!=1 { return Err("invalid numeric expression stack"); }
            let value=stack.get_mut(0).and_then(Option::take).ok_or("numeric stack changed")?;
            let status=S::Value(value); self.terminal=Some(status.clone()); return Ok((1,status));
        };
        if let I::Push(value)=instruction {
            if self.depth>=stack.len() { return Ok((0,S::NeedSlots(self.depth.checked_add(1).ok_or("numeric stack overflow")?))); }
            if stack[self.depth].is_some() { return Err("numeric stack slot is not empty"); }
            stack[self.depth]=Some(value); self.depth+=1; self.next+=1; return Ok((1,S::Progress));
        }
        let result=match instruction {
            I::Binary(operator) => {
                if !matches!(operator,'+'|'-'|'*'|'/'|'^') { return Err("invalid numeric operator"); }
                if self.depth<2 { return Err("numeric stack underflow"); }
                let left=stack[self.depth-2].take().ok_or("numeric stack changed")?;
                let right=stack[self.depth-1].take().ok_or("numeric stack changed")?;
                self.depth-=1;
                binary_value(operator,left.into_val(),right.into_val())
            }
            I::Negate | I::Percent => {
                if self.depth<1 { return Err("numeric stack underflow"); }
                let value=stack[self.depth-1].take().ok_or("numeric stack changed")?.into_val().number();
                value.and_then(|number| finite(if matches!(instruction,I::Negate) {-number} else {number/100.0}))
            }
            I::Push(_)=>unreachable!(),
        };
        self.next+=1;
        match result {
            Ok(Val::Num(value)) => { stack[self.depth-1]=Some(NumericValue::Number(value)); Ok((1,S::Progress)) }
            Err(failure) => { self.depth=0; let status=S::Failure(failure); self.terminal=Some(status.clone()); Ok((1,status)) }
            _ => Err("calculator returned nonnumeric value"),
        }
    }
}
