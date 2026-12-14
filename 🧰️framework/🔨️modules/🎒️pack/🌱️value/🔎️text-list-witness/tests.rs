//! 🧪️ Neutral list cases checked against the pack owner.
use super::*;
use semio_framework_dsl_record::{FieldSpec,FieldValue,RecordLayout,RecordSpec,RecordValue,Shape};
use semio_framework_replication_codec::ByteReader;

#[test]
fn borrowed_list_accepts_exact_reference_output_one_byte_at_a_time(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("fixture.json")).unwrap();
    assert_eq!(fixture["version"],1);
    for case in fixture["cases"].as_array().unwrap(){
        let values:Vec<String>=case["texts"].as_array().unwrap().iter().map(|value|{
            if let Some(text)=value.as_str(){text.to_owned()}else{
                value["unit"].as_str().unwrap().repeat(value["repeat"].as_u64().unwrap() as usize)
            }
        }).collect();
        let spec=RecordSpec::new(None,RecordLayout::Inline,vec![FieldSpec::new(0,"items",Shape::List(Box::new(Shape::Text)))]);
        let record=RecordValue{fields:[(0,FieldValue::List(values.iter().cloned().map(FieldValue::Text).collect()))].into_iter().collect()};
        let wire=crate::encode_record_body(&spec,&record,&crate::EncodeOptions::default()).unwrap();
        assert!(crate::decode_record_body_exact(&wire,&spec,&crate::DecodeOptions::default()).is_ok());
        let mut reader=ByteReader::new(&wire);
        let symbols=reader.read_varint_u64().unwrap();
        for _ in 0..symbols {let len=reader.read_varint_u64().unwrap() as usize;reader.read_bytes(len).unwrap();}
        assert_eq!(reader.read_varint_u64().unwrap(),1);
        assert_eq!(reader.read_varint_u64().unwrap(),0);
        let start=reader.position();
        let mut cursor=BorrowedTextListCursor::new(&wire,(start,wire.len()),symbols,100,4096).unwrap();
        let original=cursor.position();
        assert_eq!(cursor.advance(0).unwrap(),TextListStep::Progress{consumed:0});
        assert_eq!(cursor.position(),original);
        loop {
            let before=cursor.position();
            match cursor.advance(1).unwrap(){
                TextListStep::Progress{consumed}=>{assert_eq!(consumed,1);assert_eq!(cursor.position(),before+1)},
                TextListStep::Complete=>{assert_eq!(cursor.position(),wire.len());break;}
            }
        }
    }
}

#[test]
fn local_boundary_refuses_nonminimal_out_of_range_truncation_and_invalid_utf8(){
    for wire in [
        vec![TAG_LIST,0x80,0],
        vec![TAG_LIST,1,TAG_STR,1],
        vec![TAG_LIST,1,TAG_STR],
        vec![TAG_LIST,0,9],
        vec![TAG_LIST,1,TAG_STR_INLINE,1,b'a'],
    ]{
        let mut cursor=BorrowedTextListCursor::new(&wire,(0,wire.len()),1,10,4096).unwrap();
        assert!(loop {match cursor.advance(1){Ok(TextListStep::Progress{..})=>continue,Ok(TextListStep::Complete)=>break false,Err(_)=>break true}});
        assert!(cursor.advance(1).is_err());
    }
    let mut invalid=vec![TAG_LIST,1,TAG_STR_INLINE,0x81,1];
    invalid.extend(std::iter::repeat_n(b'a',128));invalid.push(0xff);
    let mut cursor=BorrowedTextListCursor::new(&invalid,(0,invalid.len()),0,10,4096).unwrap();
    assert!(loop {match cursor.advance(1){Ok(TextListStep::Progress{..})=>continue,Ok(TextListStep::Complete)=>break false,Err(_)=>break true}});
}

#[test]
fn borrowed_symbols_match_reference_and_neutral_cases(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("symbol-fixture.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap(){
        let bytes:Vec<u8>=case["bytes"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect();
        let mut cursor=BorrowedSymbolTableCursor::new(&bytes,(0,bytes.len()),10,100).unwrap();
        let mut complete=false;
        for _ in 0..1000 {
            let before=cursor.position();
            assert_eq!(cursor.advance(0).unwrap(),SymbolTableStep::Progress{work:0,consumed:0});
            match cursor.advance(1){
                Ok(SymbolTableStep::Progress{work,consumed})=>{assert_eq!(work,1);assert!(consumed<=1);assert_eq!(cursor.position(),before+consumed);},
                Ok(SymbolTableStep::Complete)=>{complete=true;break;},
                Err(_)=>break,
            }
        }
        assert_eq!(complete,case["valid"].as_bool().unwrap(),"{case}");
    }
    for values in [vec![],vec!["a","ab","é"],vec!["repeated","repeated"]] {
        let spec=RecordSpec::new(None,RecordLayout::Inline,vec![FieldSpec::new(0,"items",Shape::List(Box::new(Shape::Text)))]);
        let record=RecordValue{fields:[(0,FieldValue::List(values.into_iter().map(|s|FieldValue::Text(s.to_owned())).collect()))].into_iter().collect()};
        let wire=crate::encode_record_body(&spec,&record,&crate::EncodeOptions::default()).unwrap();
        assert!(crate::decode_record_body_exact(&wire,&spec,&crate::DecodeOptions::default()).is_ok());
        let mut reader=ByteReader::new(&wire);
        let count=reader.read_varint_u64().unwrap();
        for _ in 0..count{let len=reader.read_varint_u64().unwrap() as usize;reader.read_bytes(len).unwrap();}
        let end=reader.position();
        let mut cursor=BorrowedSymbolTableCursor::new(&wire,(0,end),100,4096).unwrap();
        loop{match cursor.advance(1).unwrap(){SymbolTableStep::Progress{..}=>{},SymbolTableStep::Complete=>break}}
    }
}

#[test]
fn symbol_prefix_stops_before_record_fields(){
    let wire=[1,1,b'a',1,0];
    let mut cursor=BorrowedSymbolTableCursor::new_prefix(&wire,(0,wire.len()),1,1).unwrap();
    loop{match cursor.advance(1).unwrap(){SymbolTableStep::Progress{..}=>{},SymbolTableStep::Complete=>break}}
    assert_eq!(cursor.count(),Some(1));assert_eq!(cursor.position(),3);
    let mut exact=BorrowedSymbolTableCursor::new(&wire,(0,wire.len()),1,1).unwrap();
    assert!(loop{match exact.advance(1){Ok(SymbolTableStep::Progress{..})=>{},Ok(SymbolTableStep::Complete)=>break false,Err(_)=>break true}});
}

#[derive(semio_framework_dsl_record_derive::DslEnum)]
enum DerivedAckFixture { Before, Ack { op_ids:Vec<String> }, After }

#[test]
fn generated_identity_selects_actual_encoded_record_and_text_list(){
    use semio_framework_dsl_record::{BorrowedDslVariants,BorrowedShape,DslVariants};
    let message=DerivedAckFixture::Ack{op_ids:vec!["alpha".into(),"beta".into()]};
    let (_,ordinal,spec)=message.projected_borrowed_variant_identity();
    assert_eq!(spec.fields.len(),1);
    let field=&spec.fields[0];
    assert!(matches!(field.shape,BorrowedShape::List(inner) if matches!(inner(),BorrowedShape::Text)));
    let (name,record)=message.to_named_record();
    let variants=DerivedAckFixture::variants();
    assert_eq!(variants[ordinal].0,name);
    let ordinary=(variants[ordinal].1.ordinary)();
    let wire=crate::encode_record_body(&ordinary,&record,&crate::EncodeOptions::default()).unwrap();
    assert!(crate::decode_record_body_exact(&wire,&ordinary,&crate::DecodeOptions::default()).is_ok());
    let mut symbols=BorrowedSymbolTableCursor::new_prefix(&wire,(0,wire.len()),100,4096).unwrap();
    loop{match symbols.advance(1).unwrap(){SymbolTableStep::Progress{..}=>{},SymbolTableStep::Complete=>break}}
    let mut reader=ByteReader::new(&wire);
    let count=reader.read_varint_u64().unwrap();
    for _ in 0..count{let len=reader.read_varint_u64().unwrap() as usize;reader.read_bytes(len).unwrap();}
    assert_eq!(reader.position(),symbols.position());
    assert_eq!(reader.read_varint_u64().unwrap(),1);
    assert_eq!(reader.read_varint_u64().unwrap(),u64::from(field.id));
    let mut list=BorrowedTextListCursor::new(&wire,(reader.position(),wire.len()),count,100,4096).unwrap();
    loop{match list.advance(1).unwrap(){TextListStep::Progress{..}=>{},TextListStep::Complete=>break}}
}

#[test]
fn item_steps_report_actual_symbol_and_inline_ranges_without_copying(){
    let long_unique="u".repeat(129);
    let long_repeated="r".repeat(129);
    let values=vec!["alpha".to_owned(),long_unique.clone(),long_repeated.clone(),long_repeated];
    let spec=RecordSpec::new(None,RecordLayout::Inline,vec![FieldSpec::new(0,"items",Shape::List(Box::new(Shape::Text)))]);
    let record=RecordValue{fields:[(0,FieldValue::List(values.iter().cloned().map(FieldValue::Text).collect()))].into_iter().collect()};
    let wire=crate::encode_record_body(&spec,&record,&crate::EncodeOptions::default()).unwrap();
    let mut reader=ByteReader::new(&wire);
    let count=reader.read_varint_u64().unwrap();
    let mut symbols=Vec::new();
    for _ in 0..count{let len=reader.read_varint_u64().unwrap() as usize;symbols.push(std::str::from_utf8(reader.read_bytes(len).unwrap()).unwrap());}
    assert_eq!(reader.read_varint_u64().unwrap(),1);assert_eq!(reader.read_varint_u64().unwrap(),0);
    let mut cursor=BorrowedTextListCursor::new(&wire,(reader.position(),wire.len()),count,100,4096).unwrap();
    let mut observed=Vec::new();let mut inline_count=0;let mut symbol_count=0;
    loop{
        let before=cursor.position();
        assert!(matches!(cursor.advance_item(0).unwrap(),TextListItemStep::Progress{consumed:0}|TextListItemStep::Complete));
        assert_eq!(cursor.position(),before);
        match cursor.advance_item(1).unwrap(){
            TextListItemStep::Progress{consumed}=>assert_eq!(consumed,1),
            TextListItemStep::Item{consumed,item}=>{
                assert_eq!(consumed,1);
                match item{
                    BorrowedTextListItem::Symbol(index)=>{symbol_count+=1;observed.push(symbols[index as usize]);},
                    BorrowedTextListItem::Inline{start,end}=>{inline_count+=1;observed.push(std::str::from_utf8(&wire[start..end]).unwrap());}
                }
            },
            TextListItemStep::Complete=>break,
        }
    }
    assert_eq!(observed,values.iter().map(String::as_str).collect::<Vec<_>>());
    assert_eq!((symbol_count,inline_count),(3,1));
}

#[test]
fn symbol_item_steps_report_ordered_exact_ranges(){
    let wire=[3,0,1,b'a',2,0xc3,0xa9,99];
    let mut cursor=BorrowedSymbolTableCursor::new_prefix(&wire,(0,wire.len()),3,10).unwrap();
    let mut items=Vec::new();
    loop{match cursor.advance_item(1).unwrap(){
        SymbolTableItemStep::Progress{work,..}=>assert_eq!(work,1),
        SymbolTableItemStep::Item{work,index,start,end,..}=>{assert_eq!(work,1);items.push((index,std::str::from_utf8(&wire[start..end]).unwrap()));},
        SymbolTableItemStep::Complete=>break,
    }}
    assert_eq!(items,vec![(0,""),(1,"a"),(2,"é")]);
    assert_eq!(cursor.position(),wire.len()-1);
}

#[test]
fn canonical_interning_proof_resumes_and_checks_exact_usage(){
    fn varint(out:&mut Vec<u8>,mut value:usize){loop{let mut b=(value&127) as u8;value>>=7;if value!=0{b|=128;}out.push(b);if value==0{break}}}
    fn check(symbols:&[&str],items:&[Result<usize,&str>],expected:bool){
        let mut wire=Vec::new();varint(&mut wire,symbols.len());
        for symbol in symbols{varint(&mut wire,symbol.len());wire.extend_from_slice(symbol.as_bytes());}
        let split=wire.len();wire.push(TAG_LIST);varint(&mut wire,items.len());
        for item in items{match item{
            Ok(index)=>{wire.push(TAG_STR);varint(&mut wire,*index);},
            Err(text)=>{wire.push(TAG_STR_INLINE);varint(&mut wire,text.len());wire.extend_from_slice(text.as_bytes());},
        }}
        let mut proof=BorrowedTextListInterningProof::new(&wire,(0,split),(split,wire.len()),100,100,4096).unwrap();
        let mut result=None;
        for _ in 0..100_000{
            assert_eq!(proof.advance(0).unwrap(),InterningProofStep::Progress{work:0});
            match proof.advance(1){
                Ok(InterningProofStep::Progress{work})=>assert_eq!(work,1),
                Ok(InterningProofStep::Complete)=>{result=Some(true);break;},
                Err(_)=>{result=Some(false);break;}
            }
        }
        assert_eq!(result,Some(expected),"symbols={symbols:?} items={items:?}");
    }
    let long="x".repeat(129);
    let other="y".repeat(129);
    check(&[],&[],true);
    check(&["a"],&[Ok(0)],true);
    check(&["a"],&[],false);
    check(&[&long],&[Ok(0)],false);
    check(&[&long],&[Ok(0),Ok(0)],true);
    check(&[],&[Err(&long)],true);
    check(&[],&[Err(&long),Err(&long)],false);
    check(&[&long],&[Ok(0),Ok(0),Err(&long)],false);
    check(&[],&[Err(&long),Err(&other)],true);
    check(&["a"],&[Ok(1)],false);
}

#[test]
fn canonical_interning_proof_accepts_actual_pack_writer(){
    for values in [
        vec![],
        vec!["a".to_owned(),"b".to_owned(),"a".to_owned()],
        vec!["x".repeat(129),"y".repeat(129)],
        vec!["x".repeat(129),"x".repeat(129),"short".to_owned()],
    ]{
        let spec=RecordSpec::new(None,RecordLayout::Inline,vec![FieldSpec::new(0,"items",Shape::List(Box::new(Shape::Text)))]);
        let record=RecordValue{fields:[(0,FieldValue::List(values.into_iter().map(FieldValue::Text).collect()))].into_iter().collect()};
        let wire=crate::encode_record_body(&spec,&record,&crate::EncodeOptions::default()).unwrap();
        let mut reader=ByteReader::new(&wire);
        let count=reader.read_varint_u64().unwrap();
        for _ in 0..count{let n=reader.read_varint_u64().unwrap() as usize;reader.read_bytes(n).unwrap();}
        let symbol_end=reader.position();
        assert_eq!(reader.read_varint_u64().unwrap(),1);assert_eq!(reader.read_varint_u64().unwrap(),0);
        let mut proof=BorrowedTextListInterningProof::new(&wire,(0,symbol_end),(reader.position(),wire.len()),100,100,4096).unwrap();
        loop{match proof.advance(1).unwrap(){InterningProofStep::Progress{..}=>{},InterningProofStep::Complete=>break}}
    }
}
