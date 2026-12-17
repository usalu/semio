#[path = "model.rs"]
mod model;

#[test]
fn neutral_overlap_cases() {
 for line in include_str!("cases.tsv").lines().skip(1) {
  let c: Vec<_> = line.split('\t').collect();
  assert_eq!(format!("{:?}", model::classify(c[0], c[1], c[2], c[3], c[4])), c[5], "{line}");
 }
}
