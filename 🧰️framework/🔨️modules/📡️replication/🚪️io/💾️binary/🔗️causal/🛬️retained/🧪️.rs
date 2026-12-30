//! 🧪️ The canonical causal fixture retains its original paged source binding.
use super::*;

#[test]
fn paged_causal_fields_match_the_canonical_batch() {
    let hex=include_str!("../🛫️native/📬️.hex").trim();
    let bytes=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect::<Vec<_>>();
    let source=semio_framework_value::paged::PagedBytes::<65536>::try_from_slice(&bytes).unwrap();
    let reference=super::super::decode_envelopes(&source).unwrap();
    let mut cursor=RetainedCausalCursor::new(&source).unwrap();
    let denied=semio_framework_value::RetainedCloneGrant::default();
    assert_eq!(cursor.advance(&source,denied).unwrap(),None);
    let grant=semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:usize::MAX,maximum_capacity_bytes:usize::MAX,maximum_release_bytes:usize::MAX,maximum_depth:usize::MAX};
    let foreign=semio_framework_value::paged::PagedBytes::<65536>::try_from_slice(&bytes).unwrap();
    assert!(cursor.advance(&foreign,grant).is_err());
    let mut rows=0;
    let mut mutation_ids=Vec::new();
    for _ in 0..1000 {
        if cursor.is_complete(){break}
        let token=cursor.advance(&source,grant).unwrap();cursor.take_receipt();
        match token {
            Some(RetainedCausalToken::EndEnvelope)=>rows+=1,
            Some(RetainedCausalToken::Field(kind,_))=>{
                let mut receiving=None;
                let demand=cursor.field_demands();
                let denied=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..grant};
                assert!(!cursor.take_field(&source,&mut receiving,denied).unwrap());
                assert!(!cursor.take_field(&foreign,&mut receiving,grant).is_ok());
                assert!(receiving.is_none());
                assert!(cursor.take_field(&source,&mut receiving,grant).unwrap());cursor.take_receipt();
                match receiving.unwrap(){
                    RetainedCausalFieldDecoder::Text(mut field)=>{
                        for _ in 0..1000 {if field.is_ready(){break}field.advance(&source,grant).unwrap();field.take_receipt();}
                        assert!(field.is_ready());let mut received=None;
                        field.take_text_into(&mut received,grant).unwrap();field.take_receipt();
                        assert!(field.terminal_is_empty());if kind==RetainedCausalField::Mutation{mutation_ids.push(received.unwrap());}
                    },
                    RetainedCausalFieldDecoder::Bytes(mut field)=>{
                        for _ in 0..1000 {if field.is_ready(){break}field.advance(&source,grant).unwrap();field.take_receipt();}
                        assert!(field.is_ready());let mut received=None;
                        field.take_into(&mut received,grant).unwrap();field.take_receipt();assert!(field.terminal_is_empty());
                        let mut received=received.unwrap();let expected=if kind==RetainedCausalField::DiffPayload{&reference[rows].diff.payload}else{&reference[rows].inverse.payload};assert!(received.iter().eq(expected.iter()));while !received.retained_bytes().terminal_is_empty(){received.cold_retire_page(usize::MAX).unwrap();}
                    },
                }
            },
            _=>{},
        }
    }
    assert!(cursor.is_complete());
    assert_eq!(rows,reference.len());
    assert_eq!(mutation_ids,reference.iter().map(|row|row.mutation_id.0.clone()).collect::<Vec<_>>());
}

#[test]
fn malformed_batch_and_cancel_preserve_cursor_frontier(){
    let source=semio_framework_value::paged::PagedBytes::<32>::try_from_slice(&[0,0]).unwrap();
    assert!(super::super::decode_envelopes(&source).is_err());
    let mut cursor=RetainedCausalCursor::new(&source).unwrap();
    let demand=cursor.demands();
    let grant=semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};
    let denied=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..grant};
    assert_eq!(cursor.advance(&source,denied).unwrap(),None);
    assert_eq!(cursor.advance(&source,grant).unwrap(),Some(RetainedCausalToken::Scalar(RetainedCausalScalar::BatchCount,0)));cursor.take_receipt();
    assert!(cursor.advance(&source,grant).is_err());
    assert!(cursor.advance(&source,grant).is_err());
    cursor.cancel();assert!(cursor.is_cancelled());assert_eq!(cursor.advance(&source,grant).unwrap(),None);
}

fn retire<T:semio_framework_value::retirement::RetireOwned>(value:T,grant:semio_framework_value::RetainedCloneGrant){
    let mut close=semio_framework_value::retirement::controlled::ControlledRetirement::retain(value);
    for _ in 0..100000 {if close.terminal_is_empty(){return}let outcome=semio_framework_value_clone_source_testing::drive::drive(grant,1<<20,|effect|close.step(4096,effect));outcome.result.unwrap();}
    panic!("owned recipient did not retire");
}

#[test]
fn retained_recipient_matches_canonical_envelopes_and_retires_partial_rows(){
    let hex=include_str!("../🛫️native/📬️.hex").trim();let bytes=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect::<Vec<_>>();
    let source=semio_framework_value::paged::PagedBytes::<65536>::try_from_slice(&bytes).unwrap();let expected=super::super::decode_envelopes(&source).unwrap();
    let grant=semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};
    let mut partial=RetainedCausalEnvelopeRecipient::default();let mut original=Some("partial".to_string());let pointer=original.as_ref().unwrap().as_ptr();let denied=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:0,..grant};assert!(partial.text(RetainedCausalField::Mutation,&mut original,denied).unwrap().is_none());assert_eq!(original.as_ref().unwrap().as_ptr(),pointer);assert!(partial.text(RetainedCausalField::Mutation,&mut original,grant).unwrap().is_some());retire(partial,grant);
    let mut cursor=RetainedCausalCursor::new(&source).unwrap();let mut recipient=RetainedCausalEnvelopeRecipient::default();let mut row=0;
    for _ in 0..10000 {if cursor.is_complete(){break}let token=cursor.advance(&source,grant).unwrap();cursor.take_receipt();match token{
        Some(RetainedCausalToken::Scalar(RetainedCausalScalar::BatchCount,_))=>{},
        Some(RetainedCausalToken::Scalar(kind,value))=>{assert!(recipient.scalar(kind,value,grant).unwrap().is_some());},
        Some(RetainedCausalToken::Field(kind,_))=>{let mut decoder=None;assert!(cursor.take_field(&source,&mut decoder,grant).unwrap());cursor.take_receipt();match decoder.unwrap(){
            RetainedCausalFieldDecoder::Text(mut decoder)=>{for _ in 0..10000{if decoder.is_ready(){break}decoder.advance(&source,grant).unwrap();decoder.take_receipt();}let mut input=None;decoder.take_text_into(&mut input,grant).unwrap();decoder.take_receipt();while input.is_some(){let pointer=input.as_ref().unwrap().as_ptr();let denied=semio_framework_value::RetainedCloneGrant{maximum_items:0,..grant};assert!(recipient.text(kind,&mut input,denied).unwrap().is_none());assert_eq!(input.as_ref().unwrap().as_ptr(),pointer);assert!(recipient.text(kind,&mut input,grant).unwrap().is_some());}},
            RetainedCausalFieldDecoder::Bytes(mut decoder)=>{for _ in 0..10000{if decoder.is_ready(){break}decoder.advance(&source,grant).unwrap();decoder.take_receipt();}let mut input=None;decoder.take_into(&mut input,grant).unwrap();decoder.take_receipt();assert!(recipient.payload(kind,&mut input,grant).unwrap().is_some());},
        }},
        Some(RetainedCausalToken::EndEnvelope)=>{let mut output=None;assert!(recipient.take(&mut output,grant).unwrap().is_some());let output=output.unwrap();assert_eq!(output,expected[row]);retire(output,grant);retire(recipient,grant);recipient=RetainedCausalEnvelopeRecipient::default();row+=1;},None=>{},
    }}
    assert!(cursor.is_complete());assert_eq!(row,expected.len());retire(recipient,grant);for row in expected{retire(row,grant);}
}

#[test]
fn retained_batch_receiver_preserves_rows_source_and_cancellation(){
 let hex=include_str!("../🛫️native/📬️.hex").trim();let bytes=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect::<Vec<_>>();
 let source=semio_framework_value::paged::PagedBytes::<65536>::try_from_slice(&bytes).unwrap();let foreign=semio_framework_value::paged::PagedBytes::<65536>::try_from_slice(&bytes).unwrap();let expected=super::super::decode_envelopes(&source).unwrap();
 let grant=semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};let denied=semio_framework_value::RetainedCloneGrant::default();
 let mut receiver=RetainedCausalBatchReceiver::new(&source).unwrap();assert!(receiver.step(&source,grant,0).unwrap().is_none());assert!(receiver.step(&foreign,grant,2).is_err());assert!(receiver.step(&source,denied,2).unwrap().is_none());let mut rows=0;
 for _ in 0..10000{if receiver.is_complete(){break}if receiver.row_ready(){let mut row=None;assert!(receiver.take_row(&source,&mut row,denied,2).unwrap().is_none());assert!(receiver.take_row(&foreign,&mut row,grant,2).is_err());assert!(receiver.take_row(&source,&mut row,grant,2).unwrap().is_some());assert_eq!(row.as_ref().unwrap(),&expected[rows]);retire(row.unwrap(),grant);rows+=1;}else{receiver.step(&source,grant,2).unwrap();}}
 assert!(receiver.is_complete());assert_eq!(rows,expected.len());retire(receiver,grant);
 let mut receiver=RetainedCausalBatchReceiver::new(&source).unwrap();for _ in 0..5{receiver.step(&source,grant,2).unwrap();}receiver.cancel();assert!(receiver.is_cancelled());assert!(receiver.step(&source,grant,2).unwrap().is_none());retire(receiver,grant);for row in expected{retire(row,grant);}
}

#[test]
fn retained_batch_requires_terminal_extent_before_completion(){
 let source=semio_framework_value::paged::PagedBytes::<32>::try_from_slice(&[0,0]).unwrap();let grant=semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};let mut receiver=RetainedCausalBatchReceiver::new(&source).unwrap();
 assert!(receiver.step(&source,grant,1).unwrap().is_some());assert!(!receiver.is_complete());assert!(receiver.step(&source,grant,1).is_err());assert!(!receiver.is_complete());receiver.cancel();retire(receiver,grant);
}

#[test]
fn source_bound_cursor_preserves_receipt_until_paid_retirement(){
 use semio_framework_value::retirement::RetireOwned;
 fn exclusive<T:RetireOwned>(){}
 exclusive::<RetainedCausalBatchReceiver>();
 let source=[0u8];let mut cursor=RetainedCausalCursor::new(source.as_slice()).unwrap();
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};
 assert!(cursor.retirement_ready());assert!(cursor.advance(source.as_slice(),grant).unwrap().is_some());assert!(!cursor.retirement_ready());
 let (_,receipt)=cursor.take_receipt().expect("original cursor receipt remains owned");assert_eq!(receipt.copied_items,1);assert!(cursor.retirement_ready());
 retire(cursor,grant);
}

/// 📏️ An operation above the former 256 KiB bound is read by the peer decoder and the guest port alike.
#[test]
fn a_large_operation_passes_every_reader() {
    let hex=include_str!("../🛫️native/📬️.hex").trim();
    let bytes=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect::<Vec<_>>();
    for size in [262_145,307_200,1_468_006,20_971_520] {
        let original=semio_framework_value::paged::PagedBytes::<65536>::try_from_slice(&bytes).unwrap();
        let mut envelopes=super::super::decode_envelopes(&original).unwrap();
        for _ in 0..size {envelopes[0].diff.payload.retained_bytes_mut().try_push(7).unwrap();}
        let source=semio_framework_value::paged::PagedBytes::<65536>::try_from_slice(&super::super::encode_envelopes(&envelopes)).unwrap();
        assert_eq!(super::super::decode_document_backbone_envelopes_exact(&source).expect("the peer decoder reads it").len(),envelopes.len(),"{size}");
        let grant=semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:usize::MAX,maximum_capacity_bytes:usize::MAX,maximum_release_bytes:usize::MAX,maximum_depth:usize::MAX};
        let mut cursor=RetainedCausalCursor::new(&source).unwrap();
        let mut rows=0;
        for _ in 0..10_000 {
            if cursor.is_complete(){break}
            let token=cursor.advance(&source,grant).unwrap();cursor.take_receipt();cursor.pending=None;
            if token==Some(RetainedCausalToken::EndEnvelope){rows+=1;}
        }
        assert!(cursor.is_complete(),"{size}");
        assert_eq!(rows,envelopes.len(),"{size}");
    }
}

#[test]
fn configured_limits_match_exact_decoder_and_terminal_extent(){
 let cases:serde_json::Value=serde_json::from_str(include_str!("configured-limits.json")).unwrap();
 let hex=include_str!("../🛫️native/📬️.hex").trim();let original=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect::<Vec<_>>();
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:usize::MAX,maximum_capacity_bytes:usize::MAX,maximum_release_bytes:usize::MAX,maximum_depth:usize::MAX};
 for case in cases.as_array().unwrap(){
  let mut bytes=original.clone();let mut limits=super::super::DocumentBackboneBatchLimitsV1::default();let maximum=case["maximum"].as_u64().unwrap() as usize;
  match case["field"].as_str().unwrap(){"bytes"=>limits.maximum_bytes=maximum,"envelopes"=>limits.maximum_envelopes=maximum,"dependencies_per_envelope"=>limits.maximum_dependencies_per_envelope=maximum,"total_dependencies"=>limits.maximum_total_dependencies=maximum,"target_segments_per_envelope"=>limits.maximum_target_segments_per_envelope=maximum,"total_target_segments"=>limits.maximum_total_target_segments=maximum,"identifier_bytes"=>limits.maximum_identifier_bytes=maximum,"schema_bytes"=>limits.maximum_schema_bytes=maximum,"payload_bytes"=>limits.maximum_payload_bytes=maximum,"trailing"=>bytes.push(0),_=>unreachable!()}
  let source=semio_framework_value::paged::PagedBytes::<65536>::try_from_slice(&bytes).unwrap();
  let reference=match super::super::decode_document_backbone_envelopes_exact_with_limits(&source,limits){Ok(rows)=>{for row in rows{retire(row,grant)}true},Err(_)=>false};
  assert_eq!(RetainedCausalBatchReceiver::with_limits(&source,limits).is_ok(),bytes.len()<=limits.maximum_bytes);
  let actual=match RetainedCausalCursor::with_limits(&source,limits){Err(_)=>false,Ok(mut cursor)=>{let mut valid=true;for _ in 0..10000{if cursor.is_complete(){break}match cursor.advance(&source,grant){Ok(_)=>{cursor.take_receipt();cursor.pending=None},Err(_)=>{valid=false;break}}}valid&&cursor.is_complete()}};
  assert_eq!(reference,case["accepted"].as_bool().unwrap(),"{}",case["name"]);assert_eq!(actual,reference,"{}",case["name"]);
 }
}

#[test]
fn configured_policy_cannot_exceed_hot_port_ceiling(){
 let source=[0u8];let mut limits=super::super::DocumentBackboneBatchLimitsV1::default();limits.maximum_envelopes+=1;
 assert!(RetainedCausalCursor::with_limits(source.as_slice(),limits).is_err());
 assert!(RetainedCausalBatchReceiver::with_limits(source.as_slice(),limits).is_err());
}
