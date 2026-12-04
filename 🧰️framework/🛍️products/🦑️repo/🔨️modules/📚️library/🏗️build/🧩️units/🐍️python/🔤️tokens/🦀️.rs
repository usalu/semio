//! 🔤️ Tokenizes bounded Python logical lines for unit planning and interface extraction.

use super::super::{unavailable,CANCELLED};

const MAXIMUM_LOGICAL_TOKENS:usize=65_536;
const MAXIMUM_FILE_TOKENS:usize=262_144;
const OPERATORS:[&str;24]=["**=","//=",">>=","<<=","...","->",":=","==","!=","<=",">=","+=","-=","*=","/=","%=","&=","|=","^=","@=","**","//","<<",">>"];

#[derive(Clone,Copy,PartialEq,Eq)]
pub enum Kind{ Name,String,Other }

#[derive(Clone,Copy)]
pub struct Token<'a>{pub text:&'a str,pub kind:Kind}

pub struct Line<'a>{pub depth:usize,pub line:usize,pub tokens:Vec<Token<'a>>}

fn newline(bytes:&[u8],at:usize)->usize{
    at+if bytes.get(at..at+2)==Some(b"\r\n"){2}else{1}
}

fn string(bytes:&[u8],opening:usize,line:&mut usize,cancelled:&dyn Fn()->bool)->Result<usize,i32>{
    let quote=bytes[opening];
    let triple=bytes.get(opening+1..opening+3)==Some(&[quote,quote]);
    let mut at=opening+if triple{3}else{1};
    let mut checkpoint=at;
    while let Some(&byte)=bytes.get(at){
        if at>=checkpoint{
            if cancelled(){return Err(CANCELLED);}
            checkpoint=at.saturating_add(16384);
        }
        if byte==b'\\'{
            *line+=usize::from(bytes.get(at+1)==Some(&b'\n'));
            at+=2;
        }else if byte==quote&&(!triple||bytes.get(at..at+3)==Some(&[quote,quote,quote])){
            return Ok(at+if triple{3}else{1});
        }else if !triple&&matches!(byte,b'\r'|b'\n'){
            return Err(unavailable());
        }else{
            *line+=usize::from(byte==b'\n');
            at+=1;
        }
    }
    Err(unavailable())
}

fn digits(bytes:&[u8],at:usize,base:u32)->usize{
    at+bytes[at..].iter().take_while(|&&byte|byte==b'_'||(byte as char).is_digit(base)).count()
}

fn number(bytes:&[u8],start:usize)->usize{
    if bytes[start]==b'0'{
        let base=match bytes.get(start+1){Some(b'x'|b'X')=>16,Some(b'b'|b'B')=>2,Some(b'o'|b'O')=>8,_=>0};
        if base!=0{
            let end=digits(bytes,start+2,base);
            if end>start+2{return end;}
        }
    }
    let mut at=digits(bytes,start,10);
    if bytes.get(at)==Some(&b'.'){at=digits(bytes,at+1,10);}
    if matches!(bytes.get(at),Some(b'e'|b'E')){
        let begin=at+1+usize::from(matches!(bytes.get(at+1),Some(b'+'|b'-')));
        if bytes.get(begin).is_some_and(u8::is_ascii_digit){at=digits(bytes,begin,10);}
    }
    at+usize::from(matches!(bytes.get(at),Some(b'j'|b'J')))
}

pub fn delta(text:&str)->i32{
    match text{"("|"["|"{"=>1,")"|"]"|"}"=>-1,_=>0}
}

/// 🧮️ Supplies logical lines in source order. Ambiguous source is left to the existing owner.
pub fn lines<'a>(text:&'a str,cancelled:&dyn Fn()->bool,mut visit:impl FnMut(Line<'a>)->Result<(),i32>)->Result<(),i32>{
    let bytes=text.as_bytes();
    let(mut at,mut line,mut start_line,mut brackets,mut total)=(0,1,1,0,0);
    let mut indent=vec![0];
    let mut current=Vec::new();
    let mut beginning=true;
    while let Some(&first)=bytes.get(at){
        if cancelled(){return Err(CANCELLED);}
        let mut byte=first;
        if beginning&&brackets==0{
            let mut column=0;
            while let Some(b' '|b'\t'|b'\x0c')=bytes.get(at){
                column=match bytes[at]{b' '=>column+1,b'\t'=>(column/8+1)*8,_=>0};
                at+=1;
            }
            let Some(&next)=bytes.get(at) else{break;};
            byte=next;
            if !matches!(byte,b'#'|b'\n'|b'\r'){
                beginning=false;
                start_line=line;
                if column>*indent.last().unwrap(){indent.push(column);}
                while column<*indent.last().unwrap(){indent.pop();}
                if column!=*indent.last().unwrap(){return Err(unavailable());}
            }
        }
        let start=at;
        let mut kind=Kind::Other;
        at=match byte{
            b' '|b'\t'|b'\x0c'=>{at+=1;continue;}
            b'#'=>{
                at=bytes[at..].iter().position(|byte|matches!(byte,b'\r'|b'\n')).map_or(bytes.len(),|offset|at+offset);
                continue;
            }
            b'\r'|b'\n'=>{
                at=newline(bytes,at);
                line+=1;
                if brackets==0{
                    if !current.is_empty(){visit(Line{depth:indent.len()-1,line:start_line,tokens:std::mem::take(&mut current)})?;}
                    beginning=true;
                }
                continue;
            }
            b'\\' if matches!(bytes.get(at+1),Some(b'\r'|b'\n'))=>{at=newline(bytes,at+1);line+=1;continue;}
            b'\''|b'"'=>{kind=Kind::String;string(bytes,at,&mut line,cancelled)?}
            b'a'..=b'z'|b'A'..=b'Z'|b'_'=>{
                at+=1;
                while bytes.get(at).is_some_and(|byte|byte.is_ascii_alphanumeric()||*byte==b'_'){at+=1;}
                if matches!(bytes.get(at),Some(b'\''|b'"'))&&
                    matches!(text[start..at].to_ascii_lowercase().as_str(),"r"|"b"|"u"|"f"|"rb"|"rf"|"br"|"fr"){
                    kind=Kind::String;
                    string(bytes,at,&mut line,cancelled)?
                }else{kind=Kind::Name;at}
            }
            b'0'..=b'9'=>number(bytes,at),
            b'.' if bytes.get(at+1).is_some_and(u8::is_ascii_digit)=>number(bytes,at),
            _=>{
                let length=OPERATORS.iter().copied().chain(["<>"]).find(|op|text[at..].starts_with(op)).map_or(1,str::len);
                if !b"+-*/%&|^~<>()[]{},:.;@=!".contains(&byte){return Err(unavailable());}
                at+length
            }
        };
        let word=&text[start..at];
        if kind==Kind::Other{brackets+=delta(word);}
        if brackets<0||current.len()==MAXIMUM_LOGICAL_TOKENS||total==MAXIMUM_FILE_TOKENS{return Err(unavailable());}
        total+=1;
        current.push(Token{text:word,kind});
    }
    if brackets!=0{return Err(unavailable());}
    if !current.is_empty(){visit(Line{depth:indent.len()-1,line:start_line,tokens:current})?;}
    Ok(())
}
