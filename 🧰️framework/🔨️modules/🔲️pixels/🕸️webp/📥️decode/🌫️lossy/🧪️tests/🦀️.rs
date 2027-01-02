//! 🧪️ VP8 header parsing remains private and advances under paged-source work limits.
use super::*;
use semio_framework_io_base64::base64_standard_decode;
use semio_framework_value::paged::PagedBytes;

#[test]
fn paged_header_progresses_without_publishing_a_partial_extent() {
 let law:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 let row=law["cases"].as_array().unwrap().iter().find(|row|row["name"]=="lossy-alpha").unwrap();
 let bytes=base64_standard_decode(row["base64"].as_str().unwrap()).unwrap();
 let mut at=12usize;let(start,end)=loop{let len=u32::from_le_bytes(bytes[at+4..at+8].try_into().unwrap())as usize;let start=at+8;let end=start+len;if &bytes[at..at+4]==b"VP8 "{break(start,end)}at=end+(len&1);};
 let source=PagedBytes::<65536>::try_from_slice(&bytes).unwrap();
 let source_work=source.retained_bytes().get_source_work_demand(bytes.len()-1).unwrap();
 let mut job=Lossy::new();let mut flat=Lossy::new();let mut image=RasterImage::default();let mut flat_image=RasterImage::default();let mut turns=0;
 while !job.measured(){
  assert!(job.copy_demand() as u64+job.source_reads()*source_work<=16_384);
  assert!(job.copy_demand() as u64+job.source_reads()*12<=16_384);
  job.step(&source,start,end,&mut image,1<<24).unwrap();flat.step(bytes.as_slice(),start,end,&mut flat_image,1<<24).unwrap();turns+=1;assert!(turns<100);
  assert_eq!(job.phase,flat.phase);assert_eq!(job.position,flat.position);assert_eq!(job.probabilities,flat.probabilities);
  assert_eq!((job.first.at,job.first.value,job.first.range,job.first.shifted,job.first.over),(flat.first.at,flat.first.value,flat.first.range,flat.first.shifted,flat.first.over));
  if !job.measured(){assert_ne!(job.phase,ALLOCATE);}
 }
 assert!(turns>2);assert_eq!((job.width as u64,job.height as u64),(row["width"].as_u64().unwrap(),row["height"].as_u64().unwrap()));
 assert_eq!(job.phase,ALLOCATE);
}

#[test]
fn paged_vp8_macroblocks_resume_under_fixed_work_and_match_sharp() {
 let law:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 for row in law["cases"].as_array().unwrap().iter().filter(|row|matches!(row["name"].as_str().unwrap(),"lossy-q80"|"lossy-q5-filtered"|"lossy-q100"|"lossy-one-pixel-wide"|"lossy-noise")){
 let bytes=base64_standard_decode(row["base64"].as_str().unwrap()).unwrap();
 let mut at=12usize;let(start,end)=loop{let len=u32::from_le_bytes(bytes[at+4..at+8].try_into().unwrap())as usize;let start=at+8;let end=start+len;if &bytes[at..at+4]==b"VP8 "{break(start,end)}at=end+(len&1);};
 let source=PagedBytes::<65536>::try_from_slice(&bytes).unwrap();
 let mut job=Lossy::new();let mut image=RasterImage::default();let mut turns=0;
 while !job.finished(){
  assert!(job.copy_demand() as u64+job.source_reads()*12<=16_384,"phase {}",job.phase);
  job.step(&source,start,end,&mut image,1<<24).unwrap();turns+=1;assert!(turns<10_000);
 }
 assert_eq!(image.pixels,base64_standard_decode(row["rgba"].as_str().unwrap()).unwrap(),"{}",row["name"]);
 }
}
