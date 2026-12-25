//! 🧪️ The kind roster agrees with the enum.

use super::{Nest2dMutation, KINDS};
use semio_framework_value::ToValue;

#[test]
fn kinds_spell_every_variant() {
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../🔣️.json")).expect("schema parses");
    let variants: Vec<&str> = schema["oneOf"].as_array().expect("union").iter().map(|member| member["required"][0].as_str().expect("variant")).collect();
    let spelled: Vec<String> = KINDS.iter().map(|kind| kind.split('-').map(|word| format!("{}{}", word[..1].to_uppercase(), &word[1..])).collect()).collect();
    assert_eq!(spelled, variants);
    let mutation = Nest2dMutation::UnplacePlacements(crate::mutations::unplace_placements::UnplacePlacements { keys: Vec::new() });
    assert!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&mutation.to_value())).expect("parses").get("UnplacePlacements").is_some());
}
