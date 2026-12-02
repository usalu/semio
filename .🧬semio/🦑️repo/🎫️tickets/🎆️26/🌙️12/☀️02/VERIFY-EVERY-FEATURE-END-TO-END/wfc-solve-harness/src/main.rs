use std::{collections::BTreeMap, path::PathBuf};
fn main() {
 let base=PathBuf::from("C:/semio/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples");
 let cases=[("🚪️two-room-corridor",wfc::examples::two_room_corridor::snapshot as fn()->wfc::Wfc3dSnapshot),("🧱️wall-roof-facade-strip",wfc::examples::wall_roof_facade_strip::snapshot),("🗼️tower-stack",wfc::examples::tower_stack::snapshot)];
 for (name,make) in cases {
  let snapshot=make();
  let fixture:serde_json::Value=serde_json::from_slice(&std::fs::read(base.join(name).join("🧪️tests/🧫️fixtures/🧩️example/🔣️.json")).unwrap()).unwrap();
  let expected:BTreeMap<String,String>=serde_json::from_value(fixture["assignments"].clone()).unwrap();
  let actual=wfc::inferences::solve_with_job(&snapshot).unwrap().assignments;
  assert_eq!(actual,expected,"{name}");
  assert_eq!(actual.len(),snapshot.slots.len());
  for slot in &snapshot.slots { let tile=&actual[&slot.id]; assert!(snapshot.tiles.iter().any(|t|t.id==*tile)); if let Some(pin)=&slot.pinned_tile_id {assert_eq!(tile,pin);} }
  for edge in &snapshot.edges { let a=&actual[&edge.from_slot_id];let b=&actual[&edge.to_slot_id];let applies=|r:&&_| { let r:&wfc::standards::v1::subsets::any::schema::snapshot::GraphRule=r; ((r.tile_a_id==*a && r.tile_b_id==*b)||(r.tile_a_id==*b && r.tile_b_id==*a)) && r.relation.as_deref().is_none_or(|v|v==edge.relation) };assert!(snapshot.rules.iter().filter(applies).any(|r|r.allowed));assert!(!snapshot.rules.iter().filter(applies).any(|r|!r.allowed)); }
  println!("{name}: {} assignments match fixture and graph rules",actual.len());
 }
}
