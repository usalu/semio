use std::{collections::HashMap, hint::black_box, time::Instant};
#[derive(Clone, Debug, PartialEq)]
struct Kind { id: String, name: String }
fn old(stock: &[Kind], curated: &[(String,u32)]) -> Vec<(String,u32)> {
    let stock = stock.to_vec();
    curated.iter().filter_map(|(id,count)| stock.iter().find(|kind| kind.id == *id).map(|kind| (kind.name.clone(),*count))).collect()
}
fn new(stock: &[Kind], curated: &[(String,u32)]) -> Vec<(String,u32)> {
    let mut index = HashMap::new();
    if !curated.is_empty() { for kind in stock { index.entry(kind.id.as_str()).or_insert(kind); } }
    curated.iter().filter_map(|(id,count)| index.get(id.as_str()).map(|&kind| (kind.name.clone(),*count))).collect()
}
fn main() {
    let mut stock: Vec<_> = (0..10000).map(|i| Kind { id: format!("id{i}"), name: format!("name{i}") }).collect();
    stock.push(Kind { id: "id9999".into(), name: "duplicate".into() });
    let mut curated: Vec<_> = (0..10000).rev().map(|i| (format!("id{i}"), i)).collect();
    curated.insert(1,("missing".into(),9)); curated.push(("id9999".into(),5));
    assert_eq!(old(&stock,&curated), new(&stock,&curated));
    assert_eq!(old(&stock,&[]), new(&stock,&[]));
    for (name,f) in [("old",old as fn(&[Kind],&[(String,u32)])->Vec<(String,u32)>),("new",new)] {
        let t=Instant::now(); for _ in 0..3 { black_box(f(black_box(&stock),black_box(&curated))); }
        println!("{name}: {:?} for 3 runs",t.elapsed());
    }
}
