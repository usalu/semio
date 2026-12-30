use std::cell::Cell;
use std::collections::BTreeMap;

thread_local! {
    static MATERIALIZATIONS: Cell<usize> = const { Cell::new(0) };
    static STREAM_CLONES: Cell<usize> = const { Cell::new(0) };
}

#[derive(Debug)]
struct Data(Vec<u8>);
impl Clone for Data {
    fn clone(&self) -> Self {
        STREAM_CLONES.set(STREAM_CLONES.get() + 1);
        Self(self.0.clone())
    }
}
impl Data {
    fn to_vec_owner(&self) -> Vec<u8> {
        MATERIALIZATIONS.set(MATERIALIZATIONS.get() + 1);
        self.0.clone()
    }
}

type PdfDictEntry = (String, PdfObject);
#[derive(Clone, Debug)]
enum PdfObject {
    Dict(Vec<PdfDictEntry>),
    Stream { dict: Vec<PdfDictEntry>, data: Data },
    Reference(u32),
    Text(String),
}
impl PdfObject {
    fn as_dict(&self) -> Option<&[PdfDictEntry]> {
        match self { Self::Dict(entries) => Some(entries), _ => None }
    }
    fn dict_get(&self, key: &str) -> Option<&PdfObject> { dict_get(self.as_dict()?, key) }
    fn as_ref(&self) -> Option<u32> {
        match self { Self::Reference(reference) => Some(*reference), _ => None }
    }
}
fn dict_get<'a>(dict: &'a [PdfDictEntry], key: &str) -> Option<&'a PdfObject> {
    dict.iter().find(|entry| entry.0 == key).map(|entry| &entry.1)
}
fn dict_name<'a>(dict: &'a [PdfDictEntry], key: &str) -> Option<&'a str> {
    match dict_get(dict, key)? { PdfObject::Text(value) => Some(value), _ => None }
}
fn entry(key: &str, value: PdfObject) -> PdfDictEntry { (key.into(), value) }
fn text(value: &str) -> PdfObject { PdfObject::Text(value.into()) }

enum PdfStreamRoleValue { AttachmentBytes { bytes: Vec<u8> } }
#[derive(Default)]
struct Source { objects: BTreeMap<u32, PdfObject>, roles: Vec<PdfStreamRoleValue> }
impl Source {
    fn deref(&mut self, value: &PdfObject) -> PdfObject {
        value.as_ref().and_then(|reference| self.objects.get(&reference)).unwrap_or(value).clone()
    }
    fn inspect(&mut self, reference: u32, read: &mut dyn FnMut(Option<&PdfObject>)) {
        read(self.objects.get(&reference));
    }
    fn record_role(&mut self, _: &PdfObject, role: PdfStreamRoleValue) { self.roles.push(role); }
}

struct PdfEmbeddedFile {
    id: String,
    file_name: String,
    description: Option<String>,
    mime_type: Option<String>,
    data: Vec<u8>,
    creation_date: Option<String>,
    modification_date: Option<String>,
    relationship: Option<String>,
    listed: bool,
}
#[derive(Default)]
struct Snapshot { embedded_files: Vec<PdfEmbeddedFile> }
enum Category { EmbeddedFile }
#[derive(Default)]
struct Lifter { source: Source, snapshot: Snapshot }
impl Lifter {
    fn text(&mut self, object: Option<&PdfObject>) -> Option<String> {
        match self.source.deref(object?) { PdfObject::Text(value) => Some(value), _ => None }
    }
    fn date(&mut self, object: Option<&PdfObject>) -> Option<String> { self.text(object) }
    fn claim_id(&mut self, _: Category, name: &str, id: Option<u32>) -> (String, bool) {
        let id = id.map_or_else(|| name.into(), |number| number.to_string());
        let fresh = self.snapshot.embedded_files.iter().all(|file| file.id != id);
        (id, fresh)
    }
    __LIFT_SOURCE__
}

fn check(size: usize, direct: bool, missing: bool) {
    MATERIALIZATIONS.set(0);
    STREAM_CLONES.set(0);
    let bytes = (0..size).map(|index| (index * 71 % 251) as u8).collect::<Vec<_>>();
    let stream = PdfObject::Stream {
        dict: vec![entry("Subtype", text("application/octet-stream")), entry("Params", PdfObject::Reference(9))],
        data: Data(bytes.clone()),
    };
    let mut lifter = Lifter::default();
    lifter.source.objects.insert(9, PdfObject::Dict(vec![entry("CreationDate", text("D:20260101")), entry("ModDate", text("D:20260102"))]));
    let selected = if direct { stream } else {
        if !missing { lifter.source.objects.insert(7, stream); }
        PdfObject::Reference(7)
    };
    let spec = PdfObject::Dict(vec![entry("UF", text("sample.bin")), entry("Desc", text("information")),
        entry("AFRelationship", text("Source")), entry("EF", PdfObject::Dict(vec![entry("UF", selected)]))]);
    let first = lifter.lift_embedded_file("asset", &spec, false);
    if missing {
        assert!(first.is_none());
        assert_eq!(MATERIALIZATIONS.get(), 0);
        assert!(lifter.source.roles.is_empty());
        return;
    }
    assert!(first.is_some());
    let file = &lifter.snapshot.embedded_files[0];
    assert_eq!(file.file_name, "sample.bin");
    assert_eq!(file.description.as_deref(), Some("information"));
    assert_eq!(file.mime_type.as_deref(), Some("application/octet-stream"));
    assert_eq!(file.creation_date.as_deref(), Some("D:20260101"));
    assert_eq!(file.modification_date.as_deref(), Some("D:20260102"));
    assert_eq!(file.relationship.as_deref(), Some("Source"));
    assert_eq!(file.data, bytes);
    assert!(!file.listed);
    let PdfStreamRoleValue::AttachmentBytes { bytes: role } = &lifter.source.roles[0];
    assert_eq!(role, &bytes);
    assert_eq!(MATERIALIZATIONS.get(), 1, "one paged materialization");
    if !direct { assert_eq!(STREAM_CLONES.get(), 0, "indirect stream borrowed"); }
    assert_eq!(lifter.lift_embedded_file("asset", &spec, true), first);
    assert!(lifter.snapshot.embedded_files[0].listed);
    assert_eq!(lifter.source.roles.len(), 1);
    assert_eq!(MATERIALIZATIONS.get(), 1);
}

fn main() {
    check(32, false, false);
    check(786469, false, false);
    check(0, false, false);
    check(32, true, false);
    check(32, false, true);
}
