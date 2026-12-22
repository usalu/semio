//! 📨️ Strict decoding of the broker-authored owned compiler capability frame.
use super::Capability;
use std::io::{self, ErrorKind, IsTerminal, Read};

const MAX_FRAME_BYTES: usize = 192;

/// 🚪 Requests the one-shot frame from the owner's anonymous child stdin pipe.
pub(crate) const ARGUMENT: &str = "--semio-owned-compiler-v1";

/// 📨 Reads an EOF-terminated broker frame for this wrapper process.
pub(crate) fn read_child_input() -> Option<Capability> {
    let input = io::stdin();
    if input.is_terminal() { return None; }
    read_frame(&mut input.lock(), std::process::id())
}

fn read_frame(reader: &mut impl Read, wrapper_pid: u32) -> Option<Capability> {
    let mut buffer = [0; MAX_FRAME_BYTES + 1];
    let mut length = 0;
    while length < buffer.len() {
        match reader.read(&mut buffer[length..]) {
            Ok(0) => break,
            Ok(count) => length += count,
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(_) => return None,
        }
    }
    decode(&buffer[..length], wrapper_pid)
}

/// 🔍️ Accepts only one bounded canonical frame for the actual wrapper process.
pub(super) fn decode(bytes:&[u8],wrapper_pid:u32)->Option<Capability>{
 if wrapper_pid==0||bytes.len()>MAX_FRAME_BYTES{return None}
 let frame=std::str::from_utf8(bytes).ok()?.strip_suffix('\n')?;
 let mut fields=frame.split('\t');
 if fields.next()?!="semio-owned-compiler-v1"{return None}
 let pid=fields.next()?;let attempt=fields.next()?;let source=fields.next()?;let input=fields.next()?;
 if fields.next().is_some(){return None}
 let parsed_pid=pid.parse::<u32>().ok()?;let parsed_attempt=attempt.parse::<u64>().ok()?;
 if parsed_pid!=wrapper_pid||pid.len()>1&&pid.starts_with('0')||attempt.len()>1&&attempt.starts_with('0')||!pid.bytes().all(|b|b.is_ascii_digit())||!attempt.bytes().all(|b|b.is_ascii_digit()){return None}
 Capability::verified(parsed_attempt,source.to_owned(),input.to_owned())
}

#[cfg(test)]
#[test]
fn broker_frame_fixture_rejects_noncanonical_capabilities(){
 let source="a".repeat(64);let input="b".repeat(64);let frame=format!("semio-owned-compiler-v1\t42\t2\t{source}\t{input}\n");
 for row in include_str!("🧪️tests/🔣️.tsv").lines().skip(1){let (name,expected)=row.split_once('\t').unwrap();let value=match name{"exact"=>frame.clone(),"wrong-pid"=>frame.replace("\t42\t","\t43\t"),"zero-pid"=>frame.replace("\t42\t","\t0\t"),"leading-pid"=>frame.replace("\t42\t","\t042\t"),"leading-attempt"=>frame.replace("\t2\t","\t02\t"),"zero-attempt"=>frame.replace("\t2\t","\t0\t"),"large-attempt"=>frame.replace("\t2\t","\t9007199254740992\t"),"uppercase-digest"=>frame.replace(&source,&source.to_uppercase()),"short-digest"=>frame.replace(&source,&source[..63]),"extra-field"=>frame.replace('\n',"\textra\n"),"extra-line"=>format!("{frame}extra"),"no-newline"=>frame.trim_end().to_owned(),"crlf"=>frame.replace('\n',"\r\n"),"oversized"=>"x".repeat(193),_=>panic!("unknown fixture")};assert_eq!(decode(value.as_bytes(),42).is_some(),expected=="true","{name}");assert_eq!(read_frame(&mut value.as_bytes(),42).is_some(),expected=="true","{name} through reader");}
}
