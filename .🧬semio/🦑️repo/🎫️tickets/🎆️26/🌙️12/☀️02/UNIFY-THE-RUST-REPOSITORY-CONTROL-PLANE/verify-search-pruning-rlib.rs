//! 🔬 Compare Rust fuzzy predicate with independent UTF-8/window oracle.
use semio_framework_repo_tree::*;
use std::collections::{BTreeMap,BTreeSet};
#[path = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🌳️tree/🧹️sort-filter-search/🦀️.rs"]
mod live_search;
use live_search::fuzzy_contains;
fn main() {
 let file=std::env::args().nth(1).expect("oracle path");
 let oracle:Value=std::fs::read_to_string(file).unwrap().parse().unwrap();
 let rows=oracle["rows"].as_array().unwrap();
 for (i,row) in rows.iter().enumerate() {
  let text=row["text"].as_str().unwrap();let term=row["term"].as_str().unwrap();let expected=row["matches"].as_bool().unwrap();
  assert_eq!(fuzzy_contains(text,term),expected,"case {i}: {text:?} {term:?}");
 }
 println!("{} independently derived UTF-8 cases match",rows.len());
}
