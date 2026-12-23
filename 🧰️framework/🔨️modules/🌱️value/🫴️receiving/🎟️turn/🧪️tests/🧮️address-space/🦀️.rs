//! 🧮️ A turn's capacity is bounded by the address space of its target, whatever the host's own pointer width.
use semio_framework_value_receiving::turn::maximum_in;
#[test]
fn turn_capacity_is_cut_to_the_address_space_and_refusals_carry_their_numbers(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
 let number=|value:&serde_json::Value|usize::try_from(value.as_u64().unwrap()).unwrap();
 for row in fixture["boundedSpaces"].as_array().unwrap(){
  let id=row["id"].as_str().unwrap();
  let actual=maximum_in(number(&row["spaceBytes"]),number(&row["ownedBytes"]),number(&row["turnCapacityBytes"]),row["wholeMaximumBytes"].as_u64().map(|maximum|maximum as usize));
  match row["expected"]["refusalNames"].as_array(){
   Some(names)=>{let refusal=actual.expect_err(id).to_string();for name in names{assert!(refusal.contains(name.as_str().unwrap()),"{id}: {refusal}")}}
   None=>assert_eq!(actual.unwrap(),number(&row["expected"]["maximumBytes"]),"{id}"),
  }
 }
}
