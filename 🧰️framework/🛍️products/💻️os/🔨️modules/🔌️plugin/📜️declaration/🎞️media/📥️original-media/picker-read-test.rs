//! 🧪️ Original picker pages remain owned while every read rechecks its document loan.
use super::*;
use super::super::{OriginalMediaFormatInput, PreviewSlot, PreviewState};
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{RetainedCloneGrant, paged::PagedBytes, retirement::controlled::ControlledRetirement};

fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:128,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64}}

#[test]
fn picker_read_rechecks_the_live_document_and_keeps_its_source(){
 let law:serde_json::Value=serde_json::from_str(include_str!("picker-blob.json")).unwrap();let original_revision=[law["revisionByte"].as_u64().unwrap() as u8;32];let document=law["document"].as_str().unwrap();
 for row in law["cases"].as_array().unwrap(){
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(801),Generation(1),grant(),semio_framework_job::default_now_us,u64::MAX,1<<20);caller.retain_dispatch().unwrap();
  let initial=OriginalMediaLoan{operation_id:801,generation:law["generation"].as_u64().unwrap(),instance_id:4,document_id:document,base_revision:&original_revision};
  let bytes=PagedBytes::<8192>::try_from_slice(&[11,22,33]).unwrap();let pointer=bytes.retained_bytes().contiguous_at(0).unwrap().as_ptr();let owner=ControlledRetirement::new(bytes).unwrap_or_else(|_|panic!("fixture original owner"));
  let binding=caller.turn(grant(),|cx|Ok(OriginalSourceBinding::borrow(cx))).unwrap();let format=OriginalMediaFormatInput::fixture(initial,0u8,owner).unwrap();let mut input=Box::new(OriginalGuestMediaInput{source:binding,input:format,cancelled:false,preview:ControlledRetirement::empty()});
  let mut cursor=None;assert!(caller.turn(grant(),|cx|PickerPagedRead::admit(&mut input,initial,&mut cursor,cx)).unwrap());let mut cursor=cursor.unwrap();
  let mut denied=[0xa5;3];assert_eq!(caller.turn(grant(),|cx|cx.with_original_work_loan(1,u64::MAX,|cx|cursor.advance(&mut input,initial,&mut denied,cx))).unwrap(),None);assert_eq!(denied,[0xa5;3]);assert_eq!(cursor.position(),0);
  let revision=[row["revisionByte"].as_u64().unwrap() as u8;32];let current=OriginalMediaLoan{operation_id:801,generation:row["generation"].as_u64().unwrap(),instance_id:4,document_id:row["document"].as_str().unwrap(),base_revision:&revision};
  let mut output=[0xa5;3];let actual=caller.turn(grant(),|cx|cursor.advance(&mut input,current,&mut output,cx));assert_eq!(actual.is_ok(),row["accepted"].as_bool().unwrap(),"{}",row["name"]);
  if row["accepted"]==true{assert_eq!(actual.unwrap(),Some(3));assert_eq!(output,[11,22,33]);assert!(caller.turn(grant(),|cx|cursor.rewind(&mut input,current,cx)).unwrap());assert_eq!(cursor.position(),0);assert_eq!(caller.turn(grant(),|cx|cursor.advance(&mut input,current,&mut output,cx)).unwrap(),Some(3));}else{assert_eq!(output,[0xa5;3]);assert_eq!(cursor.position(),0);assert!(caller.turn(grant(),|cx|cursor.advance(&mut input,initial,&mut output,cx)).is_err())}
  assert_eq!(input.input.bytes.original().unwrap().retained_bytes().contiguous_at(0).unwrap().as_ptr(),pointer);caller.cancel().cancel_now();
  for _ in 0..10000{if input.input.bytes.terminal_is_empty(){break}caller.turn(grant(),|cx|cx.with_original_retirement(|cx|input.close(cx))).unwrap();}assert!(input.input.bytes.terminal_is_empty());drop(input);caller.retire(grant());
 }
}

#[test]
fn picker_read_streams_multiple_fragments_without_replacing_the_original() {
    let law: serde_json::Value = serde_json::from_str(include_str!("picker-blob.json")).unwrap();
    let fixture = &law["fragmented"];
    let length = fixture["actualBytes"].as_u64().unwrap() as usize;
    let seed = fixture["seed"].as_u64().unwrap() as usize;
    let step = fixture["step"].as_u64().unwrap() as usize;
    let maximum = fixture["maximumFragment"].as_u64().unwrap() as usize;
    assert_eq!(maximum, NATURAL_READ_CHUNK);
    let expected: Vec<u8> = (0..length).map(|offset| ((seed + offset * step) % 256) as u8).collect();

    let mut caller = OriginalJobFixtureCaller::admit(
        OperationId(802), Generation(1), grant(), semio_framework_job::default_now_us, u64::MAX, 1 << 20,
    );
    caller.retain_dispatch().unwrap();
    let revision = [2; 32];
    let loan = OriginalMediaLoan {
        operation_id: 802, generation: 1, instance_id: 4, document_id: "fragment-test", base_revision: &revision,
    };
    let bytes = PagedBytes::<8192>::try_from_slice(&expected).unwrap();
    let first = bytes.retained_bytes().contiguous_at(0).unwrap().as_ptr();
    let owner = ControlledRetirement::new(bytes).unwrap_or_else(|_| panic!("fixture original owner"));
    let binding = caller.turn(grant(), |cx| Ok(OriginalSourceBinding::borrow(cx))).unwrap();
    let format = OriginalMediaFormatInput::fixture(loan, 0u8, owner).unwrap();
    let mut input = Box::new(OriginalGuestMediaInput { source: binding, input: format, cancelled: false, preview: ControlledRetirement::empty() });
    let mut reader = None;
    assert!(caller.turn(grant(), |cx| PickerPagedRead::admit(&mut input, loan, &mut reader, cx)).unwrap());
    let mut reader = reader.unwrap();
    let mut received = Vec::new();
    let mut fragment = [0; NATURAL_READ_CHUNK];
    while received.len() < length {
        let count = caller.turn(grant(), |cx| reader.advance(&mut input, loan, &mut fragment, cx))
            .unwrap().expect("funded fragment");
        assert!((1..=maximum).contains(&count));
        received.extend_from_slice(&fragment[..count]);
        assert_eq!(reader.position(), received.len());
    }
    assert_eq!(received, expected);
    assert_eq!(caller.turn(grant(), |cx| reader.advance(&mut input, loan, &mut [], cx)).unwrap(), Some(0));
    assert_eq!(input.input.bytes.original().unwrap().retained_bytes().contiguous_at(0).unwrap().as_ptr(), first);

    caller.cancel().cancel_now();
    for _ in 0..10_000 {
        if input.input.bytes.terminal_is_empty() { break; }
        caller.turn(grant(), |cx| cx.with_original_retirement(|cx| input.close(cx))).unwrap();
    }
    assert!(input.input.bytes.terminal_is_empty());
    drop(input);
    caller.retire(grant());
}

#[test]
fn preview_page_is_bounded_backpressured_and_bound_to_the_original_loan() {
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(803),Generation(1),grant(),semio_framework_job::default_now_us,u64::MAX,1<<20);
    caller.retain_dispatch().unwrap();
    let revision=[7;32];let loan=OriginalMediaLoan{operation_id:803,generation:1,instance_id:4,document_id:"preview",base_revision:&revision};
    let bytes=PagedBytes::<8192>::try_from_slice(&[1,2,3]).unwrap();
    let owner=ControlledRetirement::new(bytes).unwrap_or_else(|_|panic!("fixture original owner"));
    let binding=caller.turn(grant(),|cx|Ok(OriginalSourceBinding::borrow(cx))).unwrap();
    let format=OriginalMediaFormatInput::fixture(loan,0u8,owner).unwrap();
    let slot=PreviewSlot(std::sync::Arc::new(PreviewState::new()));
    let mut input=OriginalGuestMediaInput{source:binding,input:format,cancelled:false,preview:ControlledRetirement::empty()};
    assert!(!input.preview_requested());
    assert!(!caller.turn(grant(),|cx|input.publish_preview_page(loan,3,0,&[4,5,6],cx)).unwrap());
    input.preview=ControlledRetirement::retain(slot.clone());
    assert!(input.preview_requested());
    let body=[4,5,6];
    let held=slot.0.page.lock().unwrap();
    assert!(caller.turn(grant(),|cx|input.preview_page_pending(loan,cx)).unwrap());
    assert!(!caller.turn(grant(),|cx|input.publish_preview_page(loan,3,0,&body,cx)).unwrap());
    drop(held);
    assert!(!caller.turn(grant(),|cx|input.publish_preview_page(loan,3,0,&body,cx)).unwrap());
    let mut small=grant();small.maximum_copy_bytes=1;
    let other=[4,5,6];
    assert!(caller.turn(grant(),|cx|input.publish_preview_page(loan,3,0,&other,cx)).is_err());
    assert!(!caller.turn(small,|cx|cx.with_original_work_loan(1,u64::MAX,|cx|input.publish_preview_page(loan,3,0,&body,cx))).unwrap());
    assert!(!caller.turn(small,|cx|cx.with_original_work_loan(1,u64::MAX,|cx|input.publish_preview_page(loan,3,0,&body,cx))).unwrap());
    assert!(!caller.turn(small,|cx|cx.with_original_work_loan(1,u64::MAX,|cx|input.publish_preview_page(loan,3,0,&body,cx))).unwrap());
    assert!(caller.turn(small,|cx|cx.with_original_work_loan(1,u64::MAX,|cx|input.publish_preview_page(loan,3,0,&body,cx))).unwrap());
    assert!(caller.turn(grant(),|cx|input.preview_page_pending(loan,cx)).unwrap());
    assert!(!caller.turn(grant(),|cx|input.publish_preview_page(loan,3,0,&body,cx)).unwrap());
    let page=slot.0.page.lock().unwrap().take().unwrap();assert_eq!((page.extent,page.offset,page.bytes.as_slice()),(3,0,&[4,5,6][..]));
    let mut delivered=ControlledRetirement::retain(page);
    for _ in 0..10000 {
        if delivered.terminal_is_empty(){break}
        caller.turn(grant(),|cx|cx.with_original_retirement(|cx|{
            let body=cx.retained_grant().maximum_copy_bytes;
            super::super::close_original_effect_step(cx,delivered.next_demand(body)?,|effect|delivered.step(body,effect))
        })).unwrap();
    }
    assert!(delivered.terminal_is_empty());drop(delivered);
    assert!(!caller.turn(grant(),|cx|input.preview_page_pending(loan,cx)).unwrap());
    assert!(caller.turn(grant(),|cx|input.publish_preview_page(loan,3,1,&[1,2],cx)).is_err());
    assert!(!caller.turn(grant(),|cx|input.publish_preview_page(loan,3,0,&body,cx)).unwrap());
    assert!(!caller.turn(small,|cx|cx.with_original_work_loan(1,u64::MAX,|cx|input.publish_preview_page(loan,3,0,&body,cx))).unwrap());
    let changed=[8;32];let stale=OriginalMediaLoan{base_revision:&changed,..loan};
    assert!(caller.turn(grant(),|cx|input.publish_preview_page(stale,3,0,&[1,2,3],cx)).is_err());
    caller.cancel().cancel_now();
    for _ in 0..10000 { if input.close_demand(grant().maximum_copy_bytes).unwrap().is_none(){break} caller.turn(grant(),|cx|cx.with_original_retirement(|cx|input.close(cx))).unwrap(); }
    assert!(input.close_demand(grant().maximum_copy_bytes).unwrap().is_none());
    drop(input);
    let mut picker_lease=ControlledRetirement::retain(slot);
    for _ in 0..10000 {
        if picker_lease.terminal_is_empty(){break}
        caller.turn(grant(),|cx|cx.with_original_retirement(|cx|{
            let body=cx.retained_grant().maximum_copy_bytes;
            super::super::close_original_effect_step(cx,picker_lease.next_demand(body)?,|effect|picker_lease.step(body,effect))
        })).unwrap();
    }
    assert!(picker_lease.terminal_is_empty());drop(picker_lease);caller.retire(grant());
}

#[test]
fn preview_overcapacity_retains_the_exact_owner_for_funded_retirement() {
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(804),Generation(1),grant(),semio_framework_job::default_now_us,u64::MAX,1<<20);
    caller.retain_dispatch().unwrap();
    caller.turn(grant(),|_|Ok(())).unwrap();
    let body=[1,2,3];let mut page=None;let mut narrow=grant();narrow.maximum_capacity_bytes=body.len();
    let result=caller.turn(narrow,|cx|super::super::run(cx,|effect|super::super::reserve_preview_page(effect,&mut page,3,0,&body,|buffer,count|buffer.try_reserve_exact(count*2))));
    assert!(result.is_err());
    let page=page.take().expect("overcapacity remains owned");assert!(page.bytes.capacity()>=body.len()*2);
    let mut retirement=ControlledRetirement::retain(page);caller.cancel().cancel_now();
    for _ in 0..10000 {
        if retirement.terminal_is_empty(){break}
        caller.turn(grant(),|cx|cx.with_original_retirement(|cx|{
            let body=cx.retained_grant().maximum_copy_bytes;
            super::super::close_original_effect_step(cx,retirement.next_demand(body)?,|effect|retirement.step(body,effect))
        })).unwrap();
    }
    assert!(retirement.terminal_is_empty());drop(retirement);caller.retire(grant());
}
