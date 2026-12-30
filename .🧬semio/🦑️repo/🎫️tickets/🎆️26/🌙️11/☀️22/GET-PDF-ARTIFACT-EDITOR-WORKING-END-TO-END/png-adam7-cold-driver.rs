use std::sync::atomic::{AtomicUsize,Ordering};
extern crate self as semio_framework_deflate;
extern crate self as semio_framework_value;
#[derive(Clone,Copy,Debug,Default)] pub struct RetirementDemand{pub copy_bytes:usize,pub capacity_bytes:usize,pub release_bytes:usize,pub depth:usize}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ValueRefusalKind{AllocationFailed,InvariantViolated,OwnershipLimit}
#[path="__ERRORS__"] mod errors_and_tables;use errors_and_tables::*;
#[path="__BITS__"] mod bit_io_and_huffman;use bit_io_and_huffman::*;
#[path="__STATE__"] mod inflate_state;use inflate_state::*;
#[path="__INFLATER__"] mod inflater;use inflater::*;
mod deflate{
__DEFLATE__
}
#[derive(Debug)] enum RasterError{Codec(String)}
__IHDR__
__CRC__
__CHUNKS__
__FILTERS__
__BOUND__
static INTERLACED_STARTS:AtomicUsize=AtomicUsize::new(0);
__SCANLINE__
fn main(){
 let args:Vec<_>=std::env::args_os().collect();let bytes=std::fs::read(&args[1]).unwrap();let max_pixels=args[3].to_str().unwrap().parse::<usize>().unwrap();let raw_size=args[4].to_str().unwrap().parse::<usize>().unwrap();
 let ihdr=parse_ihdr(&bytes[16..29]).unwrap();
 #[cfg(bounded)]{
  assert_eq!(png_cold_raw_extent(&ihdr,max_pixels,raw_size),Ok(raw_size));
  assert_eq!(png_cold_raw_extent(&ihdr,max_pixels-1,raw_size),Err(PngColdBoundError::PixelLimit));
  assert_eq!(png_cold_raw_extent(&ihdr,max_pixels,raw_size-1),Err(PngColdBoundError::RawLimit));
  let before=INTERLACED_STARTS.load(Ordering::SeqCst);
  assert!(PngScanlineDecoder::new_with_limits(&bytes,max_pixels-1,raw_size).is_err());
  assert!(PngScanlineDecoder::new_with_limits(&bytes,max_pixels,raw_size-1).is_err());
  assert_eq!(INTERLACED_STARTS.load(Ordering::SeqCst),before);
  let chunks=read_chunks(&bytes).unwrap();let mut idat=Vec::new();
  for(kind,data)in chunks{if kind==*b"IDAT"{idat.extend_from_slice(data)}}
  let raw=deflate::zlib_decompress_bounded(&idat,raw_size).unwrap();
  assert_eq!(raw.len(),raw_size);
  assert!(deflate::zlib_decompress_bounded(&idat,raw_size-1).is_err());
 }
 #[cfg(bounded)]let mut decoder=PngScanlineDecoder::new_with_limits(&bytes,max_pixels,raw_size).unwrap();
 #[cfg(not(bounded))]let mut decoder=PngScanlineDecoder::new(&bytes).unwrap();
 let(width,height)=(decoder.width(),decoder.height());let mut out=Vec::new();
 while let Some(row)=decoder.next_row().unwrap(){out.extend(row)}
 assert_eq!(out.len(),width as usize*height as usize*4);
 std::fs::write(&args[2],out).unwrap();
 println!("width={width} height={height} raw={raw_size} interlace={}",ihdr.interlace);
}
