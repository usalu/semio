//! 🌿 Incremental numeric precedence parsing into the retained postfix executor.
use super::lexer::NumericToken;
/// 🔢 A numeric or Boolean scalar in a validated expression.
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum NumericValue { Number(f64), Boolean(bool), Empty }
/// 🧾 One bounded postfix operation.
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum NumericInstruction { Push(NumericValue), Binary(char), Negate, Percent }

/// 📦 Operator storage belongs to the caller and must be admitted before growth.
#[derive(Clone,Copy,Debug)]
pub enum ParseOperator { Open, UnaryPlus, Negate, Binary(char) }

/// 🚦 Output instructions must remain private until Complete validates syntax.
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum ParseStatus { Progress, NeedToken, NeedOperators(usize), Instruction(NumericInstruction), Invalid, Complete }

/// 🧭 Retains at most one token and positions; operator storage remains external.
#[derive(Default)]
pub struct NumericParser { pending:Option<NumericToken>, expect_operand:bool, initialized:bool, ended:bool, terminal:u8 }

impl NumericParser {
    /// 🔎 Reports whether the next action needs a token from the authenticated lexer.
    pub fn needs_token(&self)->bool{self.initialized&&self.pending.is_none()&&!self.ended&&self.terminal==0}
    /// 📥 Admits one token only when the previous token is fully consumed.
    pub fn offer(&mut self, token:NumericToken, fuel:usize)->Result<(usize,ParseStatus),&'static str> {
        if self.terminal!=0 || self.ended || self.pending.is_some() {return Err("numeric parser cannot accept token");}
        if fuel==0 {return Ok((0,ParseStatus::NeedToken));}
        self.pending=Some(token);Ok((1,ParseStatus::Progress))
    }
    /// 🛑 Seals the input only after all tokens have been consumed.
    pub fn end(&mut self,fuel:usize)->Result<(usize,ParseStatus),&'static str> {
        if self.terminal!=0 || self.ended || self.pending.is_some(){return Err("numeric parser cannot end input");}
        if fuel==0{return Ok((0,ParseStatus::NeedToken));}self.ended=true;Ok((1,ParseStatus::Progress))
    }
    fn precedence(op:ParseOperator)->u8 {match op {ParseOperator::Open=>0,ParseOperator::Binary('+'|'-')=>1,ParseOperator::Binary('*'|'/')=>2,ParseOperator::Binary('^')=>3,ParseOperator::UnaryPlus|ParseOperator::Negate=>4,_=>0}}
    fn popped(op:ParseOperator)->Option<NumericInstruction> {match op {ParseOperator::Binary(ch)=>Some(NumericInstruction::Binary(ch)),ParseOperator::Negate=>Some(NumericInstruction::Negate),_=>None}}
    fn invalid(&mut self)->(usize,ParseStatus){self.terminal=2;(1,ParseStatus::Invalid)}
    fn push(operators:&mut Vec<ParseOperator>,op:ParseOperator)->Result<(usize,ParseStatus),&'static str> {
        let need=operators.len().checked_add(1).ok_or("numeric operator capacity overflow")?;
        if operators.capacity()<need{return Ok((0,ParseStatus::NeedOperators(need)));}
        operators.push(op);Ok((1,ParseStatus::Progress))
    }
    /// ⏭ Performs one precedence-stack operation or emits one postfix instruction.
    pub fn advance(&mut self,operators:&mut Vec<ParseOperator>,fuel:usize)->Result<(usize,ParseStatus),&'static str> {
        use NumericToken as T;use NumericInstruction as I;use NumericValue as V;use ParseStatus as S;
        match self.terminal {1=>return Ok((0,S::Complete)),2=>return Ok((0,S::Invalid)),_=>{}}
        if fuel==0{return Ok((0,S::Progress));}
        if !self.initialized {self.expect_operand=true;self.initialized=true;return Ok((1,S::Progress));}
        let Some(token)=self.pending else {
            if !self.ended{return Ok((0,S::NeedToken));}
            if self.expect_operand{return Ok(self.invalid());}
            if let Some(op)=operators.pop(){
                if matches!(op,ParseOperator::Open){return Ok(self.invalid());}
                return Ok((1,Self::popped(op).map_or(S::Progress,S::Instruction)));
            }
            self.terminal=1;return Ok((1,S::Complete));
        };
        match token {
            T::Number(n) if self.expect_operand=>{self.pending=None;self.expect_operand=false;Ok((1,S::Instruction(I::Push(V::Number(n)))))},
            T::Boolean(b) if self.expect_operand=>{self.pending=None;self.expect_operand=false;Ok((1,S::Instruction(I::Push(V::Boolean(b)))))},
            T::Open if self.expect_operand=>{
                let result=Self::push(operators,ParseOperator::Open)?;if result.0!=0 {self.pending=None;}Ok(result)
            },
            T::Plus|T::Minus if self.expect_operand=>{
                let op=if matches!(token,T::Plus){ParseOperator::UnaryPlus}else{ParseOperator::Negate};
                let result=Self::push(operators,op)?;if result.0!=0 {self.pending=None;}Ok(result)
            },
            T::Percent if !self.expect_operand=>{self.pending=None;Ok((1,S::Instruction(I::Percent)))},
            T::Close if !self.expect_operand=>{
                let Some(top)=operators.pop() else {return Ok(self.invalid());};
                if matches!(top,ParseOperator::Open){self.pending=None;return Ok((1,S::Progress));}
                Ok((1,Self::popped(top).map_or(S::Progress,S::Instruction)))
            },
            T::Plus|T::Minus|T::Multiply|T::Divide|T::Power if !self.expect_operand=>{
                let op=ParseOperator::Binary(match token {T::Plus=>'+',T::Minus=>'-',T::Multiply=>'*',T::Divide=>'/',T::Power=>'^',_=>unreachable!()});
                if operators.last().is_some_and(|top|Self::precedence(*top)>=Self::precedence(op)) {
                    let top=operators.pop().ok_or("numeric operator missing")?;
                    return Ok((1,Self::popped(top).map_or(S::Progress,S::Instruction)));
                }
                let result=Self::push(operators,op)?;if result.0!=0 {self.pending=None;self.expect_operand=true;}Ok(result)
            },
            _=>Ok(self.invalid()),
        }
    }
}
