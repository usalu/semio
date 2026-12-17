#[test] fn png_real_source_wallet(){
 use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
 use semio_framework_job_context::{OperationId,Generation,OriginalTurnFailure};
 let stock=RetainedCloneGrant{maximum_items:1<<30,maximum_copy_bytes:1<<36,maximum_capacity_bytes:1<<32,maximum_release_bytes:1<<32,maximum_depth:4096};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(904),Generation(1),stock,||Some(0),u64::MAX,1<<36);caller.retain_dispatch().unwrap();caller.renew_each_turn(4096,1<<36);
 let dir=std::env::var_os("SEMIO_PNG_PROOF_DIR").unwrap();let bytes=std::fs::read(std::path::Path::new(&dir).join("paged-png-proof.png")).unwrap();
 let mut source=ControlledRetirement::new(PagedBytes::<8_388_608>::try_from_slice(&bytes).unwrap()).ok().unwrap();
 let limits=PngDecodeLimits{max_pixels:16_777_216,max_bytes:8_388_608,max_chunks:65_536};
 let mut decoder=caller.turn(grant(),|cx|{let (result,work)=cx.with_original_source_effect(grant(),|_,effect|PngDecodeJob::admit_paged_raster(&mut source,limits,effect))?.unwrap();cx.consume_fuel(work as u64);let (decoder,receipt)=result.unwrap().unwrap();cx.consume_retained(receipt)?;Ok::<_,OriginalTurnFailure>(decoder)}).unwrap();drop(source);
 let mut turns=0usize;while !decoder.progress().done && turns<1_000_000{turns+=1;caller.turn(grant(),|cx|{let (result,work)=cx.with_original_source_effect(grant(),|cx,effect|decoder.advance_while(effect,&mut ||!cx.should_yield()&&!cx.is_cancelled()))?.unwrap();cx.consume_fuel(work as u64);let (_,receipt)=result.unwrap();cx.consume_retained(receipt)?;Ok::<_,OriginalTurnFailure>(())}).unwrap();}
 assert!(decoder.progress().done);eprintln!("real source wallet: {turns} turns, {} transitions",decoder.progress().work);let (image,_)=decoder.take_paged_result(grant()).unwrap().unwrap();close(decoder);close(image);caller.retire_exact();
}
