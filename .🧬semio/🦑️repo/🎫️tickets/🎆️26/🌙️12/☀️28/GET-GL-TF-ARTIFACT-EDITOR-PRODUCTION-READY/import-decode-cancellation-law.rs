#[path = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🚪️io/🔤️base64/🦀️.rs"]
mod codec;
use codec::{base64_standard_encode,decode_data_url_or_text_controlled,PayloadDecodeError};
fn main(){
 let bytes=vec![b'a';10000];
 for (payload,cuts) in [(String::from_utf8(bytes.clone()).unwrap(),vec![2]),(format!("data:application/octet-stream;base64,{}",base64_standard_encode(&bytes)),vec![4,8])]{
  for cut in cuts{let mut calls=0;let mut alive=||{calls+=1;calls<cut};assert_eq!(decode_data_url_or_text_controlled(&payload,20000,20000,&mut alive),Err(PayloadDecodeError::Cancelled));assert_eq!(calls,cut)}
  assert_eq!(decode_data_url_or_text_controlled(&payload,20000,20000,&mut ||true).unwrap(),bytes);
  assert_eq!(decode_data_url_or_text_controlled(&payload,9999,20000,&mut ||true),Err(PayloadDecodeError::FileLimit));
  assert_eq!(decode_data_url_or_text_controlled(&payload,20000,9999,&mut ||true),Err(PayloadDecodeError::AggregateLimit));
 }
 let header=format!("data:{};base64,YQ==","x".repeat(9000));let mut calls=0;let mut alive=||{calls+=1;calls<2};assert_eq!(decode_data_url_or_text_controlled(&header,20000,20000,&mut alive),Err(PayloadDecodeError::Cancelled));assert_eq!(calls,2);
 for bad in ["data:;base64,AA=A","data:;base64,YR==","data:;base64,YQ="]{assert_eq!(decode_data_url_or_text_controlled(bad,20000,20000,&mut ||true),Err(PayloadDecodeError::Invalid));}
 println!("controlled payload laws passed");
}
