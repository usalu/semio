"""🧪️ Assemble an isolated Rust probe for the authored borrowed Huffman cursor."""
import json
from pathlib import Path
import sys

module = Path(sys.argv[1])
output = Path(sys.argv[2])
output.mkdir(exist_ok=True)
law = (module / "🧪️tests" / "fixed-deflate.txt").read_text().splitlines()
contract = Path("🧰️framework/🔨️modules/🌱️value/📦️paged/📖️read/🎟️.rs").resolve()
authored = (module / "🦀️.rs").read_text().split("#[cfg(test)]", 1)[0].split("\n", 1)[1]
authored = authored.replace(",semio_framework_value::RetireOwned", "").replace("use semio_framework_value::paged::ByteReadSource;", "use super::octets::ByteReadSource;")
test = r"""
use huffman::{BitCursor,Code,LOOKUP_LENGTH};
use octets::ByteReadSource;

struct Split<'a>(&'a [u8],&'a [u8]);
impl ByteReadSource for Split<'_> {
 fn byte_len(&self)->usize { self.0.len()+self.1.len() }
 fn byte_at(&self,index:usize)->Option<u8> {
  if index<self.0.len(){self.0.byte_at(index)}else{self.1.byte_at(index-self.0.len())}
 }
}

fn main(){
 let encoded=(0..HEX.len()).step_by(2).map(|i|u8::from_str_radix(&HEX[i..i+2],16).unwrap()).collect::<Vec<_>>();
 for boundary in 0..=encoded.len() {
  let input=Split(&encoded[..boundary],&encoded[boundary..]);
  let mut cursor=BitCursor::new(0,encoded.len());
  assert_eq!(cursor.read(&input,1).unwrap(),1);
  assert_eq!(cursor.read(&input,2).unwrap(),1);
  let mut lens=[8;288];
  lens[144..256].fill(9);lens[256..280].fill(7);
  let mut symbols=[0;288];let mut lookup=[0;LOOKUP_LENGTH];
  let code=Code::build(&lens,&mut symbols,0,&mut lookup,0).unwrap();
  for &byte in EXPECTED.as_bytes(){
   assert_eq!(code.decode(&mut cursor,&input,&symbols,&lookup).unwrap(),u16::from(byte));
  }
  assert_eq!(code.decode(&mut cursor,&input,&symbols,&lookup).unwrap(),256);
 }
 let mut limited=BitCursor::new(0,1);
 assert!(limited.read(&encoded,64).is_err());
 assert_eq!(limited.at,0);
 assert_eq!(limited.read(&encoded,8).unwrap(),u32::from(encoded[0]));
 assert!(limited.read(&encoded,1).is_err());
 println!("{} split points and explicit cursor bounds passed",encoded.len()+1);
}
"""
header = f'#![allow(dead_code)]\n#[derive(Debug)] enum DecodeError {{ Invalid(&\'static str) }}\n#[path={json.dumps(str(contract),ensure_ascii=False)}] mod octets;\n'
values = f'const EXPECTED:&str={json.dumps(law[0])};\nconst HEX:&str={json.dumps(law[1])};\n'
(output/"borrowed.rs").write_text(header+"mod huffman {\n"+authored+"\n}\n"+values+test)
