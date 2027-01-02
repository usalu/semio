//! 🧪️ The borrowed prefix cursor decodes the same bytes across a page boundary.
use super::{BitCursor,Code,LOOKUP_LENGTH};
use crate::DecodeError;
use semio_framework_value::paged::{PagedBytes,ByteReadSource};

const LAW:&str=include_str!("fixed-deflate.txt");
fn fixture()->(&'static str,Vec<u8>){
 let(expected,hex)=LAW.trim_end().split_once('\n').unwrap();
 let bytes=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
 (expected,bytes)
}

fn fixed_output(data:&(impl ByteReadSource+?Sized),start:usize,end:usize)->Vec<u8>{
 let mut cursor=BitCursor::new(start,end);
 assert_eq!(cursor.read(data,1).unwrap(),1);
 assert_eq!(cursor.read(data,2).unwrap(),1);
 let mut lens=[8;288];
 lens[144..256].fill(9);lens[256..280].fill(7);
 let mut symbols=[0;288];let mut lookup=[0;LOOKUP_LENGTH];
 let code=Code::build(&lens,&mut symbols,0,&mut lookup,0).unwrap();
 let mut literal=Vec::new();
 for _ in 0..64{
  match code.decode(&mut cursor,data,&symbols,&lookup).unwrap(){
   256=>return literal,
   value=>literal.push(u8::try_from(value).unwrap()),
  }
 }
 panic!("the fixed block did not terminate")
}

#[test]
fn the_fixed_block_decodes_identically_across_an_owned_page_boundary(){
 let(expected,bytes)=fixture();
 assert_eq!(fixed_output(bytes.as_slice(),0,bytes.len()),expected.as_bytes());
 type Pages=PagedBytes<65536>;
 let start=Pages::default().retained_bytes().whole_page_extent(1)-1;
 let mut joined=vec![0;start];
 joined.extend_from_slice(&bytes);
 let paged=Pages::try_from_slice(&joined).unwrap();
 assert_eq!(paged.contiguous_fragment(start).unwrap().len(),1);
 assert_eq!(fixed_output(&paged,start,joined.len()),expected.as_bytes());
}

#[test]
fn the_cursor_preserves_the_explicit_bitstream_end_and_rejects_oversized_reads(){
 let(_,bytes)=fixture();
 let mut cursor=BitCursor::new(0,1);
 assert!(matches!(cursor.read(&bytes,64),Err(DecodeError::Invalid(_))));
 assert_eq!(cursor.at,0);
 assert_eq!(cursor.read(&bytes,8).unwrap(),u32::from(bytes[0]));
 assert!(matches!(cursor.read(&bytes,1),Err(DecodeError::Invalid(_))));
 assert_eq!(cursor.at,1);
}

#[test]
fn large_complete_alphabet_has_bounded_build_quotes(){
 let values:Vec<usize>=include_str!("build-budget.txt").split_whitespace().map(|value|value.parse().unwrap()).collect();
 let mut lengths=vec![values[1] as u8;values[0]+values[2]];lengths[values[0]..].fill(values[3] as u8);
 let mut symbols=vec![u16::MAX;lengths.len()];let mut lookup=[u16::MAX;LOOKUP_LENGTH];
 let _=Code::build(&lengths,&mut symbols,0,&mut lookup,0).unwrap();
 assert!(symbols.iter().all(|symbol|*symbol!=u16::MAX));
 assert!(Code::build_copy_demand(lengths.len())>=lengths.len()*2+LOOKUP_LENGTH*2+size_of::<Code>());
 assert!(Code::build_work_demand(lengths.len())>=lengths.len() as u64*2+LOOKUP_LENGTH as u64);
 assert!(Code::build_work_demand(lengths.len())<values[4] as u64);
}
