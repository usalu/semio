//! 🧪️ Original natural BRep admission and source return.
use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, close_original_effect_step};
use semio_framework_value::RetainedCloneGrant;

fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 128, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 } }

#[test]
fn paid_large_archive_header_rewinds_and_returns_the_original_source() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/📦️carrier/🧪️limits.json")).unwrap();
    let row = fixture["cases"].as_array().unwrap().iter().find(|row| row["name"] == "large archive pack").unwrap();
    let pack_bytes = row["packBytes"].as_u64().unwrap() as usize;
    let file = super::super::encode_source_carrier("x", super::super::Unit::Millimetre, super::super::Frame::ZUp, &vec![7; pack_bytes]).unwrap();
    for cancel in [false, true] {
        let bytes = PagedBytes::<131072>::try_from_slice(&file).unwrap();
        let pointer = bytes.retained_bytes().contiguous_at(0).unwrap().as_ptr();
        let mut source = Some(ControlledRetirement::new(bytes).unwrap_or_else(|_| panic!("source owner")));
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(731), Generation(1), grant(), semio_framework_job::default_now_us, u64::MAX, 1 << 22);
        caller.retain_dispatch().unwrap();
        let mut reader = None;
        assert!(caller.turn(grant(), |cx| NaturalPagedRead::admit(&mut source, &mut reader, cx)).unwrap());
        let mut header = None;
        let mut foreign = OriginalJobFixtureCaller::admit(OperationId(731), Generation(1), grant(), semio_framework_job::default_now_us, u64::MAX, 1 << 22);
        foreign.retain_dispatch().unwrap();
        assert!(foreign.turn(grant(), |cx| NaturalBrepHeader::admit(&mut reader, &mut header, cx)).is_err());
        assert_eq!(reader.as_ref().unwrap().position(), 0);
        assert!(header.is_none());
        foreign.retire(grant());
        let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant() };
        assert!(!caller.turn(denied, |cx| NaturalBrepHeader::admit(&mut reader, &mut header, cx)).unwrap());
        assert!(reader.is_some());
        assert!(caller.turn(grant(), |cx| NaturalBrepHeader::admit(&mut reader, &mut header, cx)).unwrap());
        let mut header = header.unwrap();
        let tiny_read = RetainedCloneGrant { maximum_items: 1, ..grant() };
        assert!(!caller.turn(tiny_read, |cx| header.advance(cx)).unwrap());
        assert_eq!(header.reader.as_ref().unwrap().position(), 0);
        for turn in 0..100 {
            if caller.turn(grant(), |cx| header.advance(cx)).unwrap() { break; }
            if cancel && turn == 0 { break; }
        }
        if cancel { assert_eq!(header.source_id(), None); assert_eq!(header.pack_range(), None); }
        else { assert_eq!(header.source_id(), Some("x")); assert_eq!(header.pack_range(), Some(14..14 + pack_bytes)); assert_eq!(header.header().unwrap().unit, super::super::Unit::Millimetre); assert_eq!(header.header().unwrap().frame, super::super::Frame::ZUp); }
        if cancel { caller.cancel().cancel_now(); }
        let mut returned = None;
        if cancel {
            for _ in 0..32 { if caller.turn(grant(), |cx| cx.with_original_retirement(|cx| header.return_source(&mut returned, cx))).unwrap() { break; } }
        } else {
            let mut reader = None;
            for _ in 0..32 { if caller.turn(grant(), |cx| header.take_reader(&mut reader, cx)).unwrap() { break; } }
            let mut reader = reader.unwrap();
            assert_eq!(reader.position(), 0);
            for _ in 0..32 { if caller.turn(grant(), |cx| cx.with_original_retirement(|cx| reader.return_source(&mut returned, cx))).unwrap() { break; } }
        }
        let mut owner = returned.unwrap();
        assert_eq!(owner.original().unwrap().retained_bytes().contiguous_at(0).unwrap().as_ptr(), pointer);
        for _ in 0..10000 {
            if owner.terminal_is_empty() { break; }
            caller.turn(grant(), |cx| cx.with_original_retirement(|cx| { let body = cx.retained_grant().maximum_copy_bytes; let d = owner.next_demand(body)?; close_original_effect_step(cx, d, |effect| owner.step(body, effect))?; Ok(()) })).unwrap();
        }
        assert!(owner.terminal_is_empty());
        drop(owner);
        drop(header);
        caller.retire(grant());
    }
}
