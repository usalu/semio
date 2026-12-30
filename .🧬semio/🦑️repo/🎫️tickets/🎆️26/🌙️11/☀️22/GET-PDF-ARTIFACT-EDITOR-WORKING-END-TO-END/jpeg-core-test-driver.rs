fn input(data: Vec<u8>, limit:usize)->JpegDecodeInput {
    JpegDecodeInput { data, max_pixels:limit,max_bytes:8*1024*1024,max_segments:256,max_working_bytes:64*1024*1024 }
}
fn turn(job:&mut JpegDecodeJob, allowance:u64, capacity:usize)->Result<(JpegDecodeProgress, usize, usize),JpegDecodeError> {
    let mut remaining=allowance;
    let grant=semio_framework_value::Grant{maximum_items:32,maximum_depth:1,maximum_copy_bytes:8192,maximum_capacity_bytes:capacity};
    let mut effect=RetainedAllocationEffect{allowance:&mut remaining,grant,actual:None};
    let (progress, receipt)=job.advance(&mut effect)?;
    assert!(receipt.copied_items<=grant.maximum_items&&receipt.copied_bytes<=grant.maximum_copy_bytes);
    assert!(receipt.retained_capacity_bytes<=capacity);
    assert_eq!(effect.actual.unwrap_or(0), receipt.retained_capacity_bytes);
    Ok((progress,receipt.copied_items,receipt.retained_capacity_bytes))
}
fn main() {
    let args:Vec<_>=std::env::args_os().collect();
    let data=std::fs::read(&args[1]).unwrap();
    let mut truncated = JpegDecodeJob::new(input(vec![255, 216, 255, 254, 0, 4, 42], 4_194_304)).unwrap();
    let before = truncated.progress();
    assert_eq!(truncated.next_work_unit_demand(),4);
    assert_eq!(turn(&mut truncated,3,0).unwrap(),(before,0,0));
    let invalid = JpegDecodeError::Invalid("Invalid JPEG segment extent");
    assert!(matches!(turn(&mut truncated,4,0),Err(error) if error==invalid));
    assert_eq!(truncated.progress().work,4);
    assert!(matches!(turn(&mut truncated,4096,0),Err(error) if error==invalid));
    assert!(truncated.result().is_err());
    let mut with_metadata = Vec::new();
    with_metadata.extend_from_slice(&data[..2]);
    for marker in [254, 225] {
        with_metadata.extend_from_slice(&[255, marker]);
        with_metadata.extend_from_slice(&60_002u16.to_be_bytes());
        with_metadata.resize(with_metadata.len()+60_000,42);
    }
    with_metadata.extend_from_slice(&data[2..]);
    let mut tagged=JpegDecodeJob::new(input(with_metadata,4_194_304)).unwrap();
    let mut observed_skip=false;
    for _ in 0..1_000_000 {
        let start=tagged.progress();
        if start.done {break;}
        let work=tagged.next_work_unit_demand();
        assert!(work<=4096,"JPEG metadata must not require more work than a native export turn: {work}");
        let capacity=tagged.next_capacity_byte_demand();
        let (checkpoint,items,_)=turn(&mut tagged,4096,capacity).unwrap();
        assert!(items>0,"a 4,096-unit turn must make progress");
        assert!(checkpoint.bytes.saturating_sub(start.bytes)<=4096);
        observed_skip|=start.phase=="metadata";
    }
    assert!(observed_skip && tagged.progress().done);
    std::fs::write(&args[3],&tagged.result().unwrap().pixels).unwrap();
    drop(tagged);
    let mut restricted=JpegDecodeJob::new(input(data.clone(),2_097_152)).unwrap();
    let failure=loop {
        match turn(&mut restricted,65_539,0) {
            Err(error)=>break error,
            Ok((progress,items,_))=>{assert!(!progress.done);assert!(items>0);}
        }
    };
    assert_eq!(failure,JpegDecodeError::Invalid("JPEG pixel limit exceeded"));
    let mut job=JpegDecodeJob::new(input(data,4_194_304)).unwrap();
    let before=job.progress();
    let (idle,items,bytes)=turn(&mut job,0,0).unwrap();
    assert_eq!(idle,before);
    assert_eq!((items,bytes),(0,0));
    let mut turns=0;
    let mut committed=0usize;
    let mut largest_allocation=0usize;
    let mut cap_refusals=0;
    loop {
        let work=job.next_work_unit_demand().max(4096);
        let capacity=job.next_capacity_byte_demand();
        if capacity>0 {
            let before=job.progress();
            let denied=turn(&mut job,work,capacity-1).unwrap();
            assert_eq!(denied,(before,0,0));
            cap_refusals+=1;
        }
        let (progress,items,bytes)=turn(&mut job,work,capacity).unwrap();
        assert!(items>0,"a correctly funded action must advance");
        turns+=1;committed+=bytes;largest_allocation=largest_allocation.max(bytes);
        assert!(turns<1_000_000);
        if progress.done { break; }
        assert!(matches!(job.result(),Err(JpegDecodeError::Incomplete)));
    }
    let final_image=job.result().unwrap();
    assert_eq!((final_image.width,final_image.height),(1450,1450));
    std::fs::write(&args[2],&final_image.pixels).unwrap();
    let mut room=1;
    let grant=semio_framework_value::Grant{maximum_items:1,maximum_depth:1,maximum_copy_bytes:size_of::<RasterImage>(),maximum_capacity_bytes:0};
    let mut short=RetainedAllocationEffect{allowance:&mut room,grant:semio_framework_value::Grant{maximum_copy_bytes:size_of::<RasterImage>()-1,..grant},actual:None};
    assert!(job.take_result(&mut short).unwrap().is_none());
    assert_eq!(room,1);
    let mut effect=RetainedAllocationEffect{allowance:&mut room,grant,actual:None};
    let (moved,_)=job.take_result(&mut effect).unwrap().unwrap();
    assert_eq!(moved.pixels.len(),2_102_500*4);
    assert!(matches!(job.take_result(&mut effect),Err(JpegDecodeError::Incomplete)));
    assert_eq!(cap_refusals,7);
    println!("1450x1450 output; {turns} advances, {committed} allocated bytes quoted, largest advance {largest_allocation}, {cap_refusals} short-capacity refusals, work {}",job.progress().work);
    let source=job.source().to_vec();
    drop(moved);
    drop(job);
    let mut stopped=JpegDecodeJob::new(input(source,4_194_304)).unwrap();
    for _ in 0..1_000_000 {
        let capacity=stopped.next_capacity_byte_demand();
        let quota=stopped.next_work_unit_demand().max(4096);
        let (progress,items,_)=turn(&mut stopped,quota,capacity).unwrap();
        assert!(items>0);
        if progress.phase=="entropy" {break;}
    }
    assert_eq!(stopped.progress().phase,"entropy");
    let (progress,_,_)=turn(&mut stopped,8192,0).unwrap();
    assert!(progress.bytes>2);
    stopped.cancel();
    assert!(matches!(turn(&mut stopped,8192,0),Err(JpegDecodeError::Cancelled)));
    assert!(matches!(stopped.result(),Err(JpegDecodeError::Cancelled)));
}
