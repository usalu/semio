//! 🔢 Incremental exact-integer subset of an original numeric XML lexeme.

/// 🚦️ Bounded numeric interpretation, with no conclusion for unsupported spellings.
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum NumericLexeme { Empty, Number(f64), Unsupported }

/// 🔢 Scans one unchanged XML-decoded scalar without copying or parsing it monolithically.
#[derive(Default)]
pub struct NumericLexemeCursor { offset:usize, magnitude:u64, digits:bool, negative:bool, state:u8, done:bool, value:Option<NumericLexeme> }
impl NumericLexemeCursor {
    /// ⏭️ Inspects at most `maximum` Unicode scalar values of the same original text.
    pub fn advance(&mut self,text:&str,maximum:usize)->Result<usize,&'static str>{
        if self.done||maximum==0{return Ok(0)}
        if text.len()>384 {self.done=true;self.value=Some(NumericLexeme::Unsupported);return Ok(0)}
        let mut used=0;
        while used<maximum&&self.offset<text.len(){
            let c=text.get(self.offset..).ok_or("numeric source changed")?.chars().next().ok_or("numeric source changed")?;
            self.offset+=c.len_utf8();used+=1;
            match self.state {
                0 if c.is_whitespace()=>{},
                0 if c=='+'||c=='-'=>{self.negative=c=='-';self.state=1;},
                0|1|2 if c.is_ascii_digit()=>{
                    self.digits=true;self.state=2;
                    let digit=u64::from(c as u8-b'0');
                    match self.magnitude.checked_mul(10).and_then(|n|n.checked_add(digit)) {
                        Some(n) if n<=9_007_199_254_740_992=>self.magnitude=n,
                        _=>self.state=4,
                    }
                },
                2 if c.is_whitespace()=>self.state=3,
                3 if c.is_whitespace()=>{},
                _=>self.state=4,
            }
        }
        if self.offset==text.len(){
            self.done=true;
            self.value=Some(if text.is_empty(){NumericLexeme::Empty}
                else if self.digits&&(self.state==2||self.state==3){
                    let n=self.magnitude as f64;
                    NumericLexeme::Number(if self.negative{-n}else{n})
                }else{NumericLexeme::Unsupported});
        }
        Ok(used)
    }
    /// 📍️ Borrows the exact interpretation only after a complete scan.
    pub fn result(&self)->Option<NumericLexeme>{self.value}
}
