//! 🧪️ Pair identity admission matches the independent Python oracle case by case.
use semio_os_store_codec_registry::native_snapshot::OriginalPairIdentity;
fn identity<'a>(value:&'a serde_json::Value)->OriginalPairIdentity<'a>{let text=|key:&str|value[key].as_str().unwrap();OriginalPairIdentity{document:text("document"),schema:text("schema"),kind:text("kind"),standard:text("standard"),subset:text("subset")}}
#[test]
fn identity_admission_equals_the_oracle_fixture(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧪️fixtures/🔣️.json")).unwrap();
 let committed:serde_json::Value=serde_json::from_str(include_str!("🔣️identity.json")).unwrap();
 for key in ["document","schema","kind","standard","subset"]{assert_eq!(fixture["base"][key],committed[key],"fixture base drifted from 🔣️identity.json at {key}");}
 let cases=fixture["cases"].as_array().unwrap();assert!(cases.len()>=7);
 for case in cases{
  let expected=identity(&case["expected"]);let received=&case["received"];
  assert_eq!(expected.admits(received["document"].as_str().unwrap(),received["schema"].as_str().unwrap()),case["admits"].as_bool().unwrap(),"case {}",case["name"]);
 }
 assert!(cases.iter().any(|case|case["admits"]==true)&&cases.iter().any(|case|case["admits"]==false));
}
