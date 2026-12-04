//! 🔤 One-unit numeric token ingress matching the production formula parser.

/// 🔢 Bounded numeric subset; all other token types defer to the general parser.
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum NumericToken { Number(f64), Boolean(bool), Plus, Minus, Multiply, Divide, Power, Percent, Open, Close }

/// 🚦 Invalid numeric syntax is distinct from a token requiring the general parser.
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum LexerStatus { Progress, Token(NumericToken), NeedGeneral, Invalid, Complete }

/// 🧭 Retains only byte positions and lexical phase for one unchanged UTF-8 input.
#[derive(Default)]
pub struct NumericLexer { offset:usize, start:usize, exponent:usize, phase:u8, terminal:u8 }

impl NumericLexer {
    /// 🌱 Reports that no part of the original formula has been visited.
    pub fn is_initial(&self)->bool{self.offset==0&&self.start==0&&self.exponent==0&&self.phase==0&&self.terminal==0}
    /// ⏭ Examines at most one Unicode scalar per active turn; conversion is capped at 64 bytes.
    pub fn advance(&mut self, input:&str, fuel:usize)->Result<(usize,LexerStatus),&'static str> {
        use LexerStatus as S; use NumericToken as T;
        match self.terminal {1=>return Ok((0,S::Complete)),2=>return Ok((0,S::NeedGeneral)),3=>return Ok((0,S::Invalid)),_=>{}}
        if fuel==0 {return Ok((0,S::Progress));}
        let tail=input.get(self.offset..).ok_or("numeric lexer input changed")?;
        let next=tail.chars().next();
        match self.phase {
            0=>{
                let Some(ch)=next else {self.terminal=1;return Ok((1,S::Complete));};
                if ch.is_whitespace(){self.offset+=ch.len_utf8();return Ok((1,S::Progress));}
                if ch.is_ascii_digit()||ch=='.' {self.start=self.offset;self.phase=1;return Ok((1,S::Progress));}
                let token=match ch {'+'=>Some(T::Plus),'-'=>Some(T::Minus),'*'=>Some(T::Multiply),'/'=>Some(T::Divide),'^'=>Some(T::Power),'%'=>Some(T::Percent),'('=>Some(T::Open),')'=>Some(T::Close),_=>None};
                if let Some(token)=token {self.offset+=ch.len_utf8();return Ok((1,S::Token(token)));}
                if ch.is_alphanumeric()||matches!(ch,'_'|'$') {self.start=self.offset;self.phase=5;return Ok((1,S::Progress));}
                self.terminal=2;Ok((1,S::NeedGeneral))
            }
            1=>match next {
                Some(ch) if ch.is_ascii_digit()||ch=='.'=>{self.offset+=1;Ok((1,S::Progress))},
                Some('e'|'E')=>{self.exponent=self.offset;self.offset+=1;self.phase=2;Ok((1,S::Progress))},
                _=>self.number(input),
            },
            2=>match next {
                Some('+'|'-')=>{self.offset+=1;self.phase=3;Ok((1,S::Progress))},
                Some(ch) if ch.is_ascii_digit()=>{self.offset+=1;self.phase=4;Ok((1,S::Progress))},
                _=>{self.offset=self.exponent;self.phase=6;Ok((1,S::Progress))},
            },
            3=>match next {
                Some(ch) if ch.is_ascii_digit()=>{self.offset+=1;self.phase=4;Ok((1,S::Progress))},
                _=>{self.offset=self.exponent;self.phase=6;Ok((1,S::Progress))},
            },
            4=>match next { Some(ch) if ch.is_ascii_digit()=>{self.offset+=1;Ok((1,S::Progress))}, _=>self.number(input) },
            5=>match next {
                Some(ch) if ch.is_alphanumeric()||matches!(ch,'_'|'.'|'$')=>{self.offset+=ch.len_utf8();Ok((1,S::Progress))},
                _=>{
                    let word=input.get(self.start..self.offset).ok_or("numeric word changed")?;
                    if matches!(next,Some('('|'!')) {self.terminal=2;return Ok((1,S::NeedGeneral));}
                    let value=if word.eq_ignore_ascii_case("TRUE") {Some(true)} else if word.eq_ignore_ascii_case("FALSE") {Some(false)} else {None};
                    match value {Some(value)=>{self.phase=0;Ok((1,S::Token(T::Boolean(value))))},None=>{self.terminal=2;Ok((1,S::NeedGeneral))}}
                },
            },
            6=>self.number(input),
            _=>Err("invalid numeric lexer phase"),
        }
    }
    fn number(&mut self,input:&str)->Result<(usize,LexerStatus),&'static str> {
        let text=input.get(self.start..self.offset).ok_or("numeric token changed")?;
        if text.len()>64 {self.terminal=2;return Ok((1,LexerStatus::NeedGeneral));}
        match text.parse::<f64>() {Ok(value)=>{self.phase=0;Ok((1,LexerStatus::Token(NumericToken::Number(value))))},Err(_)=>{self.terminal=3;Ok((1,LexerStatus::Invalid))}}
    }
}
