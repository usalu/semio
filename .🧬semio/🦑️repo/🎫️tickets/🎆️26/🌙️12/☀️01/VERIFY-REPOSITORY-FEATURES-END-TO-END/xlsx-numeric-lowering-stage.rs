//! 🌿 Incremental lowering of the existing numeric Expr subset to postfix instructions.
use super::Expr;
use super::numeric::{NumericInstruction, NumericValue};

/// 📦 A borrowed AST frame; the caller must keep the actual expression owner alive.
#[derive(Clone, Copy)]
pub(super) struct LowerFrame<'a> { expression: &'a Expr, phase: u8 }

/// 🚦 Each instruction must stay private until Complete validates the whole expression.
#[derive(Debug, PartialEq)]
pub(super) enum LowerStatus { Progress, NeedFrames(usize), Instruction(NumericInstruction), Unsupported, Complete }

/// 🧭 Retains only stack depth; caller-owned frame slots contain immutable borrows.
#[derive(Default)]
pub(super) struct NumericLowerCursor { depth: usize, started: bool, terminal: u8 }

impl NumericLowerCursor {
    /// ⏭ Visits one AST node or emits one postfix instruction per work unit.
    pub fn advance<'a>(&mut self, expression: &'a Expr, frames: &mut [Option<LowerFrame<'a>>], fuel: usize) -> Result<(usize,LowerStatus), &'static str> {
        use LowerStatus as S;
        use NumericInstruction as I;
        use NumericValue as V;
        if self.terminal==1 { return Ok((0,S::Complete)); }
        if self.terminal==2 { return Ok((0,S::Unsupported)); }
        if fuel==0 { return Ok((0,S::Progress)); }
        if !self.started {
            if frames.is_empty() { return Ok((0,S::NeedFrames(1))); }
            if frames[0].is_some() { return Err("lowering frame not empty"); }
            frames[0]=Some(LowerFrame {expression,phase:0}); self.depth=1; self.started=true;
            return Ok((1,S::Progress));
        }
        if self.depth==0 { self.terminal=1; return Ok((1,S::Complete)); }
        if self.depth>frames.len() { return Err("lowering frames changed"); }
        let frame=frames[self.depth-1].ok_or("lowering frame missing")?;
        let (child, emitted)=match (frame.expression,frame.phase) {
            (Expr::Num(n),0)=>(None,Some(I::Push(V::Number(*n)))),
            (Expr::Bool(b),0)=>(None,Some(I::Push(V::Boolean(*b)))),
            (Expr::Neg(child),0) | (Expr::Percent(child),0)=>(Some(child.as_ref()),None),
            (Expr::Neg(_),1)=>(None,Some(I::Negate)),
            (Expr::Percent(_),1)=>(None,Some(I::Percent)),
            (Expr::Binary(op,left,_),0) if matches!(op,'+'|'-'|'*'|'/'|'^')=>(Some(left.as_ref()),None),
            (Expr::Binary(op,_,right),1) if matches!(op,'+'|'-'|'*'|'/'|'^')=>(Some(right.as_ref()),None),
            (Expr::Binary(op,_,_),2) if matches!(op,'+'|'-'|'*'|'/'|'^')=>(None,Some(I::Binary(*op))),
            (Expr::Str(_) | Expr::Error(_) | Expr::Cell(_) | Expr::Range(..) | Expr::Name(_) | Expr::Compare(..) | Expr::Call(..) | Expr::Binary(..),_)=>{ self.terminal=2; return Ok((1,S::Unsupported)); },
            _=>return Err("invalid lowering frame"),
        };
        if let Some(child)=child {
            let needed=self.depth.checked_add(1).ok_or("lowering depth overflow")?;
            if frames.len()<needed { return Ok((0,S::NeedFrames(needed))); }
            if frames[self.depth].is_some() { return Err("lowering frame not empty"); }
            frames[self.depth-1].as_mut().ok_or("lowering frame missing")?.phase+=1;
            frames[self.depth]=Some(LowerFrame {expression:child,phase:0}); self.depth+=1;
            return Ok((1,S::Progress));
        }
        frames[self.depth-1]=None; self.depth-=1;
        Ok((1,S::Instruction(emitted.ok_or("lowering instruction missing")?)))
    }
}
