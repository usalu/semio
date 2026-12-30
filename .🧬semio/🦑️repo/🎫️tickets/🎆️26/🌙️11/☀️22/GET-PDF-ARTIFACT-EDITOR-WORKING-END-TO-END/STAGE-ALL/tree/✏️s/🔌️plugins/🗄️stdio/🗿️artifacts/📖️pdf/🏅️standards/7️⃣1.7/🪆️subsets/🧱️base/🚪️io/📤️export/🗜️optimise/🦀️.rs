//! 🗜️ A smaller copy of a document without loss: a full rewrite that drops unreachable objects, deflates uncompressed streams, merges
//! byte-identical streams and writes object streams with a cross-reference stream. Paced by [`Optimisation::step`]; the document is only read.

use super::*;
use crate::standards::v1_7::subsets::base::io::import::original_custody::{self, GraphDigest};
use crate::standards::v1_7::subsets::base::modules::encryption::custody::original_security;
use crate::standards::v1_7::subsets::base::modules::filters::flate_encode;
use crate::standards::v1_7::subsets::base::modules::lexer::object_bytes;
use crate::standards::v1_7::subsets::base::modules::writer::{derive_document_id, hoisted_globals, materialize_streams};
use crate::standards::v1_7::subsets::base::schema::snapshot::signature::{self, SignatureEntry, SignatureStep};

const STEP_BYTES: usize = 256 * 1024;
const OBJECT_BYTES: usize = 512;

/// 📦️ The finished copy, the size it is compared with and whether the original carries signatures the copy no longer has.
#[derive(Debug)]
pub struct Optimised {
    pub bytes: Vec<u8>,
    pub before: usize,
    pub signed: bool,
}

impl Optimised {
    /// ⚖️ Whether delivering the copy gains anything.
    pub fn smaller(&self) -> bool { self.bytes.len() < self.before }
}

struct Graph {
    version: String,
    objects: BTreeMap<u32, PdfIndirectObject>,
    trailer: DocumentTrailer,
    write: WriteOptions,
}

struct Writing {
    writer: PdfWriter,
    out: Vec<u8>,
    next: u32,
}

impl Writing {
    fn begin(graph: &Graph, options: &WriteOptions) -> PResult<Self> {
        let id = graph.trailer.id.as_ref().map(|id| id[0].as_slice()).unwrap_or(&[]);
        let (writer, out) = PdfWriter::begin(&graph.version, options, id)?;
        Ok(Self { writer, out, next: 0 })
    }

    fn step(&mut self, graph: &Graph) -> PResult<bool> {
        let mut spent = 0;
        for (&number, object) in graph.objects.range(self.next..) {
            if spent >= STEP_BYTES { return Ok(false); }
            let bytes = self.writer.object(object)?;
            spent += bytes.len().max(OBJECT_BYTES);
            self.out.extend_from_slice(&bytes);
            self.next = number + 1;
        }
        Ok(true)
    }

    fn finish(mut self, graph: &Graph) -> PResult<Vec<u8>> {
        let tail = self.writer.finish(&graph.trailer)?;
        self.out.extend_from_slice(&tail);
        Ok(self.out)
    }
}

enum Phase {
    Identify(GraphDigest),
    Prepare(Option<usize>),
    Measure(Graph, Writing),
    Mark(Graph, Vec<u32>, HashSet<u32>),
    Compress(Graph, u32),
    Merge(Graph, u32, HashMap<[u8; 32], Vec<u32>>, HashMap<u32, ObjRef>),
    Write(Graph, Writing),
    Done,
}

/// 🧵️ One optimisation in bounded steps; dropping it at any step cancels it.
pub struct Optimisation {
    phase: Phase,
    before: usize,
    signed: bool,
}

impl Optimisation {
    /// 🌱️ Refuses a protected document whose security this device cannot write again, before any work.
    pub fn new(snapshot: &PdfSnapshot) -> PResult<Self> {
        if let Some(parameters) = &snapshot.encryption {
            original_security(parameters)?;
        }
        let signed = signature::inspect(&snapshot.objects).is_some();
        Ok(Self { phase: Phase::Identify(GraphDigest::default()), before: 0, signed })
    }

    /// 🏷️ The stage the next step works in.
    pub fn stage(&self) -> &'static str {
        match self.phase {
            Phase::Identify(_) | Phase::Prepare(_) => "optimise-read",
            Phase::Measure(..) => "optimise-measure",
            Phase::Mark(..) => "optimise-drop-unused",
            Phase::Compress(..) => "optimise-compress",
            Phase::Merge(..) => "optimise-merge",
            Phase::Write(..) | Phase::Done => "optimise-write",
        }
    }

    /// 👣️ Advances about one budget of bytes; `Some` once the copy is written.
    pub fn step(&mut self, snapshot: &PdfSnapshot) -> PResult<Option<Optimised>> {
        self.phase = match std::mem::replace(&mut self.phase, Phase::Done) {
            Phase::Identify(mut digest) => {
                let count = snapshot.objects.len();
                digest.advance(count, |index| snapshot.objects.get(index), STEP_BYTES);
                if digest.done(count) {
                    let held = (count > 0).then(|| original_custody::latest(&digest.finish(count))).flatten();
                    Phase::Prepare(held.map(|held| held.file.len()))
                } else {
                    Phase::Identify(digest)
                }
            }
            Phase::Prepare(held) => self.prepare(snapshot, held)?,
            Phase::Measure(graph, mut writing) => {
                if writing.step(&graph)? {
                    self.before = writing.finish(&graph)?.len();
                    self.strip(graph)
                } else {
                    Phase::Measure(graph, writing)
                }
            }
            Phase::Mark(mut graph, mut queue, mut reached) => {
                let mut spent = 0;
                while spent < STEP_BYTES {
                    let Some(number) = queue.pop() else { break };
                    spent += OBJECT_BYTES;
                    if !reached.insert(number) { continue; }
                    let Some(object) = graph.objects.get(&number) else { continue };
                    referenced(&object.value, &["Length"], &mut queue);
                }
                if queue.is_empty() {
                    graph.objects.retain(|number, _| reached.contains(number));
                    Phase::Compress(graph, 0)
                } else {
                    Phase::Mark(graph, queue, reached)
                }
            }
            Phase::Compress(mut graph, from) => {
                let mut spent = 0;
                let mut next = None;
                for (&number, object) in graph.objects.range_mut(from..) {
                    if spent >= STEP_BYTES {
                        next = Some(number);
                        break;
                    }
                    spent += OBJECT_BYTES + deflate(&mut object.value);
                }
                match next {
                    Some(number) => Phase::Compress(graph, number),
                    None => Phase::Merge(graph, 0, HashMap::new(), HashMap::new()),
                }
            }
            Phase::Merge(mut graph, from, mut seen, mut merged) => {
                let mut spent = 0;
                let mut next = None;
                for (&number, object) in graph.objects.range(from..) {
                    if spent >= STEP_BYTES {
                        next = Some(number);
                        break;
                    }
                    spent += OBJECT_BYTES;
                    let PdfObject::Stream { data, .. } = &object.value else { continue };
                    spent += data.len();
                    let mut hash = semio_framework_hash::Sha256::new();
                    hash.update(&object_bytes(&object.value));
                    let alike = seen.entry(hash.finalize()).or_default();
                    match alike.iter().copied().find(|first| graph.objects.get(first).is_some_and(|first| first.value == object.value)) {
                        Some(first) => {
                            merged.insert(number, graph.objects[&first].id);
                        }
                        None => alike.push(number),
                    }
                }
                match next {
                    Some(number) => Phase::Merge(graph, number, seen, merged),
                    None if merged.is_empty() => {
                        let writing = Writing::begin(&graph, &graph.write)?;
                        Phase::Write(graph, writing)
                    }
                    None => {
                        graph.objects.retain(|number, _| !merged.contains_key(number));
                        for object in graph.objects.values_mut() {
                            redirect(&mut object.value, &merged);
                        }
                        for entry in &mut graph.trailer.extra {
                            redirect(&mut entry.value, &merged);
                        }
                        Phase::Merge(graph, 0, HashMap::new(), HashMap::new())
                    }
                }
            }
            Phase::Write(graph, mut writing) => {
                if writing.step(&graph)? {
                    return Ok(Some(Optimised { bytes: writing.finish(&graph)?, before: self.before, signed: self.signed }));
                }
                Phase::Write(graph, writing)
            }
            Phase::Done => return Err(PdfEngineError::Unsupported("the optimised copy was already delivered".into())),
        };
        Ok(None)
    }

    fn prepare(&mut self, snapshot: &PdfSnapshot, held: Option<usize>) -> PResult<Phase> {
        let prepared = PreparedPdfGraph::from_snapshot(snapshot, &EncodeOptions::default())?;
        let unchanged = matches!(prepared.objects, Cow::Borrowed(_));
        let PreparedPdfGraph { version, objects, mut trailer, mut write } = prepared;
        if trailer.id.is_none() && write.encryption.is_some() {
            trailer.id = Some(derive_document_id(&objects));
        }
        let objects = hoisted_globals(&objects).unwrap_or_else(|| objects.into_owned());
        let version = if version.as_str() < "1.5" && !archival_first_part(snapshot) { "1.5".to_string() } else { version };
        write.xref_stream = !archival_first_part(snapshot);
        let graph = Graph { version, objects: objects.into_iter().map(|object| (object.id.num, object)).collect(), trailer, write };
        Ok(match held.filter(|_| unchanged) {
            Some(length) => {
                self.before = length;
                self.strip(graph)
            }
            None => {
                let plain = WriteOptions { xref_stream: false, encryption: graph.write.encryption.clone() };
                let writing = Writing::begin(&graph, &plain)?;
                Phase::Measure(graph, writing)
            }
        })
    }

    fn strip(&self, mut graph: Graph) -> Phase {
        if self.signed {
            let roster: Vec<PdfIndirectObject> = graph.objects.values().cloned().collect();
            for entry in signature::unsigned_entries(&roster) {
                remove_entry(&mut graph.objects, &entry);
            }
        }
        let mut queue = vec![graph.trailer.root.num];
        queue.extend(graph.trailer.info.map(|info| info.num));
        for entry in &graph.trailer.extra {
            referenced(&entry.value, &[], &mut queue);
        }
        Phase::Mark(graph, queue, HashSet::new())
    }
}

/// 🗜️ The whole optimisation in one go.
pub fn optimise_pdf(snapshot: &PdfSnapshot) -> PResult<Optimised> {
    let mut work = Optimisation::new(snapshot)?;
    loop {
        if let Some(optimised) = work.step(snapshot)? {
            return Ok(optimised);
        }
    }
}

/// 🏛️ PDF/A-1 forbids object and cross-reference streams.
fn archival_first_part(snapshot: &PdfSnapshot) -> bool {
    snapshot.metadata.as_deref().is_some_and(|xmp| xmp.contains("<pdfaid:part>1<") || xmp.contains("pdfaid:part=\"1\"") || xmp.contains("pdfaid:part='1'"))
}

/// 🫧️ Encodes the stream as it will be written and deflates it when it has no filter and gets smaller; returns the bytes worked on.
fn deflate(value: &mut PdfObject) -> usize {
    if !matches!(value, PdfObject::Stream { .. }) {
        return 0;
    }
    *value = materialize_streams(value);
    let PdfObject::Stream { dict, data, .. } = value else { return 0 };
    let length = data.len();
    let kept = dict.iter().any(|entry| matches!(entry.key.as_str(), "Filter" | "F") || entry.key == "Type" && entry.value.as_name() == Some("Metadata"));
    if !kept {
        let encoded = flate_encode(&data.to_vec_owner());
        if encoded.len() + "/Filter/FlateDecode".len() < length {
            dict.retain(|entry| entry.key != "DecodeParms");
            dict.push(PdfDictEntry::new("Filter", PdfObject::name("FlateDecode")));
            *data = stream_bytes(&encoded);
        }
    }
    length
}

fn redirect(value: &mut PdfObject, merged: &HashMap<u32, ObjRef>) {
    match value {
        PdfObject::Ref(reference) => {
            if let Some(kept) = merged.get(&reference.num) {
                *reference = *kept;
            }
        }
        PdfObject::Array(items) => items.iter_mut().for_each(|item| redirect(item, merged)),
        PdfObject::Dict(entries) | PdfObject::Stream { dict: entries, .. } => entries.iter_mut().for_each(|entry| redirect(&mut entry.value, merged)),
        _ => {}
    }
}

fn remove_entry(objects: &mut BTreeMap<u32, PdfIndirectObject>, entry: &SignatureEntry) {
    let Some(object) = objects.get_mut(&entry.object.num) else { return };
    let mut value = &mut object.value;
    for step in &entry.path {
        let next = match (step, value) {
            (SignatureStep::Key(key), PdfObject::Dict(entries) | PdfObject::Stream { dict: entries, .. }) => entries.iter_mut().find(|held| held.key == *key).map(|held| &mut held.value),
            (SignatureStep::Index(index), PdfObject::Array(items)) => items.get_mut(*index),
            _ => None,
        };
        let Some(next) = next else { return };
        value = next;
    }
    if let PdfObject::Dict(entries) | PdfObject::Stream { dict: entries, .. } = value {
        entries.retain(|held| held.key != entry.key);
    }
}

#[cfg(test)]
#[path = "../🧪️tests/🗜️optimise/🦀️.rs"]
mod tests;
