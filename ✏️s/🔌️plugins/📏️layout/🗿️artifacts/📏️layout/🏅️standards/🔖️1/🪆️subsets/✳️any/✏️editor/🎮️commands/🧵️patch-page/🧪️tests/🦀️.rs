//! 🧪️ `patchPage` no longer removes a page Drawing (the `clearPageDrawing` command does); child artboards require qualified commands.
use super::*;
#[test]fn patch_page_leaves_page_drawings_to_their_own_commands(){
 let fixture:serde_json::Value=serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../🎮️commands/🧵️patch-page/🧪️tests/🔣️.json")).unwrap();let transport:serde_json::Value=serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../🧬️schema/🧬️mutations/🖊️set-page-background-drawing/🧪️tests/🔣️transport.json")).unwrap();let member:semio_s_artifact_layout_layout_model::LayoutDrawingMember=semio_framework_pack_json::from_json_str(&transport["cases"][0]["input"]["SetPageBackgroundDrawing"]["drawing"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
 let mut doc=semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();doc.background_drawing=Some(member.clone());doc.pages[0].background_drawing=Some(member);let original=doc.clone();
 for field in fixture["removedFields"].as_array().unwrap().iter().chain(fixture["qualifiedChildCommands"].as_array().unwrap()).chain(fixture["unavailableCapabilities"].as_array().unwrap()){assert!(page_field_mutation(&doc,&doc.pages[0],field.as_str().unwrap(),"300").is_none());assert_eq!(doc,original)}
}
