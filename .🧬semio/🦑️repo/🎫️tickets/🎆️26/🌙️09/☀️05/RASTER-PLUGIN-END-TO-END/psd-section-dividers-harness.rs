//! 🧪️ Runs the authored raw-PSD law through the real decoder with unsupported compression stubs.
#![allow(dead_code)]
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs"] mod schema;
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/⚠️errors/🦀️.rs"] mod errors;
pub use schema::*;pub use errors::*;
mod compression {
 use crate::PsdError;
 #[derive(Clone,Copy,PartialEq,Eq)] pub enum PsdCompression {Raw,Rle,Zip,ZipPrediction}
 impl PsdCompression { pub fn from_code(code:u16)->Result<Self,PsdError>{match code{0=>Ok(Self::Raw),1=>Ok(Self::Rle),2=>Ok(Self::Zip),3=>Ok(Self::ZipPrediction),v=>Err(PsdError::UnsupportedCompression(v))}} }
 pub struct PackBitsCursor;impl PackBitsCursor{pub fn at_output(_:usize)->Self{Self}}
 pub fn unpack_bits_chunk(_: &[u8],_:usize,_:&mut Vec<u8>,_:&mut PackBitsCursor,_:usize)->Result<(usize,bool),PsdError>{panic!("fixture unexpectedly used PackBits")}
 pub fn unpredict_chunk(_: &mut [u8],_:usize,_:usize,_:&mut usize,_:&mut u8,_:usize)->usize{panic!("fixture unexpectedly used prediction")}
 pub struct ZlibTurns<'a>(std::marker::PhantomData<&'a [u8]>);
 impl<'a>ZlibTurns<'a>{pub fn new(_: &'a [u8])->Result<Self,PsdError>{panic!("fixture unexpectedly used ZIP")}pub fn turn(&mut self,_:&mut Vec<u8>,_:usize,_:usize)->Result<(usize,bool),PsdError>{panic!("fixture unexpectedly used ZIP")}}
}
pub use compression::PsdCompression;
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️decode/🦀️.rs"] mod decode;
pub use decode::*;
fn read(bytes:&[u8])->Result<(PsdDocument,Vec<PsdNotice>),PsdError>{decode_psd(bytes,PsdLimits::default(),&mut |_|true)}
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/section-divider-law.rs"] mod section_divider_law;
