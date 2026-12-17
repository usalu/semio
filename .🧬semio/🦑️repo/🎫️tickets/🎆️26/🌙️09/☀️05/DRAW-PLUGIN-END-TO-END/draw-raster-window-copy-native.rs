use reference::*;
use rebuild::RasterRebuild;
use semio_framework_job::OriginalRetirementPump;
use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll, retirement::controlled::ControlledRetirement};

fn grant(items:usize)->RetainedCloneGrant {
    RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:32768,maximum_capacity_bytes:32768,maximum_release_bytes:1<<20,maximum_depth:64}
}
fn bytes(pixel:usize, output:&mut [u8]) {
    for (index,target) in output.iter_mut().enumerate() {
        let p=pixel+index/4;
        let channel=index%4;
        *target=(RGBA[channel]+p*STRIDE[channel]) as u8;
    }
}
fn run(width:u32,height:u32,items:usize) {
    let count=width as usize*height as usize;
    let size=count*4;
    let reference=RasterReference{width,height,blob:BlobReference{version:1,root:[7;32],size:size as u64,pages:(size as u64).div_ceil(BLOB_PAYLOAD_BYTES) as u32}};
    let pump=OriginalRetirementPump::new();
    let mut actor=pump.turn(count as u64*4+65536,u64::MAX,||Some(0),grant(items)).unwrap();
    let mut job=RasterRebuild::new(actor.source_turn(),reference).unwrap();
    let mut other=OriginalRetirementPump::new().turn(4096,u64::MAX,||Some(0),grant(items)).unwrap();
    let foreign=other.source_turn();
    let (result,_)=other.with_effect(|effect|job.step(foreign,effect,|_,_,_|panic!("foreign read"))).unwrap().unwrap();
    assert!(result.result.is_err());
    let owner=actor.source_turn();
    let start=std::time::Instant::now();
    let mut turns=0;
    let mut windows=0;
    let mut largest=0;
    while !job.completed(){
        turns+=1;
        assert!(turns<=count*4+65536);
        let before=job.samples().unwrap().len();
        let (result,work)=actor.with_effect(|effect|job.step(owner,effect,|page,offset,target|{
            assert_eq!(offset%4,0);
            let target=target.as_flattened_mut();
            let start=page as usize*BLOB_PAYLOAD_BYTES as usize+offset;
            assert_eq!(start,before*4);
            assert!(offset+target.len()<=BLOB_PAYLOAD_BYTES as usize);
            assert!(start+target.len()<=size);
            windows+=1;
            largest=largest.max(target.len()/4);
            bytes(start/4,target);
            true
        })).unwrap().unwrap();
        let progress=result.result.unwrap();
        assert_eq!(result.work,work);
        assert!(progress.fits(grant(items)));
        let written=job.samples().unwrap().len()-before;
        if written!=0 { assert_eq!(written,progress.copied_items); }
    }
    let elapsed=start.elapsed().as_micros();
    let mut hash=semio_framework_hash::Hasher::new();
    let samples=job.samples().unwrap();
    let mut at=0;
    while at<samples.len(){
        let page=samples.contiguous_at(at).unwrap();
        hash.update(page.as_flattened());
        at+=page.len();
    }
    let digest=hash.finalize();
    println!("{width} {height} {items} {turns} {windows} {largest} {elapsed} {}",digest.to_hex());
    let mut close=ControlledRetirement::retain(job);
    while !close.terminal_is_empty(){
        let (result,_)=actor.with_effect(|effect|close.step(32768,effect)).unwrap().unwrap();
        if let RetainedWorkPoll::Complete(turn)=result{turn.result.unwrap();}
    }
}
fn refuse_and_cancel() {
    let source=RasterReference{width:3,height:2,blob:BlobReference{version:1,root:[7;32],size:24,pages:1}};
    let pump=OriginalRetirementPump::new();
    let mut actor=pump.turn(65536,u64::MAX,||Some(0),grant(1)).unwrap();
    let owner=actor.source_turn();
    let mut job=RasterRebuild::new(owner,source).unwrap();
    let mut observed=false;
    for _ in 0..10 {
        let (result,_)=actor.with_effect(|effect|job.step(owner,effect,|_,_,_|{
            observed=true;
            false
        })).unwrap().unwrap();
        if observed {
            assert!(result.result.is_err());
            break;
        }
        assert!(result.result.is_ok());
    }
    assert!(observed);
    assert!(job.samples().unwrap().is_empty());
    job.cancel();
    let (result,_)=actor.with_effect(|effect|job.step(owner,effect,|_,_,_|panic!("cancelled read"))).unwrap().unwrap();
    assert!(result.result.is_err());
    let mut close=ControlledRetirement::retain(job);
    while !close.terminal_is_empty(){
        let (result,_)=actor.with_effect(|effect|close.step(32768,effect)).unwrap().unwrap();
        if let RetainedWorkPoll::Complete(turn)=result{turn.result.unwrap();}
    }
}
fn main(){
    refuse_and_cancel();
    for (width,height,items) in CASES {run(width,height,items);}
}
