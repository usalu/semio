//! 📦 Owned lexer/parser lifecycle with pre-admitted storage and bounded retirement.
use super::lexer::{LexerStatus,NumericLexer,NumericToken};
use super::parser::{NumericParser,ParseOperator,ParseStatus};
use super::numeric::NumericInstruction;

/// 📏 Initial logical capacity requirements and actual retained capacities in bytes.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub(super) struct CompileStorage {pub formula:usize,pub operators:usize,pub program:usize}

/// 🚦 The formula is accepted only when the parser completes.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum CompileStatus {Progress,Ready,NeedGeneral,Invalid,Taken,Closed}

/// ♻️ One item visit or a separately admitted backing-allocation release.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum CompileClose {Work,Release(usize),Complete}

/// 🧷 Owns immutable source and pre-funded operator/postfix storage through every turn.
pub(super) struct NumericCompileOwner {
    formula:String,operators:Vec<ParseOperator>,program:Vec<NumericInstruction>,
    lexer:NumericLexer,parser:NumericParser,token:Option<NumericToken>,instruction:Option<NumericInstruction>,phase:u8,
}

impl NumericCompileOwner {
    /// 📏 Bounds the maximum operator and output element counts by input UTF-8 bytes.
    pub fn demand(formula_bytes:usize)->Result<CompileStorage,&'static str> {
        Ok(CompileStorage {formula:formula_bytes,operators:formula_bytes.checked_mul(std::mem::size_of::<ParseOperator>()).ok_or("operator capacity overflow")?,program:formula_bytes.checked_mul(std::mem::size_of::<NumericInstruction>()).ok_or("program capacity overflow")?})
    }
    /// 🌱 Takes already funded immutable input and empty vectors, returning all owners on refusal.
    pub fn new(formula:String,operators:Vec<ParseOperator>,program:Vec<NumericInstruction>)->Result<Self,(Self,&'static str)> {
        let owner=Self {formula,operators,program,lexer:NumericLexer::default(),parser:NumericParser::default(),token:None,instruction:None,phase:0};
        if !owner.operators.is_empty() || !owner.program.is_empty() || owner.operators.capacity()<owner.formula.len() || owner.program.capacity()<owner.formula.len() {return Err((owner,"numeric compile storage is not admitted"));}
        if owner.storage().is_err(){return Err((owner,"numeric compile storage overflow"));}
        Ok(owner)
    }
    /// 📏 Reports actual capacities so the original issuer can account for allocator effects.
    pub fn storage(&self)->Result<CompileStorage,&'static str> {
        Ok(CompileStorage {formula:self.formula.capacity(),operators:self.operators.capacity().checked_mul(std::mem::size_of::<ParseOperator>()).ok_or("operator storage overflow")?,program:self.program.capacity().checked_mul(std::mem::size_of::<NumericInstruction>()).ok_or("program storage overflow")?})
    }
    /// ⏭ Performs only one lexer, parser, token handoff, or funded output insertion step.
    pub fn advance(&mut self,fuel:usize)->Result<(usize,CompileStatus),&'static str> {
        use CompileStatus as S;
        match self.phase {5=>return Ok((0,S::Ready)),6=>return Ok((0,S::NeedGeneral)),7=>return Ok((0,S::Invalid)),8=>return Ok((0,S::Taken)),9|10=>return Ok((0,S::Closed)),_=>{}}
        if fuel==0{return Ok((0,S::Progress));}
        match self.phase {
            0=>{
                let (work,status)=self.parser.advance(&mut self.operators,1)?;
                match status {
                    ParseStatus::NeedToken=>{self.phase=1;return Ok((1,S::Progress));},
                    ParseStatus::Instruction(instruction)=>{self.instruction=Some(instruction);self.phase=4;},
                    ParseStatus::NeedOperators(_)=>return Err("admitted operator bound was exceeded"),
                    ParseStatus::Complete=>{self.phase=5;return Ok((work,S::Ready));},
                    ParseStatus::Invalid=>{self.phase=7;return Ok((work,S::Invalid));},
                    ParseStatus::Progress=>{},
                }
                Ok((work,S::Progress))
            }
            1=>{
                let (work,status)=self.lexer.advance(&self.formula,1)?;
                match status {
                    LexerStatus::Token(token)=>{self.token=Some(token);self.phase=2;},
                    LexerStatus::Complete=>self.phase=3,
                    LexerStatus::NeedGeneral=>{self.phase=6;return Ok((work,S::NeedGeneral));},
                    LexerStatus::Invalid=>{self.phase=7;return Ok((work,S::Invalid));},
                    LexerStatus::Progress=>{},
                }
                Ok((work,S::Progress))
            }
            2=>{let token=self.token.take().ok_or("numeric token missing")?;let (work,_)=self.parser.offer(token,1)?;self.phase=0;Ok((work,S::Progress))}
            3=>{let (work,_)=self.parser.end(1)?;self.phase=0;Ok((work,S::Progress))}
            4=>{
                if self.program.len()==self.program.capacity(){return Err("admitted program bound was exceeded");}
                self.program.push(self.instruction.take().ok_or("numeric instruction missing")?);self.phase=0;Ok((1,S::Progress))
            }
            _=>Err("invalid numeric compile phase"),
        }
    }
    /// 📤 Transfers the complete pre-funded program while retaining source and scratch owners.
    pub fn take_ready(&mut self)->Option<Vec<NumericInstruction>> {
        if self.phase!=5{return None;}self.phase=8;Some(std::mem::take(&mut self.program))
    }
    /// 🛑 Begins close; partial tokens or instructions contain no owned allocations.
    pub fn begin_close(&mut self){if self.phase!=10 {self.phase=9;self.token=None;self.instruction=None;}}
    /// 📉 Quotes the next item visit or exact currently retained capacity to release.
    pub fn next_close(&self)->Result<CompileClose,&'static str> {
        if self.phase==10{return Ok(CompileClose::Complete);} if self.phase!=9{return Err("numeric compile owner is not closing");}
        if !self.program.is_empty()||!self.operators.is_empty(){return Ok(CompileClose::Work);}
        let storage=self.storage()?;
        for bytes in [storage.program,storage.operators,storage.formula] {if bytes!=0{return Ok(CompileClose::Release(bytes));}}
        Ok(CompileClose::Complete)
    }
    /// ♻️ Retires one item or one fully funded backing allocation per turn.
    pub fn close(&mut self,fuel:usize,release:usize)->Result<(usize,usize,CompileClose),&'static str> {
        let demand=self.next_close()?;if demand==CompileClose::Complete {if self.phase==10 || fuel==0{return Ok((0,0,demand));}self.phase=10;return Ok((1,0,demand));}
        if fuel==0{return Ok((0,0,demand));}
        if demand==CompileClose::Work {if self.program.pop().is_none(){self.operators.pop();}return Ok((1,0,CompileClose::Work));}
        let CompileClose::Release(bytes)=demand else {unreachable!()};if release<bytes{return Ok((0,0,demand));}
        if self.program.capacity()!=0 {self.program=Vec::new();} else if self.operators.capacity()!=0 {self.operators=Vec::new();} else {self.formula=String::new();}
        Ok((1,bytes,CompileClose::Work))
    }
}
