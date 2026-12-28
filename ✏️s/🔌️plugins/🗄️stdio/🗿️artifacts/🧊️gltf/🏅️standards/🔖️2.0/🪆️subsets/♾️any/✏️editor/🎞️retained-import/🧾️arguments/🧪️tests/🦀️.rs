//! 🧪️ Command field lookup yields and preserves the original payload.
use super::*;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
#[test]
fn scans_first_occurrences_and_lends_the_original_payload(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("arguments.json")).unwrap();let mut entries=Vec::new();for row in fixture["entries"].as_array().unwrap(){let value=if let Some(text)=row[1].as_str(){DslValue::String(text.to_owned())}else{DslValue::uint(row[1].as_u64().unwrap())};entries.push((row[0].as_str().unwrap().to_owned(),value))}let mut args=DslValue::Object(entries);let pointer=args.get("payload").and_then(DslValue::as_str).unwrap().as_ptr();let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut cursor=Arguments::default();
 caller.work_turn(grant,0,|cx|{assert!(!cursor.scan(&args,cx)?);Ok(())}).unwrap();assert!(!cursor.ready());
 for _ in 0..1000{if cursor.ready(){break}caller.work_turn(grant,256,|cx|{cursor.scan(&args,cx)?;Ok(())}).unwrap()}assert!(cursor.ready());assert_eq!(cursor.counts(&args).unwrap(),(1,2));assert_eq!(cursor.text(&args,Field::Name),fixture["expected"]["name"].as_str());assert_eq!(cursor.text(&args,Field::Sequence),fixture["expected"]["sequence"].as_str());assert_eq!(cursor.payload_mut(&mut args).unwrap().as_ptr(),pointer);caller.retire_owned(args,grant);caller.finish();
}
#[test]
fn rejects_invalid_counts_before_any_payload_withdrawal(){let mut args=DslValue::object([("index".into(),DslValue::uint(2)),("total".into(),DslValue::uint(2)),("payload".into(),DslValue::String("data:,".into()))]);let pointer=args.get("payload").unwrap().as_str().unwrap().as_ptr();let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut cursor=Arguments::default();for _ in 0..100{if cursor.ready(){break}caller.work_turn(grant,512,|cx|{cursor.scan(&args,cx)?;Ok(())}).unwrap()}assert!(cursor.counts(&args).is_err());assert_eq!(cursor.payload_mut(&mut args).unwrap().as_ptr(),pointer);caller.retire_owned(args,grant);caller.finish();}
