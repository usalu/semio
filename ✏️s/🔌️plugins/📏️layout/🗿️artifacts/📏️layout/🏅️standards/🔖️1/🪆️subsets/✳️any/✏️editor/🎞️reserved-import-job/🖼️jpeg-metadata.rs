//! 🖼️ Incremental JPEG dimensions without retaining metadata segments.

#[derive(Clone,Copy)]
enum Phase{Marker,Code,LengthHigh{sof:bool},LengthLow{sof:bool,high:u8},Skip{remaining:u16},Frame{index:u8,height:u16,width:u16}}

#[derive(Debug,PartialEq,Eq)]
pub(super) enum Result{More,Invalid,Image{width:u32,height:u32}}
pub(super) struct JpegMetadata{phase:Phase}
impl JpegMetadata{
 pub fn new()->Self{Self{phase:Phase::Marker}}
 pub fn advance(&mut self,bytes:&[u8])->Result{
  for &byte in bytes{
   self.phase=match self.phase{
    Phase::Marker=>if byte==0xff{Phase::Code}else{return Result::Invalid},
    Phase::Code=>match byte{
     0xff=>Phase::Code,
     0x00|0xd9|0xda|0xd8=>return Result::Invalid,
     0x01|0xd0..=0xd7=>Phase::Marker,
     marker=>Phase::LengthHigh{sof:matches!(marker,0xc0..=0xc3|0xc5..=0xc7|0xc9..=0xcb|0xcd..=0xcf)}
    },
    Phase::LengthHigh{sof}=>Phase::LengthLow{sof,high:byte},
    Phase::LengthLow{sof,high}=>{let length=u16::from_be_bytes([high,byte]);if length<2||(sof&&length<7){return Result::Invalid}if sof{Phase::Frame{index:0,height:0,width:0}}else if length==2{Phase::Marker}else{Phase::Skip{remaining:length-2}}},
    Phase::Skip{remaining}=>if remaining==1{Phase::Marker}else{Phase::Skip{remaining:remaining-1}},
    Phase::Frame{index,height,width}=>match index{
     0=>Phase::Frame{index:1,height,width},
     1=>Phase::Frame{index:2,height:u16::from(byte)<<8,width},
     2=>Phase::Frame{index:3,height:height|u16::from(byte),width},
     3=>Phase::Frame{index:4,height,width:u16::from(byte)<<8},
     _=>{let width=width|u16::from(byte);if width==0||height==0{return Result::Invalid}return Result::Image{width:u32::from(width),height:u32::from(height)}}
    }
   };
  }
  Result::More
 }
}
