//! 🧪️ Original PNG ownership matches independent decoding and actual allocator receipts.
use super::*;
use crate::retirement::tests::{drain,observed};
use semio_framework_value::{
    ByteReadSource, RetireOwned,
    paged::PagedBytes,
    retirement::controlled::ControlledRetirement,
};
#[path="../../../../🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod effect;
type Turn=(PngDecodeProgress,semio_framework_value::retained_clone::RetainedCloneProgress);
/// 🪢️ One decoder turn inside one actual original effect.
fn advance_with(job:&mut PngDecodeJob,grant:RetainedCloneGrant)->Result<Turn,PngDecodeError>{effect::with_effect(grant,1<<40,&mut None,|effect|job.advance(effect))}
fn advance_observed<S: ByteReadSource + RetireOwned>(job:&mut PngDecodeJob<S>,grant:RetainedCloneGrant)->(Turn,(usize,usize)){effect::with_effect(grant,1<<40,&mut None,|effect|{let(result,physical)=observed(||job.advance(effect));(result.unwrap(),physical)})}
fn rows()->serde_json::Value{serde_json::from_str(crate::text("📷️png/📥️decode/🧪️tests/🧫️fixtures/🔣️.json")).unwrap()}
fn input(row:&serde_json::Value)->PngDecodeInput{PngDecodeInput{data:serde_json::from_value(row["data"].clone()).unwrap(),max_pixels:row["maxPixels"].as_u64().unwrap()as usize,max_bytes:row["maxBytes"].as_u64().unwrap()as usize,max_chunks:row["maxChunks"].as_u64().unwrap()as usize}}
fn job(input:PngDecodeInput)->PngDecodeJob{PngDecodeJob::new(input).unwrap()}
fn grant<S: ByteReadSource + RetireOwned>(job:&PngDecodeJob<S>)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:job.next_copy_byte_demand().unwrap(),maximum_capacity_bytes:job.next_capacity_byte_demand().unwrap(),maximum_release_bytes:0,maximum_depth:job.next_depth_demand().unwrap()}}
fn finish(job:&mut PngDecodeJob,items:usize)->Result<(),PngDecodeError>{let initial=job.progress();let(mut work,mut bytes,mut pixels)=(initial.work,initial.bytes,initial.pixels);for _ in 0..2000000{let grant=RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:items*131072,maximum_capacity_bytes:67108864,maximum_release_bytes:0,maximum_depth:job.next_depth_demand()?};let(turn,performed)=effect::with_effect(grant,1<<40,&mut None,|effect|{let turn=job.advance(effect);(turn,effect.performed_work())});let(progress,receipt)=turn?;assert!(receipt.fits(grant));assert!(receipt.copied_items<=items);assert_eq!(u128::from(progress.work-work),performed);assert!(progress.bytes>=bytes);assert!(progress.pixels>=pixels);work=progress.work;bytes=progress.bytes;pixels=progress.pixels;if progress.done{return Ok(());}}panic!("PNG job did not finish")}
fn output<S: ByteReadSource + RetireOwned>(job:&mut PngDecodeJob<S>)->RasterImage{job.take_result(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:size_of::<RasterImage>(),maximum_depth:1,..Default::default()}).unwrap().unwrap().0}
fn oracle(data:&[u8])->RasterImage{let mut decoder=png::Decoder::new(std::io::Cursor::new(data));decoder.set_transformations(png::Transformations::EXPAND);let mut reader=decoder.read_info().unwrap();let mut bytes=vec![0;reader.output_buffer_size()];let info=reader.next_frame(&mut bytes).unwrap();if info.bit_depth==png::BitDepth::Sixteen{let reduced:Vec<u8>=bytes[..info.buffer_size()].chunks_exact(2).map(|pair|((u32::from(u16::from_be_bytes([pair[0],pair[1]]))+128)/257) as u8).collect();bytes=reduced;}let mut out=Vec::new();for pixel in bytes[..info.width as usize*info.height as usize*info.color_type.samples()].chunks(info.color_type.samples()){match info.color_type{png::ColorType::Grayscale=>out.extend_from_slice(&[pixel[0],pixel[0],pixel[0],255]),png::ColorType::Rgb=>out.extend_from_slice(&[pixel[0],pixel[1],pixel[2],255]),png::ColorType::GrayscaleAlpha=>out.extend_from_slice(&[pixel[0],pixel[0],pixel[0],pixel[1]]),png::ColorType::Rgba=>out.extend_from_slice(pixel),_=>panic!("oracle did not expand palette")}}RasterImage{width:info.width,height:info.height,pixels:out}}
#[test]
fn png_reservation_refusal_retains_actual_capacity(){
 let mut bytes=Vec::new();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32,maximum_capacity_bytes:1,maximum_depth:1,..Default::default()};
 let(result,actual)=effect::with_effect(grant,1<<20,&mut None,|effect|{assert!(effect.performed(1).unwrap());let result=reserve_png_vec(&mut bytes,1,effect,|bytes,count|bytes.try_reserve_exact(count*2));(result,*effect.actual())});
 let(error,retained)=result.err().expect("over-allocation must be refused");assert_eq!(error,PngDecodeError::AllocationFailed);assert!(retained>grant.maximum_capacity_bytes);assert_eq!(retained,bytes.capacity());assert_eq!(actual,Some(retained));drain(bytes);
}
#[test]
fn png_decode_shared_all_depths_filters_interlace_and_huffman_under_grants(){
 let rows=rows();for row in rows.as_array().unwrap(){let expected:Vec<u8>=serde_json::from_value(row["expected"]["pixels"].clone()).unwrap();let reference=oracle(&input(&row["input"]).data);assert_eq!(reference.pixels,expected,"{} independent PNG oracle",row["name"]);for items in [1,7,4096]{let mut job=job(input(&row["input"]));finish(&mut job,items).unwrap();assert_eq!(job.result().unwrap().pixels,expected);let image=output(&mut job);assert_eq!((image.width,image.height),(reference.width,reference.height));drain(job);drain(image);}}
}

#[test]
fn png_decode_batches_funded_transitions_and_resumes_after_yield() {
    let rows = rows();
    let row = rows.as_array().unwrap().iter()
        .find(|row| row["name"] == "RGBA filter 4").unwrap();
    let input = input(&row["input"]);
    let reference = oracle(&input.data);
    let expected: Vec<u8> = serde_json::from_value(row["expected"]["pixels"].clone()).unwrap();
    assert_eq!(reference.pixels, expected);
    let mut decoder = job(input);
    while decoder.progress().phase == "birth" { let quote = grant(&decoder); advance_with(&mut decoder, quote).unwrap(); }
    let before = decoder.progress();
    assert_eq!(before.phase, "chunks");
    let quote = RetainedCloneGrant {
        maximum_items: 8,
        maximum_copy_bytes: 8 * decoder.next_copy_byte_demand().unwrap(),
        maximum_depth: decoder.next_depth_demand().unwrap(),
        ..Default::default()
    };
    let mut remaining = 3usize;
    let ((progress, receipt), performed) = effect::with_effect(quote, 64, &mut None, |effect| {
        let result = decoder.advance_while(effect, &mut || {
            let permitted = remaining != 0;
            remaining = remaining.saturating_sub(1);
            permitted
        });
        (result.unwrap(), effect.performed_work())
    });
    assert_eq!(progress.work - before.work, 6);
    assert_eq!(performed, 6);
    assert_eq!(receipt.copied_items, 3);
    assert!(receipt.fits(quote));
    let resumed = grant(&decoder);
    let resumed = RetainedCloneGrant {
        maximum_items: 8,
        maximum_copy_bytes: 8 * resumed.maximum_copy_bytes,
        ..resumed
    };
    let ((progress, receipt), performed) = effect::with_effect(resumed, 4, &mut None, |effect| {
        let result = decoder.advance_while(effect, &mut || true);
        (result.unwrap(), effect.performed_work())
    });
    assert_eq!(progress.work - before.work, 10);
    assert_eq!(performed, 4);
    assert_eq!(receipt.copied_items, 2);
    assert!(receipt.fits(resumed));
    finish(&mut decoder, 7).unwrap();
    let image = output(&mut decoder);
    assert_eq!(image.pixels, reference.pixels);
    drain(decoder);
    drain(image);
}

#[test]
fn png_decode_moves_paged_original_across_chunk_seams_under_exact_grants() {
    type Source = PagedBytes<65536>;
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("🧫️fixtures/📦️paged.json")).unwrap();
    let rows = rows();
    let row = rows.as_array().unwrap().iter().find(|row| row["name"] == fixture["source"]).unwrap();
    let mut input = input(&row["input"]);
    let expected: Vec<u8> = serde_json::from_value(row["expected"]["pixels"].clone()).unwrap();
    let page_bytes = fixture["pageBytes"].as_u64().unwrap() as usize;
    let padding_chunk = fixture["paddingChunk"].as_str().unwrap().as_bytes();
    let mut inserted = 0;
    let mut fields = Vec::new();
    for (index, seam) in fixture["seams"].as_array().unwrap().iter().enumerate() {
        let n = |key| seam[key].as_u64().unwrap() as usize;
        let offset = n("offset") + inserted;
        assert_eq!(&input.data[offset + 4..offset + 8], seam["chunk"].as_str().unwrap().as_bytes());
        let split = n("splitAfter");
        let field = (index + 1) * page_bytes - split;
        let padding = field - n("fieldOffset") - offset - 12;
        let mut chunk = (padding as u32).to_be_bytes().to_vec();
        chunk.extend_from_slice(padding_chunk);
        chunk.resize(8 + padding, 0);
        chunk.extend_from_slice(&(n("paddingCrc") as u32).to_be_bytes());
        inserted += chunk.len();
        input.data.splice(offset..offset, chunk);
        fields.push((field, split, n("fieldBytes")));
    }
    let reference = oracle(&input.data);
    assert_eq!(reference.pixels, expected);
    let limits = PngDecodeLimits {
        max_pixels: input.max_pixels,
        max_bytes: input.max_bytes,
        max_chunks: input.max_chunks,
    };
    let (source, (source_allocated, source_released)) =
        observed(|| Source::try_from_slice(&input.data).unwrap());
    for (offset, split, count) in fields {
        let left = source.retained_bytes().contiguous_at(offset).unwrap();
        assert_eq!(left.len(), split);
        let mut bytes = [0; 32];
        assert_eq!(source.read_bytes(offset, &mut bytes[..count]), count);
        assert_eq!(&bytes[..count], &input.data[offset..offset + count]);
    }
    let pages = |source: &Source| {
        (0..source.len()).step_by(page_bytes)
            .map(|at| source.retained_bytes().contiguous_at(at).unwrap().as_ptr())
            .collect::<Vec<_>>()
    };
    let original_pages = pages(&source);
    let mut owner = ControlledRetirement::retain(source);
    let birth = PngDecodeJob::<Source>::paged_birth_demand();
    let funded = RetainedCloneGrant {
        maximum_items: 1,
        maximum_copy_bytes: birth.copy_bytes,
        maximum_capacity_bytes: birth.capacity_bytes,
        maximum_release_bytes: birth.release_bytes,
        maximum_depth: birth.depth.max(owner.original().unwrap().byte_read_depth(0).unwrap()),
    };
    let short = RetainedCloneGrant { maximum_copy_bytes: funded.maximum_copy_bytes - 1, ..funded };
    for (grant, work) in [(short, 1 << 40), (funded, 1)] {
        let (denied, heap) = effect::with_effect(grant, work, &mut None, |effect| {
            observed(|| PngDecodeJob::admit_paged(&mut owner, limits, effect))
        });
        assert!(denied.unwrap().is_none());
        assert_eq!(heap, (0, 0));
        assert!(owner.original_is_untouched());
        assert_eq!(pages(owner.original().unwrap()), original_pages);
    }
    let short_limit = PngDecodeLimits { max_bytes: input.data.len() - 1, ..limits };
    let (invalid, heap) = effect::with_effect(funded, 1 << 40, &mut None, |effect| {
        observed(|| PngDecodeJob::admit_paged(&mut owner, short_limit, effect))
    });
    assert!(matches!(invalid, Err(PngDecodeError::Invalid(_))));
    assert_eq!(heap, (0, 0));
    assert!(owner.original_is_untouched());
    assert_eq!(pages(owner.original().unwrap()), original_pages);

    let (admitted, heap) = effect::with_effect(funded, 1 << 40, &mut None, |effect| {
        observed(|| PngDecodeJob::admit_paged(&mut owner, limits, effect))
    });
    let (mut decoder, receipt) = admitted.unwrap().unwrap();
    assert_eq!(heap, (0, 0));
    assert_eq!(receipt, semio_framework_value::RetainedCloneProgress {
        copied_items: 1,
        copied_bytes: birth.copy_bytes,
        ..Default::default()
    });
    assert!(owner.terminal_is_empty());
    assert_eq!(pages(decoder.paged_source()), original_pages);
    assert!(decoder.paged_source().iter().eq(input.data.iter().copied()));
    assert!(matches!(decoder.result(), Err(PngDecodeError::Incomplete)));

    let mut vector = job(input);
    let mut allocated = 0;
    let mut released = 0;
    let mut denials = 0;
    for _ in 0..200_000 {
        let before = decoder.progress();
        let quote = grant(&decoder);
        let offset = before.bytes % page_bytes;
        if offset.min(page_bytes - offset) < 8 || quote.maximum_capacity_bytes != 0 {
            let short = if quote.maximum_capacity_bytes != 0 {
                RetainedCloneGrant { maximum_capacity_bytes: quote.maximum_capacity_bytes - 1, ..quote }
            } else {
                RetainedCloneGrant { maximum_copy_bytes: quote.maximum_copy_bytes - 1, ..quote }
            };
            assert_eq!(advance_observed(&mut decoder, short), ((before, Default::default()), (0, 0)));
            assert_eq!(decoder.last_turn_work(), 0);
            denials += 1;
        }
        let turn = advance_observed(&mut decoder, quote);
        let ((progress, receipt), physical) = turn;
        assert!(receipt.fits(quote));
        assert_eq!(physical, (receipt.retained_capacity_bytes, receipt.released_bytes));
        assert!(progress.work > before.work);
        allocated += physical.0;
        released += physical.1;
        if progress.done { break; }
    }
    assert!(denials >= original_pages.len());
    assert_eq!(pages(decoder.paged_source()), original_pages);
    finish(&mut vector,1).unwrap();
    assert_eq!(decoder.decoded_properties().unwrap(), vector.decoded_properties().unwrap());
    let image = output(&mut decoder);
    let vector_image = output(&mut vector);
    assert_eq!((image.width, image.height), (reference.width, reference.height));
    assert_eq!(image.pixels, reference.pixels);
    assert_eq!(image.pixels, vector_image.pixels);
    let (decoder_allocated, decoder_released) = drain(decoder);
    let (image_allocated, image_released) = drain(image);
    assert_eq!(
        source_allocated + allocated + decoder_allocated + image_allocated,
        source_released + released + decoder_released + image_released,
    );
    drain(vector);
    drain(vector_image);
}
#[test]
fn png_decode_malformed_originals_refuse_private_output(){
 let rows:serde_json::Value=serde_json::from_str(crate::text("📷️png/📥️decode/🧪️tests/🧫️fixtures/⚠️invalid/🔣️.json")).unwrap();for row in rows.as_array().unwrap(){match PngDecodeJob::new(input(&row["input"])){Ok(mut job)=>{assert!(finish(&mut job,7).is_err(),"{}",row["name"]);assert!(job.result().is_err());drain(job);},Err((_,original))=>{drain(original);}}}
}
#[test]
fn png_decode_original_funding_and_cancellation_match_actual_allocator(){
 let fixture:serde_json::Value=serde_json::from_str(crate::text("📷️png/📥️decode/🧪️tests/🧫️fixtures/🎟️funding.json")).unwrap();let rows=rows();let row=&rows[fixture["fixtureCase"].as_u64().unwrap()as usize];let original=input(&row["input"]);let reference=oracle(&original.data);let original_capacity=original.data.capacity();let mut decoder=job(original);let pointer=decoder.source().as_ptr();let mut born=0;let mut turns=0;
 while !decoder.progress().done{let funded=grant(&decoder);let before=decoder.progress();for row in fixture["cases"].as_array().unwrap(){let mut denied=funded;let demand=match row["axis"].as_str().unwrap(){"maximumItems"=>{denied.maximum_items=0;1},"maximumCopyBytes"=>{denied.maximum_copy_bytes=funded.maximum_copy_bytes.saturating_sub(1);funded.maximum_copy_bytes},"maximumCapacityBytes"=>{denied.maximum_capacity_bytes=funded.maximum_capacity_bytes.saturating_sub(1);funded.maximum_capacity_bytes},"releaseForCapacity"=>{denied.maximum_capacity_bytes=0;denied.maximum_release_bytes=4096;funded.maximum_capacity_bytes},"maximumDepth"=>{denied.maximum_depth=funded.maximum_depth-1;funded.maximum_depth},"exact"=>continue,_=>unreachable!()};if demand==0{continue;}let(result,physical)=advance_observed(&mut decoder,denied);assert_eq!(physical,(0,0));assert_eq!(result,(before,Default::default()));assert_eq!(decoder.source().as_ptr(),pointer);}
  let((_,receipt),physical)=advance_observed(&mut decoder,funded);assert!(receipt.fits(funded));assert_eq!(physical,(receipt.retained_capacity_bytes,0));born+=physical.0;turns+=1;assert!(turns<2000000);
 }
 assert_eq!(decoder.result().unwrap().pixels,reference.pixels);let funded=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:size_of::<RasterImage>(),maximum_depth:1,..Default::default()};assert!(observed(||decoder.take_result(RetainedCloneGrant{maximum_copy_bytes:funded.maximum_copy_bytes-1,..funded}).unwrap()).0.is_none());let image=decoder.take_result(funded).unwrap().unwrap().0;let(a,r)=drain(decoder);let(a2,r2)=drain(image);assert_eq!(original_capacity+born+a+a2,r+r2);
 for stop in fixture["interruptions"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()as usize){let source=input(&row["input"]);let original=source.data.capacity();let mut decoder=job(source);let pointer=decoder.source().as_ptr();let mut born=0;for _ in 0..stop{if decoder.progress().done{break;}let funded=grant(&decoder);let(_,physical)=advance_observed(&mut decoder,funded);born+=physical.0;}assert_eq!(observed(||decoder.cancel()).1,(0,0));assert_eq!(decoder.source().as_ptr(),pointer);assert_eq!(decoder.result().unwrap_err(),PngDecodeError::Cancelled);let(a,r)=drain(decoder);assert_eq!(original+born+a,r);}
 let mut source=input(&row["input"]);source.max_pixels=0;let pointer=source.data.as_ptr();let original=source.data.capacity();let(result,physical)=observed(||PngDecodeJob::new(source));assert_eq!(physical,(0,0));let(_,source)=match result{Err(value)=>value,Ok(_)=>panic!("invalid PNG admitted")};assert_eq!(source.data.as_ptr(),pointer);let(a,r)=drain(source);assert_eq!(original+a,r);
}
#[test]
fn png_decode_truncated_fixture_prefixes_never_publish(){
 let rows=rows();let mut prefixes=0;for row in rows.as_array().unwrap(){let source=input(&row["input"]);for length in 0..source.data.len(){let mut truncated=source.clone();truncated.data=source.data[..length].to_vec();match PngDecodeJob::new(truncated){Ok(mut job)=>{assert!(finish(&mut job,4096).is_err(),"{} prefix{length}",row["name"]);drain(job);},Err((_,original))=>{drain(original);}}prefixes+=1;}}
}

#[test]
fn png_text_allocator_witness_positive_control(){let(value,birth)=observed(||std::hint::black_box(vec![1_u8;17]));assert_eq!(birth,(17,0));let(_,release)=observed(||drop(std::hint::black_box(value)));assert_eq!(release,(0,17));}

#[test]
fn png_text_corpus_retains_validated_source_and_physical_receipts(){
 fn crc(bytes:&[u8])->u32{let mut value=0xffff_ffffu32;for b in bytes{value^=*b as u32;for _ in 0..8{value=if value&1!=0{value>>1^0xedb8_8320}else{value>>1}}}value^0xffff_ffff}
 fn hex(text:&str)->Vec<u8>{text.as_bytes().chunks_exact(2).map(|pair|u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()).collect()}
 let cases:serde_json::Value=serde_json::from_str(crate::text("📷️png/📥️decode/🧪️tests/🧫️fixtures/📝️text/🔣️.json")).unwrap();
 for case in cases.as_array().unwrap(){
  let mut input=input(&rows()[0]["input"]);let end=input.data.len()-12;let mut chunks=Vec::new();for row in case["chunks"].as_array().unwrap(){let data=hex(row["hex"].as_str().unwrap());let kind=row["kind"].as_str().unwrap().as_bytes();chunks.extend_from_slice(&(data.len()as u32).to_be_bytes());chunks.extend_from_slice(kind);chunks.extend_from_slice(&data);let mut contents=kind.to_vec();contents.extend_from_slice(&data);chunks.extend_from_slice(&crc(&contents).to_be_bytes());}input.data.splice(end..end,chunks);input.max_bytes=67108864;input.max_chunks=65536;
  let mut decoder=job(input);let birth=PngDecodeJob::text_metadata_birth_demands();let full=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:birth.copy_bytes,maximum_capacity_bytes:birth.capacity_bytes,maximum_release_bytes:birth.release_bytes,maximum_depth:birth.depth};assert!(decoder.begin_text_metadata(67108864,full).is_err());finish(&mut decoder,4096).unwrap();let pointer=decoder.source().as_ptr();let (admitted,heap)=observed(||decoder.begin_text_metadata(67108864,full).unwrap());assert_eq!(heap,(0,0));assert!(admitted.is_some());let image_grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:size_of::<RasterImage>(),maximum_depth:1,..Default::default()};assert!(decoder.take_result(image_grant).unwrap().is_none());
  let mut failed=false;let mut done=false;for _ in 0..2_000_000{let d=match decoder.text_metadata_demands(){Ok(d)=>d,Err(_)=>{failed=true;break}};let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let denied=RetainedCloneGrant{maximum_items:0,..grant};let(before,physical)=observed(||decoder.advance_text_metadata(denied));assert!(before.is_ok());assert_eq!(physical,(0,0));assert_eq!(decoder.text_metadata_last_work(),0);let(result,physical)=observed(||decoder.advance_text_metadata(grant));let receipt=decoder.text_metadata_last_progress();assert_eq!((receipt.retained_capacity_bytes,receipt.released_bytes),physical);assert!(receipt.fits(grant));assert!(decoder.text_metadata_last_work()<=1);assert_eq!(decoder.source().as_ptr(),pointer);match result{Ok((true,_))=>{done=true;break},Ok(_)=>{},Err(_)=>{failed=true;break}}}
  if case["expected"].is_null(){assert!(failed,"{}",case["name"])}else{assert!(done,"{}",case["name"]);let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:size_of::<Vec<(String,String)>>(),maximum_depth:1,..Default::default()};let(metadata,_)=decoder.take_text_metadata(grant).unwrap().unwrap();assert_eq!(serde_json::to_value(&metadata).unwrap(),case["expected"]);drain(metadata);}
  drain(decoder);
 }
}

#[test]
fn png_text_cancellation_clears_the_previous_turn_receipt(){
 let mut source=input(&rows()[0]["input"]);source.max_bytes=67108864;let mut decoder=job(source);finish(&mut decoder,4096).unwrap();let d=PngDecodeJob::text_metadata_birth_demands();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_depth:d.depth,..Default::default()};decoder.begin_text_metadata(67108864,grant).unwrap().unwrap();let d=decoder.text_metadata_demands().unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};decoder.advance_text_metadata(grant).unwrap();assert_eq!(decoder.text_metadata_last_work(),1);decoder.cancel();assert_eq!(decoder.advance_text_metadata(grant).unwrap_err(),PngDecodeError::Cancelled);assert_eq!(decoder.text_metadata_last_progress(),Default::default());assert_eq!(decoder.text_metadata_last_work(),0);drain(decoder);
}

#[test]
fn png_text_compressed_extent_is_refused_during_measurement(){
 fn crc(bytes:&[u8])->u32{let mut v=0xffff_ffffu32;for b in bytes{v^=*b as u32;for _ in 0..8{v=if v&1!=0{v>>1^0xedb8_8320}else{v>>1}}}v^0xffff_ffff}
 let hex="789cedc13101000000c2a0aceb5fc21a1e40010000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000009d1a79660b4d";
 let compressed:Vec<u8>=hex.as_bytes().chunks_exact(2).map(|p|u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect();let mut data=vec![75,0,0];data.extend_from_slice(&compressed);let mut chunk=(data.len()as u32).to_be_bytes().to_vec();chunk.extend_from_slice(b"zTXt");chunk.extend_from_slice(&data);let checksum=crc(&chunk[4..]);chunk.extend_from_slice(&checksum.to_be_bytes());let mut input=input(&rows()[0]["input"]);let end=input.data.len()-12;input.data.splice(end..end,chunk);input.max_bytes=67108864;input.max_chunks=65536;let mut decoder=job(input);finish(&mut decoder,4096).unwrap();let d=PngDecodeJob::text_metadata_birth_demands();decoder.begin_text_metadata(33000,RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_depth:d.depth,..Default::default()}).unwrap().unwrap();let mut failed=false;let mut turns=0;for _ in 0..80000{let d=decoder.text_metadata_demands().unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};turns+=1;if decoder.advance_text_metadata(grant).is_err(){assert_eq!(decoder.text_metadata_last_work(),1);failed=true;break}}assert!(failed);assert!(turns<80000);drain(decoder);
}

#[test]
fn png_steady_inflate_receipts_fit_finite_copy_stock() {
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/steady-copy.json")).unwrap();let width=law["width"].as_u64().unwrap() as u32;let height=law["height"].as_u64().unwrap() as u32;let pixels=vec![law["channel"].as_u64().unwrap() as u8;width as usize*height as usize*4];let mut bytes=Vec::new();{let mut encoder=png::Encoder::new(&mut bytes,width,height);encoder.set_color(png::ColorType::Rgba);encoder.set_depth(png::BitDepth::Eight);let mut writer=encoder.write_header().unwrap();writer.write_image_data(&pixels).unwrap();}
 let reference=oracle(&bytes);assert_eq!(reference.pixels,pixels);let mut decoder=job(PngDecodeInput{data:bytes,max_pixels:width as usize*height as usize,max_bytes:67108864,max_chunks:65536});let mut copied=0usize;let mut denied=false;
 for _ in 0..200000{let quote=grant(&decoder);if !denied&&decoder.progress().phase=="inflating"&&decoder.progress().pixels>0&&quote.maximum_capacity_bytes==0&&quote.maximum_copy_bytes<=law["maximumSteadyCopyBytes"].as_u64().unwrap() as usize{let before=decoder.progress();let refusal=RetainedCloneGrant{maximum_copy_bytes:quote.maximum_copy_bytes-1,..quote};let(progress,receipt)=advance_with(&mut decoder,refusal).unwrap();assert_eq!(progress,before);assert_eq!(receipt,Default::default());denied=true;}let(progress,receipt)=advance_with(&mut decoder,quote).unwrap();assert!(receipt.fits(quote));copied+=receipt.copied_bytes;assert!(copied<=law["maximumCopyBytes"].as_u64().unwrap() as usize);if progress.done{break;}}
 assert!(denied&&decoder.progress().done);let image=output(&mut decoder);assert_eq!(image.pixels,reference.pixels);drain(decoder);drain(image);
}

/// ⚖️ A photo-sized PNG takes a handful of turns under the grant a browser turn lends (4,096 actions,
/// 256 KiB of copy): one action moves a run, not a byte or a pixel. The third-party encoder writes
/// the input and the output equals its pixels. A turn that allocates ends at the next
/// allocation and is not counted.
#[test] fn png_turns_stay_few_under_the_browser_turn_grant(){
    for(width,height,most)in [(500u32,500u32,32u32),(1000,1000,64),(4000,3000,512)]{
        let pixels:Vec<u8>=(0..width*height).flat_map(|at|[at as u8,(at/width)as u8,(at%251)as u8,255]).collect();
        let mut data=Vec::new();{let mut encoder=png::Encoder::new(&mut data,width,height);encoder.set_color(png::ColorType::Rgba);encoder.set_depth(png::BitDepth::Eight);encoder.write_header().unwrap().write_image_data(&pixels).unwrap();}
        let mut decoder=job(PngDecodeInput{data,max_pixels:1<<26,max_bytes:1<<27,max_chunks:1<<20});
        let mut turns=0;
        for _ in 0..10000{
            let funded=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<18,maximum_capacity_bytes:1<<29,maximum_release_bytes:0,maximum_depth:64};
            let(progress,receipt)=effect::with_effect(funded,1<<30,&mut None,|effect|decoder.advance(effect)).unwrap();
            if receipt.retained_capacity_bytes==0{turns+=1;assert!(turns<=most,"{width}x{height} takes more than {most} turns");}
            if progress.done{break}
        }
        assert!(decoder.progress().done);
        assert_eq!(output(&mut decoder).pixels,pixels,"{width}x{height}");
        drain(decoder);
    }
}

#[test]
fn filters_resume_with_exact_small_work_grants(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🏃️batch/🧪️tests/png-filters.json")).unwrap();
 for row in fixture["rows"].as_array().unwrap(){
  let data:Vec<u8>=serde_json::from_value(row["data"].clone()).unwrap();let expected:Vec<u8>=serde_json::from_value(row["rgba"].clone()).unwrap();assert_eq!(oracle(&data).pixels,expected);
  let mut decoder=job(PngDecodeInput{data,max_pixels:8,max_bytes:67108864,max_chunks:65536});
  for _ in 0..100000{if decoder.progress().phase=="filtering"{break}let grant=grant(&decoder);advance_with(&mut decoder,grant).unwrap();}
  assert_eq!(decoder.progress().phase,"filtering");let before=decoder.column;let g=grant(&decoder);let(turn,performed)=effect::with_effect(g,0,&mut None,|effect|{let turn=decoder.advance(effect);(turn,effect.performed_work())});let(progress,receipt)=turn.unwrap();assert_eq!(progress.phase,"filtering");assert_eq!(decoder.column,before);assert_eq!(performed,0);assert_eq!(receipt.copied_items,0);
  while decoder.progress().phase=="filtering"{let grant=grant(&decoder);let prior=decoder.progress().work;let(turn,performed)=effect::with_effect(grant,3,&mut None,|effect|{let turn=decoder.advance(effect);(turn,effect.performed_work())});let(progress,receipt)=turn.unwrap();assert!(performed>0&&performed<=3);assert_eq!(u128::from(progress.work-prior),performed);assert!(receipt.fits(grant));}
  finish(&mut decoder,1).unwrap();let image=output(&mut decoder);assert_eq!(image.pixels,expected);drain(decoder);drain(image);
 }
}

#[test]
fn filtering_cancellation_stops_before_more_row_work(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🏃️batch/🧪️tests/png-filters.json")).unwrap();let data:Vec<u8>=serde_json::from_value(fixture["rows"][9]["data"].clone()).unwrap();let mut decoder=job(PngDecodeInput{data,max_pixels:8,max_bytes:67108864,max_chunks:65536});
 for _ in 0..100000{if decoder.progress().phase=="filtering"{break}let grant=grant(&decoder);advance_with(&mut decoder,grant).unwrap();}assert_eq!(decoder.progress().phase,"filtering");let before=decoder.current.clone();decoder.cancel();let grant=grant(&decoder);assert!(matches!(advance_with(&mut decoder,grant),Err(PngDecodeError::Cancelled)));assert_eq!(decoder.current,before);drain(decoder);
}
