#[path = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️cancellation/🧮️census/🦀️.rs"]
mod census;

#[test]
fn ephemeral_work_has_its_own_census() {
 let before = census::typed_operation_unit_census();
 for line in include_str!("ephemeral-census.csv").lines() {
  let (name, count) = line.split_once(',').unwrap();
  let kind = match name { "store" => census::TypedOperationUnitKind::Store, "ephemeral" => census::TypedOperationUnitKind::Ephemeral, "page" => census::TypedOperationUnitKind::Page, _ => panic!("unknown fixture kind") };
  for _ in 0..count.parse::<u64>().unwrap() { census::record_typed_operation_unit(kind); }
 }
 let delta = census::typed_operation_unit_census() - before;
 assert_eq!((delta.units, delta.store, delta.ephemeral, delta.page), (4, 1, 2, 1));
 assert_eq!(delta.retirement + delta.worker + delta.latest_wins + delta.idle, 0);
 assert!(delta.to_string().contains("ephemeral=2"));
}
