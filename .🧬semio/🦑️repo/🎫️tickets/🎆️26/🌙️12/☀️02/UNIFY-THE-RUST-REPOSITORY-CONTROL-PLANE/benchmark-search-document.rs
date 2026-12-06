//! ⏱️ Compare frozen and current search document projection allocations.
use semio_framework_repo_tree::*;
use std::collections::{BTreeMap,BTreeSet};
use std::alloc::{GlobalAlloc,Layout,System};
use std::sync::atomic::{AtomicUsize,Ordering};
#[path = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🌳️tree/🧹️sort-filter-search/🦀️.rs"] mod live;
struct Meter; static CALLS:AtomicUsize=AtomicUsize::new(0); static BYTES:AtomicUsize=AtomicUsize::new(0);
unsafe impl GlobalAlloc for Meter {
 unsafe fn alloc(&self,l:Layout)->*mut u8 {CALLS.fetch_add(1,Ordering::Relaxed);BYTES.fetch_add(l.size(),Ordering::Relaxed);unsafe{System.alloc(l)}}
 unsafe fn dealloc(&self,p:*mut u8,l:Layout){unsafe{System.dealloc(p,l)}}
 unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8 {CALLS.fetch_add(1,Ordering::Relaxed);BYTES.fetch_add(n,Ordering::Relaxed);unsafe{System.realloc(p,l,n)}}
}
#[global_allocator] static ALLOC:Meter=Meter;
fn main(){
 let v:Value=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap().parse().unwrap();
 let map=|key:&str|v[key].as_object().unwrap().iter().map(|(k,v)|(k.clone(),v.clone())).collect();
 let mut node=tree_node(TreeNodeKind::File,"id","name","repo://x");node.sub_kind="sub".into();node.description="description".into();node.status="ready".into();node.contributor="ueli".into();node.data=Some(map("data"));
 let mut child=tree_node(TreeNodeKind::Folder,"f","child","");child.description="child description".into();child.data=Some(map("child"));node.children=Some(vec![tree_node(TreeNodeKind::Category,"skip","excluded",""),child]);
 let expected=v["expected"].as_str().unwrap(); let old=semio_framework_repo_tree::build_search_document_text(&node);let new=live::build_search_document_text(&node);assert_eq!(old,expected);assert_eq!(new,expected);
 for round in 0..6{for which in if round%2==0 {[0,1]} else {[1,0]} {CALLS.store(0,Ordering::Relaxed);BYTES.store(0,Ordering::Relaxed);let start=std::time::Instant::now();for _ in 0..5000{std::hint::black_box(if which==0{semio_framework_repo_tree::build_search_document_text(std::hint::black_box(&node))}else{live::build_search_document_text(std::hint::black_box(&node))});}let ns=start.elapsed().as_nanos();let calls=CALLS.load(Ordering::Relaxed);let bytes=BYTES.load(Ordering::Relaxed);println!("{round} {which} {ns} {calls} {bytes}");}}
}
