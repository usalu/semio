use std::io::{self,BufRead};
#[path="__CANDIDATE__"] mod candidate;
use candidate::{NumericLexeme,NumericLexemeCursor};
fn main(){
 for line in io::stdin().lock().lines(){
  let line=line.unwrap();let bytes=(0..line.len()).step_by(2).map(|i|u8::from_str_radix(&line[i..i+2],16).unwrap()).collect::<Vec<_>>();let text=String::from_utf8(bytes).unwrap();
  let mut c=NumericLexemeCursor::default();assert_eq!(c.advance(&text,0).unwrap(),0);
  let mut turns=0;
  while c.result().is_none(){turns+=1;assert!(turns<1000);let n=c.advance(&text,1).unwrap();assert!(n<=1);}
  match c.result().unwrap(){
   NumericLexeme::Number(n)=>{let expected=text.trim().parse::<f64>().unwrap();assert!(expected.is_finite());assert_eq!(n.to_bits(),expected.to_bits());println!("N {:016x} {}",n.to_bits(),turns)},
   NumericLexeme::Empty=>{assert!(text.is_empty());println!("E 0 {}",turns)},
   NumericLexeme::Unsupported=>println!("U 0 {}",turns),
  }
 }
}
