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
