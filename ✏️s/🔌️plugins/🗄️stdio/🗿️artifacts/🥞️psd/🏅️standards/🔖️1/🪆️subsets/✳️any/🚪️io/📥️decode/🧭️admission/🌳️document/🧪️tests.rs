//! 🧪️ Source-order document planning laws.
use super::*;
use semio_s_artifact_stdio_psd::PsdLimits;
use semio_framework_value::retained_clone::RetainedCloneGrant;
#[path = "../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod original_effect;

#[test]
fn neutral_document_plan_retains_one_source() {
    for (bytes, expected_text) in [(include_bytes!("../../../🧪️tests/🧫️fixtures/rgb8-raw-layers.psd").as_slice(), include_str!("../../../🧪️tests/🧫️fixtures/editable-document-plan.txt")), (include_bytes!("../../../🧪️tests/🧫️fixtures/rgb8-raw-layers-synthetic.psb").as_slice(), include_str!("../../../🧪️tests/🧫️fixtures/editable-document-plan-psb.txt"))] {
    let source_bytes = bytes.to_vec();
    let pointer = source_bytes.as_ptr();
    let mut source = PsdOwnedAdmission::new(source_bytes, PsdLimits::default()).unwrap();
    for _ in 0..4 { source.advance(1).unwrap(); }
    while !source.advance_resource(1).unwrap().done {}
    source.begin_layer_records(1).unwrap();
    let mut job = PsdDocumentPlanJob::new(source, 1 << 20).unwrap_or_else(|_| panic!("source refused"));
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_depth: 2, ..Default::default() };
    let mut denied = grant; denied.maximum_items = 0;
    let before = job.progress();
    original_effect::with_effect(denied, 4096, &mut None, |effect| job.advance(effect)).unwrap();
    assert_eq!(job.progress(), before);
    original_effect::with_effect(grant,4096,&mut None,|effect|job.advance_while(effect,&mut || false)).unwrap();
    assert_eq!(job.progress(), before);
    assert_eq!(job.source_bytes().as_ptr(), pointer);
    for _ in 0..100 { if job.progress().done { break } let mut actual=None; let (_,receipt)=original_effect::with_effect(grant, 4096, &mut actual, |effect| job.advance(effect)).unwrap(); if let Some(capacity)=actual { assert_eq!(capacity,receipt.retained_capacity_bytes); assert!(capacity<=grant.maximum_capacity_bytes); } }
    assert!(job.progress().done);
    let mut lines = expected_text.lines();
    let header: Vec<_> = lines.next().unwrap().split('|').collect();
    assert_eq!(job.layers().count(), header[1].parse::<usize>().unwrap());
    assert_eq!(job.channel_extent(), (header[2].parse().unwrap(), header[3].parse().unwrap()));
    for line in lines {
        let fields: Vec<_> = line.split('|').collect();
        let layer = job.layers().nth(fields[0].parse::<usize>().unwrap()).unwrap();
        let rect: Vec<i32> = fields[1].split(',').map(|x| x.parse().unwrap()).collect();
        assert_eq!([layer.record.rect.top, layer.record.rect.left, layer.record.rect.bottom, layer.record.rect.right].as_slice(), rect);
        let extra: Vec<usize> = fields[2].split(',').map(|x| x.parse().unwrap()).collect();
        assert_eq!([layer.record.extra.start, layer.record.extra.end].as_slice(), extra);
        let expected: Vec<_> = fields[3].split(',').map(|x| { let mut p=x.split(':'); (p.next().unwrap().parse::<i16>().unwrap(),p.next().unwrap().parse::<usize>().unwrap(),p.next().unwrap().parse::<usize>().unwrap()) }).collect();
        let actual: Vec<_> = job.channels().skip(layer.channels_start).take(layer.channels_end-layer.channels_start).map(|x| (x.id,x.span.start,x.span.end)).collect();
        assert_eq!(actual, expected);
    }
    assert_eq!(job.source_bytes().as_ptr(), pointer);
    let (plan,_) = original_effect::with_effect(grant,1,&mut None,|effect|job.take_result(effect)).unwrap().unwrap();
    assert_eq!(plan.source_bytes().as_ptr(),pointer); assert_eq!(job.progress().layers,0); assert_eq!(job.progress().channels,0); assert_eq!(plan.layers().count(),3); assert_eq!(plan.layer_count(),3); assert_eq!(plan.channel_count(),13); assert_eq!(plan.layer(1).unwrap().record.rect.left,-2); assert_eq!(plan.channel(0).unwrap().id,-1); assert!(plan.layer(3).is_none()); retire(job); retire(plan);
    }
}

fn retire<T: semio_framework_value::RetireOwned>(value: T) {
    use semio_framework_value::{retained_clone::RetainedCloneClose, RetainedWorkPoll};
    let mut owner=Some(value); let mut close=RetainedCloneClose::default();
    let grant=RetainedCloneGrant { maximum_items:usize::MAX,maximum_copy_bytes:usize::MAX,maximum_capacity_bytes:usize::MAX,maximum_release_bytes:usize::MAX,maximum_depth:usize::MAX };
    for _ in 0..10000 { if owner.is_none() && close.is_empty() { break } original_effect::with_effect(grant,1<<40,&mut None,|effect| { if close.is_empty() { close.begin_granted(&mut owner,effect).result.unwrap(); } else { match close.step_granted(4096,effect) { RetainedWorkPoll::Complete(turn)=>{turn.result.unwrap();},RetainedWorkPoll::Pending { .. }=>{} } } }); }
    assert!(owner.is_none() && close.is_empty());
}

#[test]
fn denial_and_cancellation_keep_the_original_source() {
    let bytes=include_bytes!("../../../🧪️tests/🧫️fixtures/rgb8-raw-layers.psd").to_vec(); let pointer=bytes.as_ptr();
    let mut source=PsdOwnedAdmission::new(bytes,PsdLimits::default()).unwrap(); for _ in 0..4 { source.advance(1).unwrap(); } while !source.advance_resource(1).unwrap().done {} source.begin_layer_records(1).unwrap();
    let mut job=PsdDocumentPlanJob::new(source,1<<20).unwrap_or_else(|_|panic!("source refused"));
    let grant=RetainedCloneGrant { maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_depth:2,..Default::default() };
    for _ in 0..100 {
        if job.progress().done { break } let demand=job.next_demand(); let before=job.progress();
        for axis in 0..6 { let mut denied=grant; let mut work=4096; match axis { 0=>denied.maximum_items=0, 1 if demand.copy_bytes>0=>denied.maximum_copy_bytes=demand.copy_bytes-1, 2 if demand.capacity_bytes>0=>denied.maximum_capacity_bytes=demand.capacity_bytes-1, 3=>denied.maximum_depth=1, 4=>work=0, 5 if job.next_work_units()>1=>work=job.next_work_units()-1, _=>continue } let mut actual=None; original_effect::with_effect(denied,work,&mut actual,|effect|job.advance(effect)).unwrap(); assert_eq!(job.progress(),before);assert_eq!(actual,None);assert_eq!(job.source_bytes().as_ptr(),pointer); }
        original_effect::with_effect(grant,4096,&mut None,|effect|job.advance(effect)).unwrap();
        if job.progress().channels==1 { break }
    }
    assert_eq!(job.progress().channels,1); job.cancel(); assert!(!job.progress().done); assert_eq!(job.source_bytes().as_ptr(),pointer); assert!(matches!(original_effect::with_effect(grant,4096,&mut None,|effect|job.advance(effect)),Err(PsdError::Cancelled))); retire(job);
}

#[test]
fn malformed_channel_extent_retains_source() {
    let mut bytes=include_bytes!("../../../🧪️tests/🧫️fixtures/rgb8-raw-layers.psd").to_vec(); bytes[64..68].copy_from_slice(&u32::MAX.to_be_bytes()); let pointer=bytes.as_ptr();
    let mut source=PsdOwnedAdmission::new(bytes,PsdLimits::default()).unwrap(); for _ in 0..4 { source.advance(1).unwrap(); } while !source.advance_resource(1).unwrap().done {} source.begin_layer_records(1).unwrap();
    let mut job=PsdDocumentPlanJob::new(source,1<<20).unwrap_or_else(|_|panic!("source refused")); let grant=RetainedCloneGrant { maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_depth:2,..Default::default() };
    let mut refused=false; for _ in 0..100 { match original_effect::with_effect(grant,4096,&mut None,|effect|job.advance(effect)) { Ok(_) => {}, Err(PsdError::Truncated(_)) => { refused=true; break }, Err(error)=>panic!("unexpected: {error:?}") } }
    assert!(refused); assert!(!job.progress().done); assert_eq!(job.source_bytes().as_ptr(),pointer); retire(job);
}

#[test]
fn unready_source_is_returned_without_allocation() {
    let bytes=include_bytes!("../../../🧪️tests/🧫️fixtures/rgb8-raw-layers.psd").to_vec(); let pointer=bytes.as_ptr();
    let source=PsdOwnedAdmission::new(bytes,PsdLimits::default()).unwrap();
    let (_,source)=PsdDocumentPlanJob::new(source,1<<20).err().unwrap();
    assert_eq!(source.bytes().as_ptr(),pointer); retire(source);
}

#[test]
fn consumed_record_cursor_is_refused_without_losing_source() {
    let bytes=include_bytes!("../../../🧪️tests/🧫️fixtures/rgb8-raw-layers.psd").to_vec(); let pointer=bytes.as_ptr();
    let mut source=PsdOwnedAdmission::new(bytes,PsdLimits::default()).unwrap(); for _ in 0..4 { source.advance(1).unwrap(); } while !source.advance_resource(1).unwrap().done {} source.begin_layer_records(1).unwrap(); source.advance_layer_record(1).unwrap();
    let (_,source)=PsdDocumentPlanJob::new(source,1<<20).err().unwrap(); assert_eq!(source.bytes().as_ptr(),pointer); retire(source);
}

#[test]
fn metadata_limit_refusal_returns_the_original_source() {
    let bytes=include_bytes!("../../../🧪️tests/🧫️fixtures/rgb8-raw-layers.psd").to_vec(); let pointer=bytes.as_ptr();
    let mut source=PsdOwnedAdmission::new(bytes,PsdLimits::default()).unwrap(); for _ in 0..4 { source.advance(1).unwrap(); } while !source.advance_resource(1).unwrap().done {} source.begin_layer_records(1).unwrap();
    let (error,source)=PsdDocumentPlanJob::new(source,0).err().unwrap(); assert!(matches!(error,PsdError::Limit { .. })); assert_eq!(source.bytes().as_ptr(),pointer); retire(source);
}

#[test]
fn neutral_page_counts_bound_collection_growth() {
    for row in include_str!("../../../🧪️tests/🧫️fixtures/document-plan-pages.csv").lines().skip(1) {
        let fields:Vec<usize>=row.split(',').map(|value|value.parse().unwrap()).collect();
        assert_eq!(PAGE_SIZE,fields[1]); assert_eq!(page_count(fields[0]),fields[2]);
    }
}

#[test]
fn many_layers_use_separately_funded_pages() {
    let input=include_bytes!("../../../🧪️tests/🧫️fixtures/rgb8-raw-layers.psd"); let count=129_usize;
    let info=2+count*(158-44)+count*(500-396); let mut bytes=input[..34].to_vec();
    bytes.extend_from_slice(&((info+8) as u32).to_be_bytes());bytes.extend_from_slice(&(info as u32).to_be_bytes());bytes.extend_from_slice(&(count as i16).to_be_bytes());
    for _ in 0..count { bytes.extend_from_slice(&input[44..158]); } for _ in 0..count { bytes.extend_from_slice(&input[396..500]); } bytes.extend_from_slice(&[0;4]);bytes.extend_from_slice(&input[598..]);
    let pointer=bytes.as_ptr();let mut source=PsdOwnedAdmission::new(bytes,PsdLimits::default()).unwrap();for _ in 0..4 { source.advance(1).unwrap(); }while !source.advance_resource(1).unwrap().done {}source.begin_layer_records(1).unwrap();
    let mut job=PsdDocumentPlanJob::new(source,1<<20).unwrap_or_else(|_|panic!("source refused"));let grant=RetainedCloneGrant { maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_depth:2,..Default::default() };
    for _ in 0..2000 { if job.progress().done { break } let demand=job.next_demand();assert!(demand.capacity_bytes<=PAGE_SIZE*size_of::<PsdPlannedLayer>().max(size_of::<PsdPlannedChannel>()));original_effect::with_effect(grant,4096,&mut None,|effect|job.advance(effect)).unwrap(); }
    assert!(job.progress().done);assert_eq!(job.layers.len(),2);assert_eq!(job.channels.len(),5);assert_eq!(job.progress().layers,count);assert_eq!(job.progress().channels,count*4);assert_eq!(job.source_bytes().as_ptr(),pointer);retire(job);
}

#[test]
fn empty_primary_layer_info_completes_without_page_allocations() {
    let input=include_bytes!("../../../🧪️tests/🧫️fixtures/rgb8-raw-layers.psd");let mut bytes=input[..34].to_vec();bytes.extend_from_slice(&0_u32.to_be_bytes());bytes.extend_from_slice(&input[598..]);let pointer=bytes.as_ptr();
    let mut source=PsdOwnedAdmission::new(bytes,PsdLimits::default()).unwrap();for _ in 0..4 { source.advance(1).unwrap(); }while !source.advance_resource(1).unwrap().done {}assert_eq!(source.begin_layer_records(1).unwrap().count,0);
    let mut job=PsdDocumentPlanJob::new(source,0).unwrap_or_else(|_|panic!("empty source refused"));let grant=RetainedCloneGrant { maximum_items:1,maximum_copy_bytes:1<<20,maximum_depth:2,..Default::default() };
    for _ in 0..10 { if job.progress().done { break } let mut actual=None;let (_,receipt)=original_effect::with_effect(grant,4096,&mut actual,|effect|job.advance(effect)).unwrap();assert_eq!(actual,None);assert_eq!(receipt.retained_capacity_bytes,0); }
    assert!(job.progress().done);assert_eq!(job.layers().count(),0);assert_eq!(job.channels().count(),0);assert_eq!(job.source_bytes().as_ptr(),pointer);retire(job);
}

#[test]
fn cancellation_after_planning_prevents_transfer() {
    let mut source=PsdOwnedAdmission::new(include_bytes!("../../../🧪️tests/🧫️fixtures/rgb8-raw-layers.psd").to_vec(),PsdLimits::default()).unwrap();for _ in 0..4 { source.advance(1).unwrap(); }while !source.advance_resource(1).unwrap().done {}source.begin_layer_records(1).unwrap();
    let pointer=source.bytes().as_ptr();let mut job=PsdDocumentPlanJob::new(source,1<<20).unwrap_or_else(|_|panic!("source refused"));let grant=RetainedCloneGrant { maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_depth:2,..Default::default() };
    for _ in 0..100 { if job.progress().done { break }original_effect::with_effect(grant,4096,&mut None,|effect|job.advance(effect)).unwrap(); }
    assert!(job.progress().done);job.cancel();assert!(matches!(original_effect::with_effect(grant,1,&mut None,|effect|job.take_result(effect)),Err(PsdError::Cancelled)));assert_eq!(job.source_bytes().as_ptr(),pointer);retire(job);
}

#[test]
fn zero_padding_of_up_to_three_bytes_is_admitted() {
    let input=include_bytes!("../../../🧪️tests/🧫️fixtures/rgb8-raw-layers.psd");
    for padding in 0..=3 {
        let mut bytes=input[..594].to_vec();bytes.extend(std::iter::repeat_n(0,padding));bytes.extend_from_slice(&input[594..]);bytes[34..38].copy_from_slice(&(560_u32+padding as u32).to_be_bytes());bytes[38..42].copy_from_slice(&(552_u32+padding as u32).to_be_bytes());
        let mut source=PsdOwnedAdmission::new(bytes,PsdLimits::default()).unwrap();for _ in 0..4 { source.advance(1).unwrap(); }while !source.advance_resource(1).unwrap().done {}source.begin_layer_records(1).unwrap();let mut job=PsdDocumentPlanJob::new(source,1<<20).unwrap_or_else(|_|panic!("source refused"));let grant=RetainedCloneGrant { maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_depth:2,..Default::default() };
        for _ in 0..100 { if job.progress().done { break }original_effect::with_effect(grant,4096,&mut None,|effect|job.advance(effect)).unwrap(); }assert!(job.progress().done);retire(job);
    }
}
