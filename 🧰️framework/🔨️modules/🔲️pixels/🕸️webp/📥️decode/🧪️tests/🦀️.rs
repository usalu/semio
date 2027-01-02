//! 🧪️ The decode fixtures, whose pixels come from a third-party decoder, driven through bounded turns.
use super::*;
use semio_framework_io_base64::base64_standard_decode;
use semio_framework_value::RetainedCloneGrant;
#[path="../../../../🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod effect;

const FUEL:u64=4096;
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:256,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<26,maximum_release_bytes:1<<26,maximum_depth:64}}
fn law()->serde_json::Value{serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()}
fn input(row:&serde_json::Value)->DecodeInput{DecodeInput{data:base64_standard_decode(row["base64"].as_str().unwrap()).unwrap(),max_pixels:1<<24,max_bytes:1<<26}}
fn drive(job:&mut impl ResumableDecode)->Result<(),DecodeError>{
 for _ in 0..1_000_000{
  let before=job.progress().work;
  let fuel=FUEL.max(job.next_work_unit_demand());
  let(progress,receipt)=effect::with_effect(grant(),fuel,&mut None,|effect|job.advance(effect))?;
  assert!(receipt.fits(grant()));assert!(progress.work-before<=fuel);assert!(progress.done||progress.work>before,"the decode stalled");
  if progress.done{return Ok(())}
 }
 panic!("the decode did not finish")
}

#[test]
fn every_fixture_matches_the_third_party_pixels(){
 for row in law()["cases"].as_array().unwrap(){
  let mut job=WebpDecodeJob::new(input(row)).ok().unwrap();
  drive(&mut job).unwrap_or_else(|error|panic!("{}: {error:?}",row["name"]));
  let(image,receipt)=effect::with_effect(grant(),FUEL,&mut None,|effect|job.take_result(effect)).unwrap().unwrap();
  assert!(receipt.fits(grant()));
  assert_eq!((u64::from(image.width),u64::from(image.height)),(row["width"].as_u64().unwrap(),row["height"].as_u64().unwrap()),"{}",row["name"]);
  assert_eq!(u64::from(job.color_type()),row["colorType"].as_u64().unwrap(),"{}",row["name"]);
  let expected=base64_standard_decode(row["rgba"].as_str().unwrap()).unwrap();
  assert_eq!(image.pixels.iter().zip(&expected).position(|(actual,expected)|actual!=expected),None,"{}",row["name"]);
  assert_eq!(image.pixels.len(),expected.len(),"{}",row["name"]);
 }
 webp_decode_uses_the_same_sharp_pixels_from_original_pages();
 funded_paged_webp_preserves_donor_and_checks_work_before_input();
 owned_paged_webp_job_finishes_or_retires_as_one_owner();
 paged_webp_orientation_matches_sharp();
}

#[test]
fn every_refusal_names_what_is_unsupported_in_both_languages(){
 for row in law()["refused"].as_array().unwrap(){
  let error=match WebpDecodeJob::new(input(row)){Ok(mut job)=>drive(&mut job).unwrap_err(),Err((error,_))=>error};
  let(DecodeError::Invalid(message)|DecodeError::Unsupported(message))=error else{panic!("{}: {error:?}",row["name"])};
  assert_eq!(message,row["message"].as_str().unwrap(),"{}",row["name"]);
 }
}

#[test]
fn cancellation_stops_the_decode_and_keeps_it_stopped(){
 let mut job=WebpDecodeJob::new(input(&law()["cases"][0])).ok().unwrap();
 effect::with_effect(grant(),FUEL,&mut None,|effect|job.advance(effect)).unwrap();
 job.cancel();
 assert_eq!(effect::with_effect(grant(),FUEL,&mut None,|effect|job.advance(effect)).unwrap_err(),DecodeError::Cancelled);
 assert_eq!(job.result().unwrap_err(),DecodeError::Cancelled);
}

#[test]
fn the_riff_boundary_contains_frame_and_metadata_reads(){
 let mut outside=input(&law()["cases"][0]);
 outside.data[4..8].copy_from_slice(&4u32.to_le_bytes());
 let mut job=WebpDecodeJob::new(outside).ok().unwrap();
 assert_eq!(drive(&mut job),Err(TRUNCATED));
 let mut odd=b"RIFF\x0e\0\0\0WEBPEXIF\x01\0\0\0x\0".to_vec();
 assert_eq!(exif_orientation_block(&odd),Some(b"x".as_slice()));
 odd[4..8].copy_from_slice(&13u32.to_le_bytes());
 assert_eq!(exif_orientation_block(&odd),None);
}

#[test]
fn exif_chunk_cursor_is_bounded_and_matches_sharp_inputs(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/exif.json")).unwrap();
 for row in fixture["rows"].as_array().unwrap(){
  let data:Vec<u8>=serde_json::from_value(row["data"].clone()).unwrap();let expected=exif_orientation_block(&data).unwrap();let mut cursor=WebpExifChunks::default();
  for _ in 0..data.len()+64{let(done,read)=cursor.step(&data);assert!(read<=1);if done{break}}
  assert!(cursor.done());let(start,end)=cursor.range().unwrap();assert_eq!(&data[start..end],expected);
  type Pages=semio_framework_value::paged::PagedBytes<65536>;
  use semio_framework_value::paged::ByteReadRange;
  let prefix=Pages::default().retained_bytes().whole_page_extent(1)-1;
  let mut split=vec![0;prefix];split.extend_from_slice(&data);
  let pages=Pages::try_from_slice(&split).unwrap();
  let original=ByteReadRange::new(&pages,prefix,data.len()).unwrap();
  let mut paged=WebpExifChunks::default();
  for _ in 0..data.len()+64{let(done,read)=paged.step(&original);assert!(read<=1);if done{break}}
  assert!(paged.done());assert_eq!(paged.range(),Some((start,end)));

  let mut shortened=data.clone();let last=start-14;shortened[4..8].copy_from_slice(&((last-8) as u32).to_le_bytes());let mut denied=WebpExifChunks::default();for _ in 0..shortened.len()+64{if denied.step(&shortened).0{break}}assert!(denied.done());assert!(denied.range().is_none());
 }
}

#[test]
fn the_still_decoder_checks_the_whole_declared_container() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/still-chunks.json")).unwrap();
    let corpus = law();
    let source = corpus["cases"].as_array().unwrap().iter().find(|row| row["name"] == fixture["base"]).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut original = input(source);
        let suffix = row["hex"].as_str().unwrap();
        let bytes = (0..suffix.len()).step_by(2).map(|i| u8::from_str_radix(&suffix[i..i+2],16).unwrap());
        if row["placement"] == "before" {
            original.data.splice(12..12, bytes);
        } else {
            original.data.extend(bytes);
        }
        if row["placement"] != "outside" {
            let length = u32::try_from(original.data.len() - 8).unwrap();
            original.data[4..8].copy_from_slice(&length.to_le_bytes());
        }
        let mut job = WebpDecodeJob::new(original).ok().unwrap();
        let expected = match row["outcome"].as_str().unwrap() {
            "valid" => Ok(()),
            "invalid" if row["placement"] == "before" => Err(DecodeError::Invalid("WebP pixel limit exceeded")),
            "invalid" => Err(INVALID),
            "animated" => Err(ANIMATED),
            "truncated" => Err(TRUNCATED),
            unexpected => panic!("unexpected case: {unexpected}"),
        };
        assert_eq!(drive(&mut job), expected, "{}", row["name"]);
    }
}

#[derive(semio_framework_value::RetireOwned)]
struct PagedFixture {
    pages: semio_framework_value::paged::PagedBytes<65536>,
    start: usize,
    length: usize,
}

impl PagedFixture {
    fn view(&self) -> semio_framework_value::paged::ByteReadRange<'_, semio_framework_value::paged::PagedBytes<65536>> {
        semio_framework_value::paged::ByteReadRange::new(&self.pages, self.start, self.length).unwrap()
    }
}

impl semio_framework_value::paged::ByteReadSource for PagedFixture {
    fn byte_len(&self) -> usize { self.length }
    fn byte_at(&self, index: usize) -> Option<u8> { self.view().byte_at(index) }
    fn contiguous_fragment(&self, offset: usize) -> Option<&[u8]> {
        self.pages.contiguous_at(self.start.checked_add(offset)?).filter(|_| offset < self.length)
            .map(|bytes| &bytes[..bytes.len().min(self.length-offset)])
    }
    fn read_bytes(&self, offset: usize, output: &mut [u8]) -> usize { self.view().read_bytes(offset, output) }
}

fn webp_decode_uses_the_same_sharp_pixels_from_original_pages() {
    type Pages=semio_framework_value::paged::PagedBytes<65536>;
    for row in law()["cases"].as_array().unwrap() {
        let original=input(row);
        let boundary=Pages::default().retained_bytes().whole_page_extent(1);
        for before in [5,23,41] {
            let start=boundary-before;
            let mut framed=vec![0;start];
            framed.extend_from_slice(&original.data);
            let owner=PagedFixture{pages:Pages::try_from_slice(&framed).unwrap(),start,length:original.data.len()};
            let original_address=owner.pages.contiguous_at(start).unwrap().as_ptr();
            let Err((error,owner))=WebpDecodeJob::from_source(owner,original.max_pixels,original.data.len()-1) else {
                panic!("an over-limit input must be returned to its owner");
            };
            assert_eq!(error,INVALID);
            assert_eq!(owner.pages.contiguous_at(start).unwrap().as_ptr(),original_address);
            let mut job=WebpDecodeJob::from_source(owner,original.max_pixels,original.max_bytes).ok().unwrap();
            assert_eq!(job.source.pages.contiguous_at(start).unwrap().as_ptr(),original_address);
            drive(&mut job).unwrap_or_else(|error| panic!("{} at page split {before}: {error:?}",row["name"]));
            let (image,receipt)=effect::with_effect(grant(),FUEL,&mut None,|effect|job.take_result(effect)).unwrap().unwrap();
            assert!(receipt.fits(grant()));
            let expected=base64_standard_decode(row["rgba"].as_str().unwrap()).unwrap();
            assert_eq!(image.pixels,expected,"{}",row["name"]);
            assert_eq!((u64::from(image.width),u64::from(image.height)),(row["width"].as_u64().unwrap(),row["height"].as_u64().unwrap()));
        }
    }
}

fn funded_paged_webp_preserves_donor_and_checks_work_before_input(){
    type Pages=PagedBytes<65536>;
    let corpus=law();
    for row in corpus["cases"].as_array().unwrap(){
        let input=input(row);
        let pages=Pages::try_from_slice(&input.data).unwrap();
        let pointer=pages.contiguous_at(0).unwrap().as_ptr();
        let mut donor=ControlledRetirement::new(pages).ok().unwrap();
        let shallow=RetainedCloneGrant{maximum_depth:0,..grant()};
        let no_copy=RetainedCloneGrant{maximum_copy_bytes:0,..grant()};
        for (reservation,fuel) in [(shallow,FUEL),(no_copy,FUEL),(grant(),1)]{
            assert!(effect::with_effect(reservation,fuel,&mut None,|effect|WebpDecodeJob::admit_paged(&mut donor,input.max_pixels,input.max_bytes,effect)).unwrap().is_none());
            assert!(donor.original_is_untouched());
            assert_eq!(donor.original().unwrap().contiguous_at(0).unwrap().as_ptr(),pointer);
        }
        let (mut decoder,receipt)=effect::with_effect(grant(),grant().maximum_copy_bytes as u64,&mut None,|effect|WebpDecodeJob::admit_paged(&mut donor,input.max_pixels,input.max_bytes,effect)).unwrap().unwrap();
        assert_eq!(decoder.source.contiguous_at(0).unwrap().as_ptr(),pointer);
        assert!(donor.original().is_none()&&receipt.fits(grant()));
        let initial=decoder.progress();
        let stale=RetainedCloneGrant{maximum_depth:decoder.next_depth_demand()-1,..grant()};
        let required=decoder.next_work_unit_demand();
        assert!(required>decoder.next_copy_byte_demand() as u64);
        for (reservation,fuel) in [(stale,required),(grant(),required-1)]{
            let (now,receipt)=effect::with_effect(reservation,fuel,&mut None,|effect|decoder.advance(effect)).unwrap();
            assert_eq!(initial,now);
            assert_eq!(receipt,RetainedCloneProgress::default());
        }
        drive(&mut decoder).unwrap_or_else(|error| panic!("{}: {error:?}",row["name"]));
        let (image,_)=effect::with_effect(grant(),FUEL,&mut None,|effect|decoder.take_result(effect)).unwrap().unwrap();
        let mut image=Some(image);
        let (pager,_)=effect::with_effect(grant(),FUEL,&mut None,|effect|semio_framework_pixels_raster::RasterPagingJob::admit(&mut image,effect)).unwrap().unwrap();
        assert!(image.is_none());
        let mut pager=ControlledRetirement::new(pager).ok().unwrap();
        let output=pager.original_mut().unwrap();
        while !output.progress().done{
            let receipt=effect::with_effect(grant(),FUEL,&mut None,|effect|output.advance(effect)).unwrap();
            assert!(receipt.fits(grant())&&receipt.copied_items>0);
        }
        let (paged,_)=effect::with_effect(grant(),FUEL,&mut None,|effect|output.take_result(effect)).unwrap().unwrap();
        assert_eq!((u64::from(paged.width),u64::from(paged.height)),(row["width"].as_u64().unwrap(),row["height"].as_u64().unwrap()));
        assert_eq!(paged.samples.iter().flatten().copied().collect::<Vec<_>>(),base64_standard_decode(row["rgba"].as_str().unwrap()).unwrap(),"{}",row["name"]);
        retire_paged_fixture(pager);
        retire_paged_fixture(ControlledRetirement::new(paged).ok().unwrap());
        retire_paged_fixture(ControlledRetirement::new(decoder).ok().unwrap());
    }
}

fn retire_paged_fixture<T:RetireOwned>(mut owner:ControlledRetirement<T>){
    let body=65536;
    for _ in 0..4096 {
        if owner.terminal_is_empty(){return}
        let demand=owner.next_demand(body).unwrap();
        let work=owner.next_computational_work(body).unwrap().max(1);
        let grant=RetainedCloneGrant{maximum_items:128,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
        effect::with_effect(grant,work,&mut None,|turn|effect::settled(owner.step(body,turn)).result.unwrap());
    }
    panic!("WebP paging retirement did not finish");
}

fn owned_paged_webp_job_finishes_or_retires_as_one_owner() {
    type Pages=PagedBytes<65536>;
    let corpus=law();
    for row in corpus["cases"].as_array().unwrap(){
        let input=input(row);
        let pages=Pages::try_from_slice(&input.data).unwrap();
        let pointer=pages.contiguous_at(0).unwrap().as_ptr();
        let mut donor=ControlledRetirement::new(pages).ok().unwrap();
        let (_,birth_work)=PagedWebpDecodeJob::admission_demand(donor.original().unwrap(),input.max_pixels,input.max_bytes).unwrap();
        let denied=effect::with_effect(grant(),birth_work-1,&mut None,|loan|PagedWebpDecodeJob::admit(&mut donor,input.max_pixels,input.max_bytes,loan)).unwrap();
        assert!(denied.is_none()&&donor.original_is_untouched());
        assert_eq!(donor.original().unwrap().contiguous_at(0).unwrap().as_ptr(),pointer);
        let (job,receipt)=effect::with_effect(grant(),birth_work,&mut None,|loan|PagedWebpDecodeJob::admit(&mut donor,input.max_pixels,input.max_bytes,loan)).unwrap().unwrap();
        assert!(receipt.fits(grant())&&donor.original().is_none());
        let mut owner=ControlledRetirement::new(job).ok().unwrap();
        let job=owner.original_mut().unwrap();
        assert!(effect::with_effect(grant(),FUEL,&mut None,|loan|job.take_result(loan)).is_err());
        for _ in 0..1_000_000{
            if job.result_available(){break}
            let (_,work)=job.next_demand().unwrap();
            let progress=job.progress();
            let refused=effect::with_effect(grant(),work-1,&mut None,|loan|job.advance(loan)).unwrap();
            assert_eq!(job.progress(),progress);
            assert_eq!(refused,RetainedCloneProgress::default());
            let receipt=effect::with_effect(grant(),work.max(FUEL),&mut None,|loan|job.advance(loan)).unwrap();
            assert!(receipt.fits(grant())&&receipt.copied_items>0);
        }
        assert!(job.result_available());
        let (_,transfer_work)=PagedWebpDecodeJob::<65536>::result_demand();
        assert!(effect::with_effect(grant(),transfer_work-1,&mut None,|loan|job.take_result(loan)).unwrap().is_none());
        assert!(job.result_available());
        let (image,_)=effect::with_effect(grant(),transfer_work,&mut None,|loan|job.take_result(loan)).unwrap().unwrap();
        assert!(!job.result_available());
        assert_eq!(image.samples.iter().flatten().copied().collect::<Vec<_>>(),base64_standard_decode(row["rgba"].as_str().unwrap()).unwrap());
        retire_paged_fixture(ControlledRetirement::new(image).ok().unwrap());
        retire_paged_fixture(owner);
    }
    let input=input(&corpus["cases"][0]);
    let mut donor=ControlledRetirement::new(Pages::try_from_slice(&input.data).unwrap()).ok().unwrap();
    let (_,birth_work)=PagedWebpDecodeJob::admission_demand(donor.original().unwrap(),input.max_pixels,input.max_bytes).unwrap();
    let (job,_)=effect::with_effect(grant(),birth_work,&mut None,|loan|PagedWebpDecodeJob::admit(&mut donor,input.max_pixels,input.max_bytes,loan)).unwrap().unwrap();
    let mut owner=ControlledRetirement::new(job).ok().unwrap();
    let job=owner.original_mut().unwrap();
    for _ in 0..1_000_000{
        if job.progress().1.is_some_and(|p|p.completed>0){break}
        let (_,work)=job.next_demand().unwrap();
        effect::with_effect(grant(),work,&mut None,|loan|job.advance(loan)).unwrap();
    }
    assert!(job.progress().1.is_some_and(|p|p.completed>0));
    job.cancel();
    assert!(!job.result_available());
    assert!(effect::with_effect(grant(),FUEL,&mut None,|loan|job.take_result(loan)).is_err());
    retire_paged_fixture(owner);
}

fn paged_webp_orientation_matches_sharp(){
    type Pages=PagedBytes<65536>;
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/exif.json")).unwrap();
    for row in fixture["rows"].as_array().unwrap(){
        let bytes:Vec<u8>=serde_json::from_value(row["data"].clone()).unwrap();
        let mut donor=ControlledRetirement::new(Pages::try_from_slice(&bytes).unwrap()).ok().unwrap();
        let (_,birth)=PagedWebpDecodeJob::admission_demand(donor.original().unwrap(),1<<24,65536).unwrap();
        let (job,_)=effect::with_effect(grant(),birth,&mut None,|loan|PagedWebpDecodeJob::admit(&mut donor,1<<24,65536,loan)).unwrap().unwrap();
        let mut controlled=ControlledRetirement::new(job).ok().unwrap();
        let job=controlled.original_mut().unwrap();
        for _ in 0..10000{
            if job.result_available(){break}
            let (_,work)=job.next_demand().unwrap();
            let receipt=effect::with_effect(grant(),work.max(FUEL),&mut None,|loan|job.advance(loan)).unwrap();
            assert!(receipt.fits(grant())&&receipt.copied_items>0);
        }
        let (_,transfer)=PagedWebpDecodeJob::<65536>::result_demand();
        let (image,_)=effect::with_effect(grant(),transfer,&mut None,|loan|job.take_result(loan)).unwrap().unwrap();
        assert_eq!((u64::from(image.width),u64::from(image.height)),(row["width"].as_u64().unwrap(),row["height"].as_u64().unwrap()));
        assert_eq!(image.samples.iter().flatten().copied().collect::<Vec<_>>(),serde_json::from_value::<Vec<u8>>(row["rgba"].clone()).unwrap());
        retire_paged_fixture(ControlledRetirement::new(image).ok().unwrap());
        retire_paged_fixture(controlled);
    }
}

#[test]
fn still_header_matches_the_orientation_fixtures() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/exif.json")).unwrap();
    for row in fixture["rows"].as_array().unwrap() {
        let bytes: Vec<u8> = serde_json::from_value(row["data"].clone()).unwrap();
        let header = probe_still_webp(&bytes).unwrap();
        let orientation = row["orientation"].as_u64().unwrap() as u16;
        assert_eq!(header.orientation, semio_framework_pixels_raster::Orientation::from_exif(orientation).unwrap());
        let (width, height) = if orientation >= 5 { (header.height, header.width) } else { (header.width, header.height) };
        assert_eq!((u64::from(width), u64::from(height)), (row["width"].as_u64().unwrap(), row["height"].as_u64().unwrap()));
        assert!(probe_still_webp(&bytes[..bytes.len() - 1]).is_err());
        let mut wrong_canvas = bytes.clone();
        wrong_canvas[24] += 1;
        assert!(probe_still_webp(&wrong_canvas).is_err());
        let mut animation = bytes;
        animation[20] |= 2;
        assert_eq!(probe_still_webp(&animation), Err(ANIMATED));
    }
}


#[test]
fn returns_the_original_encoding_only_after_full_decode() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/validation.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap(){
  let bytes=base64_standard_decode(row["data"].as_str().unwrap()).unwrap();
  let header=probe_still_webp(&bytes).unwrap();
  assert_eq!((u64::from(header.width),u64::from(header.height)),(row["width"].as_u64().unwrap(),row["height"].as_u64().unwrap()));
  let job=WebpDecodeJob::new(DecodeInput{data:bytes.clone(),max_pixels:1<<24,max_bytes:1<<26}).ok().unwrap();
  let (error,mut job)=job.into_validated_encoding().err().unwrap();
  assert_eq!(error,DecodeError::Incomplete);
  let result=drive(&mut job);
  if row["readable"].as_bool().unwrap(){
   result.unwrap();
   assert_eq!(job.into_validated_encoding().ok().unwrap(),bytes);
  }else{
   assert!(result.is_err());
   assert!(job.into_validated_encoding().is_err());
  }
 }
}


#[test]
fn rejects_an_invalid_alpha_header_before_reserving_the_plane() {
 let law=law();
 let row=law["cases"].as_array().unwrap().iter().find(|row| row["name"]=="lossy-alpha").unwrap();
 let mut input=input(row);
 let alpha=input.data.windows(4).position(|code|code==b"ALPH").unwrap()+8;
 input.data[alpha]=(input.data[alpha]&!3)|3;
 let mut job=WebpDecodeJob::new(input).ok().unwrap();
 let grant=RetainedCloneGrant{maximum_items:1,maximum_capacity_bytes:0,..grant()};
 for _ in 0..128{
  assert_eq!(job.next_capacity_byte_demand(),0);
  let work=FUEL.max(job.next_work_unit_demand());
  if let Err(error)=effect::with_effect(grant,work,&mut None,|effect|job.advance(effect)){
   assert_eq!(error,ALPHA);
   assert_eq!(job.plane.capacity(),0);
   return
  }
 }
 panic!("invalid WebP alpha header stayed pending");
}


#[test]
fn the_contiguous_decoder_funds_the_chunk_reads() {
 let mut job=WebpDecodeJob::new(input(&law()["cases"][0])).ok().unwrap();
 let quote=job.next_work_unit_demand();
 assert!(quote>job.next_copy_byte_demand() as u64);
 let g=RetainedCloneGrant{maximum_items:1,..grant()};
 let (progress,receipt)=effect::with_effect(g,quote-1,&mut None,|effect|job.advance(effect)).unwrap();
 assert_eq!(progress.work,0);
 assert_eq!(receipt,RetainedCloneProgress::default());
 let (progress,receipt)=effect::with_effect(g,quote,&mut None,|effect|job.advance(effect)).unwrap();
 assert_eq!(progress.work,quote);
 assert_eq!(receipt.copied_items,1);
}

#[test]
fn the_verified_encoding_handoff_keeps_decoder_custody() {
 let input=input(&law()["cases"][0]);
 let expected=input.data.clone();
 let mut job=WebpDecodeJob::new(input).ok().unwrap();
 drive(&mut job).unwrap();
 let bytes=size_of::<Vec<u8>>();
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:bytes,maximum_depth:1,..Default::default()};
 let denied=RetainedCloneGrant{maximum_copy_bytes:bytes-1,..grant};
 assert!(effect::with_effect(denied,1,&mut None,|effect|job.take_validated_encoding(effect)).unwrap().is_none());
 assert_eq!(job.source,expected);
 let (data,receipt)=effect::with_effect(grant,1,&mut None,|effect|job.take_validated_encoding(effect)).unwrap().unwrap();
 assert_eq!(data,expected);
 assert!(receipt.fits(grant));
 assert!(job.result().is_ok());
 assert_eq!(effect::with_effect(grant,1,&mut None,|effect|job.take_validated_encoding(effect)),Err(DecodeError::Incomplete));
}

#[test]
fn a_large_alpha_plane_admits_its_first_page_instead_of_one_full_reservation() {
 let mut job=WebpDecodeJob::new(input(&law()["cases"][0])).ok().unwrap();
 job.lossy.width=4096;
 job.lossy.height=5120;
 job.phase="alpha-allocate";
 let grant=RetainedCloneGrant{maximum_items:1,maximum_capacity_bytes:4096,..grant()};
 for _ in 0..8 {
  assert!(job.next_capacity_byte_demand()<=4096);
  let work=FUEL.max(job.next_work_unit_demand());
  let (_,receipt)=effect::with_effect(grant,work,&mut None,|effect|job.advance(effect)).unwrap();
  assert!(receipt.fits(grant));
  if job.plane.capacity()>0 {
   assert_eq!(job.plane.capacity(),4096);
   assert!(job.plane.is_empty());
   return
  }
 }
 panic!("the first alpha page did not admit under its bounded grant");
}

#[test]
fn filtered_alpha_crosses_a_page_without_changing_the_pixels() {
 let row:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/alpha-paging.json")).unwrap();
 let mut job=WebpDecodeJob::new(input(&row)).ok().unwrap();
 drive(&mut job).unwrap();
 let image=job.result().unwrap();
 let expected=base64_standard_decode(row["rgba"].as_str().unwrap()).unwrap();
 let count=image.width as usize*image.height as usize;
 assert!(count>4096);
 assert_eq!(job.plane.len(),count);
 assert_eq!(job.plane.capacity(),count);
 assert_eq!(image.pixels,expected);
}

#[test]
fn raw_alpha_borrows_one_encoded_page_fragment_per_step() {
 let row:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/alpha-paging.json")).unwrap();
 let DecodeInput{mut data,max_pixels,max_bytes}=input(&row);
 let expected=base64_standard_decode(row["rgba"].as_str().unwrap()).unwrap();
 let header=data.windows(4).position(|code|code==b"ALPH").unwrap();
 let previous=u32::from_le_bytes(data[header+4..header+8].try_into().unwrap()) as usize;
 let mut raw=vec![0];
 raw.extend(expected.chunks_exact(4).map(|pixel|pixel[3]));
 data[header+4..header+8].copy_from_slice(&(raw.len() as u32).to_le_bytes());
 if raw.len()%2!=0{raw.push(0)}
 data.splice(header+8..header+8+previous+previous%2,raw);
 let riff_size=(data.len()-8) as u32;
 data[4..8].copy_from_slice(&riff_size.to_le_bytes());
 let mut donor=ControlledRetirement::new(PagedBytes::<65536>::try_from_slice(&data).unwrap()).ok().unwrap();
 let (mut decoder,_)=effect::with_effect(grant(),FUEL,&mut None,|effect|WebpDecodeJob::admit_paged(&mut donor,max_pixels,max_bytes,effect)).unwrap().unwrap();
 let one=RetainedCloneGrant{maximum_items:1,..grant()};
 let mut split=false;
 for _ in 0..100_000{
  let before=decoder.plane.len();
  let raw_copy=decoder.phase=="alpha-plane";
  let fuel=FUEL.max(decoder.next_work_unit_demand());
  if raw_copy{assert_eq!(fuel,FUEL);}
  let (progress,_)=effect::with_effect(one,fuel,&mut None,|effect|decoder.advance(effect)).unwrap();
  if raw_copy&&decoder.phase=="alpha-plane"&&decoder.plane.len()-before<CHUNK{split=true;}
  if progress.done{
   assert!(split);
   assert_eq!(decoder.result().unwrap().pixels,expected);
   return
  }
 }
 panic!("raw WebP alpha decode did not finish")
}

#[test]
fn large_paged_still_inputs_fit_fixed_work_turns() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/still-chunks.json")).unwrap();
 let cases=law();
 let turn_work=fixture["paged"]["turnWork"].as_u64().unwrap();
 assert_eq!(turn_work,WEBP_STEP_WORK_LIMIT);
 let one=RetainedCloneGrant{maximum_items:1,..grant()};
 for reference in fixture["paged"]["references"].as_array().unwrap(){
  let row=cases["cases"].as_array().unwrap().iter().find(|row|&row["name"]==reference).unwrap();
  let DecodeInput{mut data,max_pixels,max_bytes}=input(row);
  data.resize(fixture["paged"]["encodedLength"].as_u64().unwrap() as usize,0);
  let source=PagedBytes::<{2<<20}>::try_from_slice(&data).unwrap();
  let mut donor=ControlledRetirement::new(source).ok().unwrap();
  let (mut decoder,_)=effect::with_effect(grant(),FUEL,&mut None,|effect|WebpDecodeJob::admit_paged(&mut donor,max_pixels,max_bytes,effect)).unwrap().unwrap();
  assert!(decoder.source_work>8);
  for _ in 0..100_000 {
   let quote=decoder.next_work_unit_demand();
   assert!(quote<=turn_work,"{reference}, {} phase requested {quote} units",decoder.phase);
   let before=decoder.progress().work;
   let (progress,_)=effect::with_effect(one,turn_work,&mut None,|effect|decoder.advance(effect)).unwrap();
   assert!(progress.done||progress.work>before,"{reference}, {} phase made no progress",decoder.phase);
   if progress.done{break}
  }
  assert!(decoder.progress().done,"{reference} did not finish");
  assert_eq!(decoder.result().unwrap().pixels,base64_standard_decode(row["rgba"].as_str().unwrap()).unwrap());
 }
}
