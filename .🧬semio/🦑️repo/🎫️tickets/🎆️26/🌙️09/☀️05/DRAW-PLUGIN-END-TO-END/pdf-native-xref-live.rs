//! 📖️ Drives the compiled native PDF writer with its existing neutral cross-reference law.
use semio_s_artifact_draw_drawing_write::serializers::artifacts::pdf::v1_4::any::write::{PdfWriteJob,PdfWriteLimits};
use semio_s_artifact_draw_drawing_scene::{preparation::{DocumentScenePlan,DocumentSceneContent,DocumentSceneNode},raster::RasterSceneAsset};
use semio_framework_job::{Generation, OperationId};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_value::{RetainedCloneGrant, retirement::{RetireOwned}};
use serde_json::Value;
use std::sync::Arc;

fn close<T: RetireOwned>(value:T) {
    semio_s_artifact_draw_drawing_io::byte_writer::physical_close(value);
}

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let law: Value = serde_json::from_slice(&std::fs::read(&args[0]).unwrap()).unwrap();
    let count = law["vectorCount"].as_u64().unwrap() as usize;
    let image = Arc::new(semio_framework_pixels::RasterImage{width:1,height:1,pixels:vec![255,0,0,255]});
    let plan = || DocumentScenePlan {
        nodes:(0..count).map(|id| DocumentSceneNode {
            source_path:vec![u16::try_from(id).unwrap()], locked_ancestors:0, id:id.to_string(), groups:Vec::new(),
            transform:[1.,0.,0.,1.,(id % 2) as f64,0.], opacity:1., blend_mode:"normal".into(),
            visible:true, content:DocumentSceneContent::Image{asset:"red".into(),width:1.,height:1.}
        }).collect(),
        assets:vec![RasterSceneAsset{id:"red".into(),image:image.clone()}],
    };
    let limits = PdfWriteLimits{view_box:[0.,0.,2.,1.],max_output_bytes:1<<20,max_work:100_000_000};
    let mut copies = Vec::new();
    for grant in law["grants"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as usize) {
        let mut job = PdfWriteJob::new(plan(), limits);
        let mut work = 0;
        let mut previous = ("", 0);
        loop {
            let after = job.advance(grant).unwrap();
            if previous.0 == "xref" { work += after.work - previous.1; }
            previous = (after.phase, after.work);
            if after.done { break; }
        }
        let bytes = job.result().unwrap().iter().flatten().copied().collect::<Vec<_>>();
        let marker = bytes.windows(b"xref\n0 ".len()).position(|row| row == b"xref\n0 ").unwrap();
        let size = bytes[marker+7..].split(|byte| *byte == b'\n').next().unwrap();
        let records = std::str::from_utf8(size).unwrap().parse::<u64>().unwrap();
        if grant == 1 { assert!(work <= records + law["maximumOverheadSteps"].as_u64().unwrap()); }
        let (retired, pages) = job.into_retirement();
        close(retired); close(pages.unwrap());
        println!("native grant {grant}: {records} records, {work} xref work");
        copies.push(bytes);
    }
    let stock = RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:1<<20,maximum_depth:4096};
    let total = RetainedCloneGrant{maximum_items:1<<17,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:4096};
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(31),Generation(1),total,||Some(0),u64::MAX,1<<24);
    let mut job = PdfWriteJob::new(plan(), limits);
    caller.bare_turn(RetainedCloneGrant{maximum_items:0,..stock}, |cx| {
        let progress = job.advance_original(cx).unwrap();
        assert_eq!((progress.bytes,progress.work),(0,0));
        Ok(())
    }).unwrap();
    let mut done = false;
    for _ in 0..100_000 {
        done = caller.bare_turn(stock,|cx| cx.with_original_work_loan(law["fuel"].as_u64().unwrap(),u64::MAX,|cx| Ok(job.advance_original(cx).unwrap().done))).unwrap();
        if done { break; }
    }
    assert!(done);
    caller.retire_exact();
    let bytes = job.result().unwrap().iter().flatten().copied().collect::<Vec<_>>();
    assert_eq!(copies[0], copies[1]);
    assert_eq!(copies[0],bytes);
    let (retired, pages) = job.into_retirement();
    close(retired); close(pages.unwrap());
    assert_eq!(Arc::strong_count(&image),1);

    let marker = bytes.windows(b"xref\n0 ".len()).position(|row| row == b"xref\n0 ").unwrap();
    let records_at = marker + 8 + bytes[marker+7..].iter().position(|byte| *byte == b'\n').unwrap();
    let page = law["pageCapacity"].as_u64().unwrap() as usize;
    let mut partial = PdfWriteJob::new(plan(), limits);
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(32),Generation(1),total,||Some(0),u64::MAX,1<<24);
    let mut reached = false;
    for _ in 0..100_000 {
        let after = caller.bare_turn(stock,|cx| cx.with_original_work_loan(1,u64::MAX,|cx| Ok(partial.advance_original(cx).unwrap()))).unwrap();
        if after.phase != "xref" || after.bytes <= records_at || after.bytes % page != 0 || (after.bytes - records_at) % 20 == 0 { continue; }
        reached = true;
        caller.bare_turn(RetainedCloneGrant{maximum_copy_bytes:0,..stock}, |cx| {
            let denied = partial.advance_original(cx).unwrap();
            assert_eq!((denied.phase,denied.bytes,denied.work),(after.phase,after.bytes,after.work));
            Ok(())
        }).unwrap();
        break;
    }
    assert!(reached);
    partial.cancel();
    assert!(partial.result().is_err());
    let (retired, denied) = partial.into_retirement();
    assert!(denied.is_none());
    close(retired);
    caller.retire_exact();
    assert_eq!(Arc::strong_count(&image),1);
    println!("native original route denied and retired an interrupted cross-reference record");
    close(semio_framework_pixels::retirement::RasterLease(image));
    std::fs::write(&args[1], &bytes).unwrap();
    println!("native one-work original route matched {} published bytes", bytes.len());
}
