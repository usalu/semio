//! ⏱️ One run of the producer with a counting allocator: step table after assemble and after seal, and the heap each kind of the held projects takes.

use semio_framework_repo_graph_native_stage::probe;
use semio_framework_repo_graph_producer::{prepare, seal_native, Options};
use serde_json::Value;
use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::{BTreeMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;
use std::sync::atomic::Ordering;

struct Counting;

fn moved(by: isize) {
    let live = probe::LIVE.fetch_add(by, Ordering::Relaxed) + by;
    if by > 0 { probe::PEAK.fetch_max(live, Ordering::Relaxed); }
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 { let at = unsafe { System.alloc(layout) }; if !at.is_null() { moved(layout.size() as isize); } at }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 { let at = unsafe { System.alloc_zeroed(layout) }; if !at.is_null() { moved(layout.size() as isize); } at }
    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) { unsafe { System.dealloc(at, layout) }; moved(-(layout.size() as isize)); }
    unsafe fn realloc(&self, at: *mut u8, layout: Layout, size: usize) -> *mut u8 { let new = unsafe { System.realloc(at, layout, size) }; if !new.is_null() { moved(size as isize - layout.size() as isize); } new }
}

#[global_allocator]
static HEAP: Counting = Counting;

/// 🧮️ One kind of value over all projects: its heap, its serialized bytes and how much of that is the same text again.
#[derive(Default)]
struct Kind { values: u64, heap: isize, bytes: u64, distinct: u64, seen: HashSet<u64> }

impl Kind {
    fn add(&mut self, value: &Value) {
        let before = probe::LIVE.load(Ordering::Relaxed);
        let copy = value.clone();
        self.heap += probe::LIVE.load(Ordering::Relaxed) - before;
        drop(copy);
        let text = serde_json::to_string(value).unwrap_or_default();
        self.values += 1;
        self.bytes += text.len() as u64;
        let mut hasher = DefaultHasher::new();
        text.hash(&mut hasher);
        if self.seen.insert(hasher.finish()) { self.distinct += text.len() as u64; }
    }
}

fn count(kinds: &mut BTreeMap<String, Kind>, name: impl Into<String>, value: &Value) { kinds.entry(name.into()).or_default().add(value); }

fn main() {
    let mut arguments = std::env::args().skip(1);
    let root = PathBuf::from(arguments.next().expect("workspace root"));
    let scratch = PathBuf::from(arguments.next().expect("scratch folder"));
    let threads: usize = arguments.next().expect("threads").parse().expect("threads");
    let dump = arguments.next().map(PathBuf::from);
    let options = Options { output: Some(scratch.clone()), closure_root: Some(scratch), cache: false, threads, ..Options::default() };
    let say = |line: &str| eprintln!("{line}");
    let prepared = prepare(&root, &options, &|| false, &say).expect("prepared");
    probe::print("prepared");
    let peak = probe::PEAK.load(Ordering::Relaxed);
    let mut kinds: BTreeMap<String, Kind> = BTreeMap::new();
    for owner in &prepared.sealing.owners {
        count(&mut kinds, "owner.node", &owner.node);
        for (key, value) in owner.project.as_object().into_iter().flatten() { count(&mut kinds, format!("project.{key}"), value); }
        for target in owner.project["targets"].as_object().into_iter().flatten().map(|(_, target)| target) {
            for (key, value) in target.as_object().into_iter().flatten() { count(&mut kinds, format!("target.{key}"), value); }
            for input in target["inputs"].as_array().into_iter().flatten() { count(&mut kinds, "target.inputs.entry", input); }
        }
        for (_, group) in owner.project["namedInputs"].as_object().into_iter().flatten() {
            count(&mut kinds, "namedInputs.group", group);
            for input in group.as_array().into_iter().flatten() { count(&mut kinds, "namedInputs.entry", input); }
        }
        for (_, recipe) in owner.project["closureRecipes"].as_object().into_iter().flatten() { count(&mut kinds, "closureRecipes.recipe", recipe); }
        for edge in &owner.edges { count(&mut kinds, "owner.edge", edge); }
    }
    count(&mut kinds, "graph", &prepared.graph);
    for (name, kind) in &kinds { println!("kind {name:<28} values={:<8} heapMiB={:<9.1} textMiB={:<9.1} distinctTextMiB={:.1}", kind.values, kind.heap as f64 / 1_048_576.0, kind.bytes as f64 / 1_048_576.0, kind.distinct as f64 / 1_048_576.0); }
    drop(kinds);
    probe::PEAK.store(probe::LIVE.load(Ordering::Relaxed), Ordering::Relaxed);
    let report = seal_native(prepared, &root, &options, &|| false, &say).expect("sealed");
    probe::print("sealed");
    println!("heapPeakMiB prepare={:.0} seal={:.0}", peak as f64 / 1_048_576.0, probe::PEAK.load(Ordering::Relaxed) as f64 / 1_048_576.0);
    println!("generation={} projects={} targets={} edges={} read={} ms={} phases={:?}", report.generation, report.projects, report.targets, report.edges, report.read, report.milliseconds, report.phases);
    if let Some(path) = dump { std::fs::write(path, serde_json::to_vec(&report.graph).unwrap()).unwrap(); }
}
