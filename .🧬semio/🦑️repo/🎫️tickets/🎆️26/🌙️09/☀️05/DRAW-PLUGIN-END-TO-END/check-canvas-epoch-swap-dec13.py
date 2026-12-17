"""🪪 Test replacement ABA against private stage and a unique epoch model."""
from pathlib import Path
from zipfile import ZipFile
from hashlib import sha256
import subprocess,sys
p=Path(__file__).resolve().parent
archive=p/"🗑️generated/wgpu-canvas-private-spec-dec13.zip"
assert sha256(archive.read_bytes()).hexdigest()=="fa12478b77912ae6845cb31bdc8a3ecb246bd34f5cf91e7d10b6cdd59836dd17"
with ZipFile(archive) as z:
 source=z.read(next(n for n in z.namelist() if n.endswith("🧩️node-model/🦀️.rs"))).decode()
 start=source.index("    pub fn spec(&self) -> &WidgetSpec")
 end=source.index("    pub const fn component_generation(",start)
 methods=source[start:end]
 assert "content_revision: 0" in source
 atomic=methods.replace("self.content_revision.checked_add(1).ok_or(())?", "mint()?")
 assert atomic.count("mint()?")==2
rust="""use std::sync::atomic::{AtomicU64, Ordering};
#[derive(PartialEq,Debug)] struct WidgetSpec(&'static str);
mod old { use super::*; pub struct Node {spec:WidgetSpec,content_revision:u64} impl Node {
 pub fn new(s:WidgetSpec)->Self{Self{spec:s,content_revision:0}}
"""+methods+"""} }
mod unique { use super::*; static NEXT:AtomicU64=AtomicU64::new(1);
 fn mint_from(x:&AtomicU64)->Result<u64,()>{x.fetch_update(Ordering::Relaxed,Ordering::Relaxed,|n|n.checked_add(1)).map_err(|_|())}
 fn mint()->Result<u64,()>{mint_from(&NEXT)}
 pub struct Node {spec:WidgetSpec,content_revision:u64} impl Node {
 pub fn new(s:WidgetSpec)->Self{Self{spec:s,content_revision:mint().unwrap()}}
"""+atomic+"""} pub fn exhausted()->bool{let a=AtomicU64::new(u64::MAX);mint_from(&a).is_err()&&a.load(Ordering::Relaxed)==u64::MAX} }
#[test] fn stage_replacement_reuses_zero_witness(){let mut slot=old::Node::new(WidgetSpec("old"));let witness=slot.content_revision();slot=old::Node::new(WidgetSpec("new"));assert_eq!(witness,slot.content_revision());assert_eq!(slot.spec().0,"new");}
#[test] fn unique_replacement_swap_mutation_and_exhaustion(){let mut a=unique::Node::new(WidgetSpec("old"));let mut b=unique::Node::new(WidgetSpec("new"));let claim=a.content_revision();std::mem::swap(&mut a,&mut b);assert_ne!(claim,a.content_revision());b.spec_mut_versioned().unwrap().0="bad";std::mem::swap(&mut a,&mut b);assert_ne!(claim,a.content_revision());assert!(unique::exhausted());}
#[test] fn simultaneous_epochs_do_not_repeat(){let threads:Vec<_>=(0..4).map(|_|std::thread::spawn(||(0..10000).map(|_|unique::Node::new(WidgetSpec("x")).content_revision()).collect::<Vec<_>>())).collect();let mut all=threads.into_iter().flat_map(|t|t.join().unwrap()).collect::<Vec<_>>();all.sort_unstable();assert!(all[0]>0);assert!(all.windows(2).all(|p|p[0]!=p[1]));}
"""
binary=p/"🗑️generated/private-epoch-model"
try:
 subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","--test","-","-o",str(binary)],input=rust,text=True,check=True)
 subprocess.run([str(binary.resolve()),"--nocapture"],check=True)
finally: binary.unlink(missing_ok=True)
