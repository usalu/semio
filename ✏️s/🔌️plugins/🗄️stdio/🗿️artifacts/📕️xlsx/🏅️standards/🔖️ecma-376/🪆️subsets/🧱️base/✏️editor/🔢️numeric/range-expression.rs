//! 📐 Incremental recognition of a bounded rectangular numeric expression.
use super::lexer::{LexerStatus,NumericLexer,NumericToken};

/// 📐 A completed local rectangle and its optional scalar operation.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct RangeExpression { first_row:u32,first_col:u32,last_row:u32,last_col:u32,operation:Option<(char,f64)> }

impl RangeExpression {
    /// 📏 Reports the normalized dimensions for destination shape validation.
    pub fn shape(&self)->(u32,u32){(self.last_row-self.first_row+1,self.last_col-self.first_col+1)}
    /// 📍 Returns a row-major coordinate only inside the proved rectangle.
    pub fn coordinate(&self,index:u64)->Option<(u32,u32)>{
        let width=u64::from(self.last_col.checked_sub(self.first_col)?.checked_add(1)?);
        let height=u64::from(self.last_row.checked_sub(self.first_row)?.checked_add(1)?);
        if index>=width.checked_mul(height)?{return None;}
        Some((self.first_row.checked_add(u32::try_from(index/width).ok()?)?,self.first_col.checked_add(u32::try_from(index%width).ok()?)?))
    }
    /// 🧮 Returns the scalar operation to apply after reading each cell.
    pub fn operation(&self)->Option<(char,f64)>{self.operation}
}

/// 🚦 Unsupported or invalid syntax is returned to the general formula owner.
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum RangeExpressionStatus { Progress,NeedGeneral,Complete(RangeExpression) }

/// 🧭 Holds bounded scan state; the caller authenticates the unchanged formula each turn.
pub struct RangeExpressionScanner { offset:usize,phase:u8,col:u32,row:u32,first:Option<(u32,u32)>,second:Option<(u32,u32)>,op:Option<char>,suffix:usize,lexer:NumericLexer,number:Option<f64>,sign:f64,status:RangeExpressionStatus }

impl RangeExpressionScanner {
    /// 🌱 Creates an untrusted recognition cursor; no result exists before completion.
    pub fn new()->Self{Self{offset:0,phase:0,col:0,row:0,first:None,second:None,op:None,suffix:0,lexer:NumericLexer::default(),number:None,sign:1.0,status:RangeExpressionStatus::Progress}}
    fn general(&mut self)->(usize,RangeExpressionStatus){self.status=RangeExpressionStatus::NeedGeneral;(1,self.status)}
    fn finish(&mut self)->(usize,RangeExpressionStatus){
        let (Some(a),Some(b))=(self.first,self.second) else{return self.general()};
        let (first_row,last_row)=(a.0.min(b.0),a.0.max(b.0));let (first_col,last_col)=(a.1.min(b.1),a.1.max(b.1));
        let count=u64::from(last_row-first_row+1)*u64::from(last_col-first_col+1);
        if count>1024{return self.general();}
        let operation=match (self.op,self.number){(None,None)=>None,(Some(op),Some(value))=>Some((op,value*self.sign)),_=>return self.general()};
        self.status=RangeExpressionStatus::Complete(RangeExpression{first_row,first_col,last_row,last_col,operation});(1,self.status)
    }
    /// ⏭ Performs one bounded lexical action; zero fuel never advances the cursor.
    pub fn advance(&mut self,input:&str,fuel:usize)->Result<(usize,RangeExpressionStatus),&'static str>{
        if !matches!(self.status,RangeExpressionStatus::Progress){return Ok((0,self.status));}
        if fuel==0{return Ok((0,self.status));}
        if input.len()>1024{return Ok(self.general());}
        if self.phase==5 {
            let (_,status)=self.lexer.advance(input.get(self.suffix..).ok_or("range source changed")?,1)?;
            match status {
                LexerStatus::Progress=>{},
                LexerStatus::Token(NumericToken::Minus) if self.number.is_none()&&self.sign==1.0=>self.sign=-1.0,
                LexerStatus::Token(NumericToken::Number(value)) if self.number.is_none()&&value.is_finite()=>self.number=Some(value),
                LexerStatus::Complete=>return Ok(self.finish()),
                _=>return Ok(self.general()),
            }
            return Ok((1,self.status));
        }
        let ch=input.as_bytes().get(self.offset).copied();
        match self.phase {
            0|2=>{
                if ch==Some(b'$'){self.offset+=1;self.phase+=1;return Ok((1,self.status));}
                self.phase+=1;
            },
            _=>{}
        }
        match self.phase {
            1|3=>match ch {
                Some(c) if c.is_ascii_alphabetic()&&self.row==0=>{self.col=match self.col.checked_mul(26).and_then(|v|v.checked_add(u32::from(c.to_ascii_uppercase()-b'A'+1))){Some(v) if v<=16384=>v,_=>return Ok(self.general())};self.offset+=1;},
                Some(b'$') if self.col>0&&self.row==0=>{self.phase+=6;self.offset+=1;},
                Some(c) if c.is_ascii_digit()&&self.col>0=>{if self.row==0&&c==b'0'{return Ok(self.general());}self.row=match self.row.checked_mul(10).and_then(|v|v.checked_add(u32::from(c-b'0'))){Some(v) if v<=1048576=>v,_=>return Ok(self.general())};self.offset+=1;},
                _ if self.row>0=>{let cell=(self.row,self.col-1);self.row=0;self.col=0;if self.phase==1{self.first=Some(cell);self.phase=4;}else{self.second=Some(cell);self.phase=6;}},
                _=>return Ok(self.general()),
            },
            7|9=>match ch {Some(c @ b'1'..=b'9')=>{self.row=u32::from(c-b'0');self.offset+=1;self.phase-=6;},_=>return Ok(self.general())},
            4=>if ch==Some(b':'){self.offset+=1;self.phase=2;}else{return Ok(self.general())},
            6=>match ch {None=>return Ok(self.finish()),Some(c) if c.is_ascii_whitespace()=>self.offset+=1,Some(c @ (b'+'|b'-'|b'*'|b'/'|b'^'))=>{self.op=Some(c as char);self.offset+=1;self.suffix=self.offset;self.phase=5;},_=>return Ok(self.general())},
            _=>return Err("invalid range scanner phase"),
        }
        Ok((1,self.status))
    }
}
