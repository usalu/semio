use std::{cell::Cell, mem::size_of};
thread_local! { static CLONES: Cell<usize> = const { Cell::new(0) }; }
type ObjRef = u32;
#[allow(dead_code)]
enum PdfObject {
    Ref(ObjRef), Name(String), Text(String), Str(Vec<u8>), Array(Vec<Self>),
    Dict(Vec<PdfDictEntry>), Stream { dict: Vec<PdfDictEntry>, data: Vec<u8> },
}
impl Clone for PdfObject {
    fn clone(&self) -> Self {
        CLONES.with(|count| count.set(count.get() + 1));
        match self {
            Self::Ref(id) => Self::Ref(*id),
            Self::Text(value) => Self::Text(value.clone()),
            _ => panic!("unexpected clone"),
        }
    }
}
struct PdfDictEntry { key: String, value: PdfObject }
struct PdfAdmittedStreamRole(u64);
struct PdfGraphIdentity(u64);
const MAX_AUTHORED_VALUE_NODES: usize = 32;
struct Snapshot { embedded_files: Vec<u64>, admitted_stream_roles: Vec<PdfAdmittedStreamRole> }
struct Cold { snapshot: Snapshot }
struct Lifter { calls: usize }
impl Lifter {
    fn text(&self, _: Option<&PdfObject>) -> Option<String> { Some("a".into()) }
    fn lift_embedded_file(&mut self, _: &str, _: &PdfObject, _: bool) { self.calls += 1; }
}
struct Frame { pair: usize }
struct Cursor { cold: Cold, snapshot: Snapshot, frames: [Frame; 1], frames_len: usize, cold_bytes: usize, lifter: Lifter }
impl Cursor {
    fn snapshot_mut(&mut self) -> &mut Snapshot { &mut self.snapshot }
    fn defer_detail(&mut self, _: Barrier, _: &str) -> ControlledLiftReceipt { quote(Event::Deferred) }
    fn cold_step(&mut self, _: &mut dyn ObjectSource, step: impl FnOnce(&mut Lifter, &mut ())) -> Option<((), ())> {
        step(&mut self.lifter, &mut ());
        Some(((), ()))
    }
    fn merge_roles(&mut self, _: ()) -> bool { true }
    __LISTED_ATTACHMENT__
}
type Node = ();
trait ObjectSource {
    fn inspect(&mut self, target: ObjRef, read: &mut dyn FnMut(Option<&PdfObject>));
    fn names(&self) -> &[PdfObject];
}
struct Source { names: Vec<PdfObject>, stream: PdfObject }
impl ObjectSource for Source {
    fn inspect(&mut self, _: ObjRef, read: &mut dyn FnMut(Option<&PdfObject>)) { read(Some(&self.stream)); }
    fn names(&self) -> &[PdfObject] { &self.names }
}
fn with_array(source: &mut dyn ObjectSource, _: Node, _: &str, read: &mut dyn FnMut(Option<&[PdfObject]>)) { read(Some(source.names())); }
fn authored_value_bytes(value: &PdfObject, _: usize, _: &mut usize) -> Option<usize> {
    match value { PdfObject::Text(text) => Some(text.len()), PdfObject::Ref(_) => Some(0), _ => None }
}
fn table_growth<T>(_: &[T], _: usize) -> usize { 0 }
fn registration_bytes(_: &str) -> usize { 0 }
fn push_grown<T>(items: &mut Vec<T>, item: T) -> bool { items.push(item); true }
#[derive(Clone, Copy)]
struct CosGrant { allocation_bytes: usize, release_bytes: usize }
enum Barrier { Catalog }
enum Event { More, Deferred, NeedsAllocation { bytes: usize }, NeedsRelease { bytes: usize } }
struct ControlledLiftReceipt { event: Result<Event, &'static str>, work: usize, allocated_bytes: usize, released_bytes: usize }
__REACHABILITY__
__GRANTS__
fn main() {
    for values in std::env::args().skip(1).collect::<Vec<_>>().chunks_exact(3) {
        let body: usize = values[0].parse().unwrap();
        let allocation_bytes: usize = values[1].parse().unwrap();
        let state = | | Snapshot { embedded_files: Vec::new(), admitted_stream_roles: Vec::new() };
        let mut cursor = Cursor { cold: Cold { snapshot: state() }, snapshot: state(), frames: [Frame { pair: 0 }], frames_len: 1, cold_bytes: 0, lifter: Lifter { calls: 0 } };
        CLONES.with(|count| count.set(0));
        let names = match values[2].as_str() {
            "pair" => vec![PdfObject::Text("payload".into()), PdfObject::Ref(42)],
            "empty" => Vec::new(),
            "unsupported" => vec![PdfObject::Text("payload".into()), PdfObject::Str(vec![])],
            _ => unreachable!(),
        };
        let mut source = Source { names, stream: PdfObject::Stream { dict: Vec::new(), data: vec![0; body] } };
        let result = cursor.listed_attachment(&mut source, CosGrant { allocation_bytes, release_bytes: 0 }, (), 0, 0);
        let (event, need) = match result.event {
            Ok(Event::More) => ("more", 0), Ok(Event::Deferred) => ("deferred", 0),
            Ok(Event::NeedsAllocation { bytes }) => ("needs", bytes),
            Ok(Event::NeedsRelease { bytes }) => ("release", bytes), Err(_) => ("failure", 0),
        };
        println!("{} {} {} {} {} {} {} {} {}", event, need, result.work, result.allocated_bytes, result.released_bytes, cursor.frames[0].pair, cursor.frames_len, cursor.lifter.calls, CLONES.with(Cell::get));
    }
}