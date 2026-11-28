//! 🔐️ Writes a whole encrypted classic PDF graph one sealed object per control turn through one paid buffer (ISO 32000-1 §7.6).

use std::io::Write;
use semio_framework_hash::Sha256;
use crate::standards::v1_7::subsets::base::{
    modules::{encryption::{Decryptor, seal_standard_security}, lexer::{object_bytes, write_object, write_string}, writer::materialize_streams},
    schema::snapshot::{ObjRef, PdfDictEntry, PdfEncryption, PdfIndirectObject, PdfObject},
};
use super::classic_graph_quote::{GraphLoan, GraphRefusal, SourceIdentity, preserved_trailer};
use super::classic_graph_writer::{GraphWriteTurn, WriteRefusal, append_entry, next_free, try_write};

/// 🧾️ Cross-reference rows spelled by one control turn.
const BATCH_ROWS: usize = 256;
/// 🧱️ Bytes beyond its entries that the header, the table opening or the trailer frame may spell.
const FRAME: usize = 4096;
const MAX_DEPTH: usize = 64;

/// 📏️ Bounds what one value spells to once its streams are materialized and its strings and streams sealed.
fn spelled(value: &PdfObject, depth: usize) -> Result<usize, GraphRefusal> {
    if depth > MAX_DEPTH { return Err(GraphRefusal::ControlExtent); }
    Ok(match value {
        PdfObject::Str(bytes) => 4 * (bytes.len() + 32) + 2,
        PdfObject::Text(text) | PdfObject::Name(text) => 8 * (text.len() + 32) + 2,
        PdfObject::Real(decimal) => 32 + decimal.coefficient.len() + decimal.scale as usize,
        PdfObject::Array(values) => values.iter().try_fold(4usize, |sum, item| Ok::<_, GraphRefusal>(sum + 1 + spelled(item, depth + 1)?))?,
        PdfObject::Dict(entries) => 4 + entries_spelled(entries, depth)?,
        PdfObject::Stream { dict, data, filters } => 512 + entries_spelled(dict, depth)? + if filters.is_empty() { data.len() + 64 } else { 2 * data.len() + 1024 },
        _ => 64,
    })
}

fn entries_spelled(entries: &[PdfDictEntry], depth: usize) -> Result<usize, GraphRefusal> {
    entries.iter().try_fold(0usize, |sum, entry| Ok::<_, GraphRefusal>(sum + 8 * entry.key.len() + 8 + spelled(&entry.value, depth + 1)?))
}

/// 🧮️ The paid buffer and offset table an encrypted write needs, quoted before any object is sealed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SealedQuote { pub largest: usize, pub trailer: usize, pub capacity: usize, pub objects: usize, pub work: usize }

impl SealedQuote {
    /// 📐️ Quotes the ascending graph: its largest sealed object, its trailer frame and the object table.
    pub fn of(graph: GraphLoan<'_>) -> Result<Self, GraphRefusal> {
        let mut largest = 0usize;
        let mut work = 1usize;
        let mut previous = 0u32;
        for index in 0..graph.len() {
            let object = graph.object(index).ok_or(GraphRefusal::SourceChanged)?;
            if object.id.num <= previous { return Err(GraphRefusal::ObjectRoster); }
            previous = object.id.num;
            let bound = 64 + spelled(&object.value, 0)?;
            work += 1 + bound / 64;
            largest = largest.max(bound);
        }
        let trailer = FRAME + entries_spelled(&graph.trailer.extra, 0)? + graph.trailer.id.as_ref().map_or(0, |[first, second]| 4 * (first.len() + second.len()) + 16);
        let capacity = largest.max(trailer).max(FRAME + BATCH_ROWS * 20);
        Ok(Self { largest, trailer, capacity, objects: graph.len() + 1, work })
    }
}

/// 🆔️ Folds one object into the identifier hash without spelling a whole stream body at once.
pub fn hash_object(hash: &mut Sha256, object: &PdfIndirectObject) -> usize {
    hash.update(&object.id.num.to_be_bytes());
    match &object.value {
        PdfObject::Stream { dict, data, .. } => {
            hash.update(&object_bytes(&PdfObject::Dict(dict.clone())));
            let mut page = [0u8; 4096];
            let mut at = 0;
            while at < data.len() {
                let want = (data.len() - at).min(page.len());
                let read = semio_framework_value::ByteReadSource::read_bytes(data, at, &mut page[..want]);
                hash.update(&page[..read]);
                if read == 0 { break; }
                at += read;
            }
            1 + data.len() / 64
        }
        value => { let bytes = object_bytes(value); hash.update(&bytes); 1 + bytes.len() / 64 }
    }
}

/// 🆔️ The two trailer identifier halves of a finished identifier hash.
pub fn identifier(hash: Sha256) -> [Vec<u8>; 2] {
    let digest = hash.finalize();
    [digest[..16].to_vec(), digest[16..].to_vec()]
}

#[derive(Clone, Copy)]
enum Phase { Header, Object, Encrypt, XrefHeader, XrefRows, Trailer, Done }

pub struct SealedWriter {
    source: SourceIdentity,
    limit: usize,
    cipher: Decryptor,
    encrypt: Vec<PdfDictEntry>,
    id: [Vec<u8>; 2],
    offsets: Vec<u32>,
    buffer: Vec<u8>,
    buffer_at: usize,
    capacity: usize,
    trailer: usize,
    reserved: usize,
    output_at: usize,
    object: usize,
    number: u32,
    xref_at: usize,
    xref_row: u32,
    xref_object: usize,
    phase: Phase,
}

impl SealedWriter {
    /// 🌱 The caller donates one empty paid buffer of the quoted capacity and one paid offset table of one entry per object and one for the encryption dictionary.
    pub fn start(
        graph: GraphLoan<'_>, quote: &SealedQuote, parameters: &PdfEncryption, id: [Vec<u8>; 2], limit: usize, buffer: Vec<u8>, mut offsets: Vec<u32>,
    ) -> Result<Self, (GraphRefusal, Vec<u8>, Vec<u32>)> {
        if !buffer.is_empty() || buffer.capacity() < quote.capacity || !offsets.is_empty() || offsets.capacity() < quote.objects {
            return Err((GraphRefusal::ControlExtent, buffer, offsets));
        }
        offsets.resize(quote.objects, 0);
        let number = graph.len().checked_sub(1).and_then(|last| graph.object(last)).map_or(0, |object| object.id.num) + 1;
        let Ok((cipher, encrypt)) = seal_standard_security(parameters, &id[0]) else {
            return Err((GraphRefusal::EntropyUnavailable, buffer, offsets));
        };
        let capacity = buffer.capacity();
        Ok(Self { source: graph.identity(), limit, cipher, encrypt, id, offsets, buffer, buffer_at: 0, capacity, trailer: quote.trailer, reserved: 0, output_at: 0,
            object: 0, number, xref_at: 0, xref_row: 1, xref_object: 0, phase: Phase::Header })
    }

    /// 🧾️ The control bytes the last prepared turn reserved.
    pub fn reserved(&self) -> usize { self.reserved }

    /// 🔗 Advances one control action or emits one bounded physical prefix.
    pub fn step(&mut self, graph: GraphLoan<'_>, sink: &mut dyn Write, grant: usize) -> Result<GraphWriteTurn, WriteRefusal> {
        if self.source != graph.identity() { return Err(GraphRefusal::SourceChanged.into()); }
        let mut result = GraphWriteTurn::default();
        self.reserved = 0;
        if !self.buffer.is_empty() {
            let count = try_write(sink, &self.buffer[self.buffer_at..], grant, self.limit - self.output_at)?;
            result.emitted = count;
            self.buffer_at += count;
            self.output_at += count;
            if self.buffer_at == self.buffer.len() { self.buffer.clear(); self.buffer_at = 0; }
            return Ok(result);
        }
        if matches!(self.phase, Phase::Done) { result.done = true; return Ok(result); }
        let need = self.need(graph)?;
        if grant < need { return Ok(result); }
        self.prepare(graph)?;
        if self.buffer.len() > need || self.buffer.capacity() != self.capacity { return Err(GraphRefusal::ControlExtent.into()); }
        self.reserved = need;
        result.prepared = self.buffer.len();
        result.control = true;
        Ok(result)
    }

    fn need(&self, graph: GraphLoan<'_>) -> Result<usize, GraphRefusal> {
        Ok(match self.phase {
            Phase::Object => 64 + spelled(&graph.object(self.object).ok_or(GraphRefusal::SourceChanged)?.value, 0)?,
            Phase::Encrypt => 64 + spelled(&PdfObject::Dict(self.encrypt.clone()), 0)?,
            Phase::XrefRows => BATCH_ROWS * 20,
            Phase::Trailer => self.trailer,
            _ => 64,
        }.min(self.capacity))
    }

    fn prepare(&mut self, graph: GraphLoan<'_>) -> Result<(), WriteRefusal> {
        let size = self.number + 1;
        let out = &mut self.buffer;
        self.phase = match self.phase {
            Phase::Header => {
                let version = if graph.version.is_empty() { "1.7" } else { graph.version };
                write!(out, "%PDF-{version}\n%")?;
                out.extend_from_slice(&[0xE2, 0xE3, 0xCF, 0xD3, b'\n']);
                if graph.len() == 0 { Phase::Encrypt } else { Phase::Object }
            }
            Phase::Object => {
                let object = graph.object(self.object).ok_or(GraphRefusal::SourceChanged)?;
                self.offsets[self.object] = u32::try_from(self.output_at).map_err(|_| GraphRefusal::OutputExtent)?;
                let value = self.cipher.encrypt_object(materialize_streams(&object.value), object.id.num, object.id.gen).map_err(|_| GraphRefusal::EntropyUnavailable)?;
                write!(out, "{} {} obj\n", object.id.num, object.id.gen)?;
                write_object(out, &value);
                out.extend_from_slice(b"\nendobj\n");
                self.object += 1;
                if self.object < graph.len() { Phase::Object } else { Phase::Encrypt }
            }
            Phase::Encrypt => {
                self.offsets[graph.len()] = u32::try_from(self.output_at).map_err(|_| GraphRefusal::OutputExtent)?;
                write!(out, "{} 0 obj\n", self.number)?;
                write_object(out, &PdfObject::Dict(self.encrypt.clone()));
                out.extend_from_slice(b"\nendobj\n");
                Phase::XrefHeader
            }
            Phase::XrefHeader => {
                self.xref_at = self.output_at;
                write!(out, "xref\n0 {size}\n{:010} 65535 f \n", next_free(graph, 1, 0))?;
                Phase::XrefRows
            }
            Phase::XrefRows => {
                for _ in 0..BATCH_ROWS {
                    let number = self.xref_row;
                    if number == self.number {
                        writeln!(out, "{:010} 00000 n ", self.offsets[graph.len()])?;
                    } else if let Some(object) = graph.object(self.xref_object).filter(|object| object.id.num == number) {
                        writeln!(out, "{:010} {:05} n ", self.offsets[self.xref_object], object.id.gen)?;
                        self.xref_object += 1;
                    } else {
                        writeln!(out, "{:010} 00000 f ", next_free(graph, number + 1, self.xref_object))?;
                    }
                    self.xref_row += 1;
                    if self.xref_row == size { break; }
                }
                if self.xref_row == size { Phase::Trailer } else { Phase::XrefRows }
            }
            Phase::Trailer => {
                write!(out, "trailer\n<</Size {size}")?;
                let mut first = false;
                let trailer = graph.trailer;
                append_entry(out, &mut first, "Root", &PdfObject::Ref(trailer.root));
                if let Some(info) = trailer.info { append_entry(out, &mut first, "Info", &PdfObject::Ref(info)); }
                out.extend_from_slice(b" /ID[");
                write_string(out, &self.id[0]);
                out.push(b' ');
                write_string(out, &self.id[1]);
                out.push(b']');
                for entry in trailer.extra.iter().filter(|entry| preserved_trailer(entry)) { append_entry(out, &mut first, &entry.key, &entry.value); }
                append_entry(out, &mut first, "Encrypt", &PdfObject::Ref(ObjRef { num: self.number, gen: 0 }));
                write!(out, ">>\nstartxref\n{}\n%%EOF\n", self.xref_at)?;
                Phase::Done
            }
            Phase::Done => unreachable!("sealed graph advancing outside a control turn"),
        };
        Ok(())
    }

    /// ♻️ Transfers the exact same paid scratch owners for the job's original retirement.
    pub fn into_parts(self) -> (Vec<u8>, Vec<u32>) { (self.buffer, self.offsets) }
}
