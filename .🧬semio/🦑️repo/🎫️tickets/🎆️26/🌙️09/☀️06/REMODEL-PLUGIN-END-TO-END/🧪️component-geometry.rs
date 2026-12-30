#[path = "../../../../../../../✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🧱️components/🦀️.rs"]
mod components;
fn main() {
 for id in ["authored-window", "authored-door", "authored-timber-wall", "authored-ribbed-plate"] {
  print!("{}", id);
  for [a,b] in components::solids(id).unwrap() { for x in a.iter().chain(b.iter()) {print!(" {}",x);} }
  println!();
 }
}
