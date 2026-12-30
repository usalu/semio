use std::{cell::Cell, collections::HashMap, ops::Deref, path::Path};
thread_local! { static PAYLOAD_CLONES: Cell<usize> = const { Cell::new(0) }; }
struct TrackedBytes(Vec<u8>);
impl TrackedBytes {
    fn clone(&self) -> Vec<u8> {
        PAYLOAD_CLONES.with(|count| count.set(count.get() + 1));
        self.0.clone()
    }
}
impl Deref for TrackedBytes { type Target = [u8]; fn deref(&self) -> &[u8] { &self.0 } }
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Category { EmbeddedFile }
struct File {
    id: String, data: TrackedBytes, file_name: String, description: Option<String>,
    mime_type: Option<String>, relationship: Option<String>,
    creation_date: Option<String>, modification_date: Option<String>,
}
struct Snapshot { embedded_files: Vec<File> }
struct Lowering<'a> {
    snapshot: &'a Snapshot, refs: HashMap<(Category,String), usize>, graph: Vec<PdfObject>,
}
impl Lowering<'_> {
    fn add(&mut self, value: PdfObject) -> usize { self.graph.push(value); self.graph.len()-1 }
    fn set(&mut self, reference: usize, value: PdfObject) { self.graph[reference] = value; }
    __LOWER__
}
use standards::v1_7::subsets::base::schema::snapshot::PdfStreamFilter;
pub struct PdfDictEntry { key: String, value: PdfObject }
pub enum PdfObject {
    Null, Int(i64), Str(Vec<u8>), Name(String), Ref(usize), Dict(Vec<PdfDictEntry>),
    Stream { dict: Vec<PdfDictEntry>, data: Vec<u8>, filters: Vec<PdfStreamFilter> },
}
impl PdfObject {
    fn name(name: impl AsRef<str>) -> Self { Self::Name(name.as_ref().to_owned()) }
    fn entry(&self, key: &str) -> &Self {
        let dict = match self { Self::Stream { dict, .. } | Self::Dict(dict) => dict, _ => panic!("missing dictionary") };
        &dict.iter().find(|value| value.key == key).unwrap().value
    }
}
fn entry(key: &str, value: PdfObject) -> PdfDictEntry { PdfDictEntry { key: key.to_owned(), value } }
fn push_opt(entries: &mut Vec<PdfDictEntry>, key: &str, value: Option<PdfObject>) { if let Some(value) = value { entries.push(entry(key, value)); } }
fn encode_text_string(text: &str) -> Vec<u8> { text.as_bytes().to_vec() }
mod standards { pub mod v1_7 { pub mod subsets { pub mod base {
    pub mod io { pub mod text { pub mod snapshot { pub mod date { pub fn print_pdf_date(date: &str) -> String { date.to_owned() } } } } }
    pub mod schema { pub mod snapshot {
        pub enum PdfStreamFilter { Flate { predictor: Option<()> } }
        pub fn stream_bytes(data: &[u8]) -> Vec<u8> { data.to_vec() }
    } }
} } } }
__STREAM_HELPERS__
fn main() {
    let output = std::env::args().nth(1).unwrap();
    for size in std::env::args().skip(2).map(|arg| arg.parse::<usize>().unwrap()) {
        PAYLOAD_CLONES.with(|count| count.set(0));
        let snapshot = Snapshot { embedded_files: vec![File {
            id: "a".into(), file_name: "sample.bin".into(),
            data: TrackedBytes((0..size).map(|index| (index * 31 + 17) as u8).collect()),
            description: Some("document".into()), mime_type: Some("application/octet-stream".into()),
            relationship: Some("Data".into()), creation_date: Some("D:20260101".into()),
            modification_date: Some("D:20261228".into()),
        }] };
        let mut lowering = Lowering {
            snapshot: &snapshot, refs: [((Category::EmbeddedFile,"a".into()),0)].into(),
            graph: vec![PdfObject::Null],
        };
        lowering.lower_embedded_files();
        let [file, stream] = lowering.graph.as_slice() else { panic!("file and stream expected"); };
        assert!(matches!(file.entry("EF").entry("F"), PdfObject::Ref(1)));
        assert!(matches!(file.entry("EF").entry("UF"), PdfObject::Ref(1)));
        assert!(matches!(file.entry("UF"), PdfObject::Str(name) if name==b"sample.bin"));
        assert!(matches!(file.entry("Desc"), PdfObject::Str(name) if name==b"document"));
        assert!(matches!(file.entry("AFRelationship"), PdfObject::Name(name) if name=="Data"));
        assert!(matches!(stream.entry("Type"), PdfObject::Name(name) if name=="EmbeddedFile"));
        assert!(matches!(stream.entry("Subtype"), PdfObject::Name(name) if name=="application/octet-stream"));
        assert!(matches!(stream.entry("Params").entry("Size"), PdfObject::Int(len) if *len==size as i64));
        assert!(matches!(stream.entry("Params").entry("CreationDate"), PdfObject::Str(date) if date==b"D:20260101"));
        assert!(matches!(stream.entry("Params").entry("ModDate"), PdfObject::Str(date) if date==b"D:20261228"));
        let PdfObject::Stream { data, filters, .. } = stream else { panic!("stream expected"); };
        assert!(matches!(filters.as_slice(), [PdfStreamFilter::Flate { predictor: None }]));
        std::fs::write(Path::new(&output).join(size.to_string()+".bin"), data).unwrap();
        println!("{} {}", size, PAYLOAD_CLONES.with(Cell::get));
    }
}
