//! 📥 Draft strict PDF-to-Tender source adapter; not mounted in a native editor.

use semio_s_artifact_stdio_pdf_io_export::standards::v1_7::subsets::base::{
    io::{import::decode_pdf, text_string::decode_text_string},
    schema::snapshot::{ObjRef, PdfObject, PdfSnapshot},
};
use semio_tendering::{recover_pdf_source, PdfSourceCandidate, Tender};
use std::collections::{HashMap, HashSet};

const MAX_PDF_BYTES: usize = 16 * 1024 * 1024;
const MAX_NODES: usize = 4096;
const MAX_SOURCE_BYTES: usize = 2 * 1024 * 1024;
const DOCUMENT: &str = "tendering.json";
const ORIGINAL: &str = "tender-original.source";

/// 📑 A validated Tender and its exact, untrusted attached source bytes.
pub struct RecoveredTenderPdf {
    pub tender: Tender,
    pub document: Vec<u8>,
    pub original: Option<Vec<u8>>,
}

fn resolve<'a>(mut value: &'a PdfObject, objects: &HashMap<ObjRef, &'a PdfObject>) -> Result<&'a PdfObject, String> {
    let mut seen = HashSet::new();
    while let Some(reference) = value.as_ref() {
        if !seen.insert(reference) || seen.len() > 64 { return Err("invalid PDF reference chain".into()); }
        value = objects.get(&reference).copied().ok_or("missing PDF object")?;
    }
    Ok(value)
}

fn text(value: &PdfObject) -> Option<String> {
    match value {
        PdfObject::Text(value) | PdfObject::Name(value) => Some(value.clone()),
        PdfObject::Str(value) => Some(decode_text_string(value)),
        _ => None,
    }
}

fn recognized(name: &str) -> bool { matches!(name, DOCUMENT | ORIGINAL) }

fn unique_fields(value: &PdfObject, keys: &[&str]) -> Result<(), String> {
    let dict = value.as_dict().ok_or("invalid PDF dictionary")?;
    for key in keys {
        if dict.iter().filter(|entry| entry.key == *key).count() > 1 { return Err("ambiguous PDF dictionary".into()); }
    }
    Ok(())
}

pub(crate) fn source_entries<'a>(pdf: &'a PdfSnapshot, checkpoint: &mut impl FnMut() -> Result<(), String>) -> Result<Vec<PdfSourceCandidate<'a>>, String> {
    let mut objects = HashMap::new();
    for (index, object) in pdf.objects.iter().enumerate() {
        if index % 256 == 0 { checkpoint()?; }
        if index >= 100_000 { return Err("PDF object limit".into()); }
        if objects.insert(object.id, &object.value).is_some() { return Err("duplicate PDF object".into()); }
    }
    let mut roots = pdf.trailer.iter().filter(|entry| entry.key == "Root");
    let root = roots.next().ok_or("missing PDF root")?;
    if roots.next().is_some() { return Err("ambiguous PDF root".into()); }
    let catalog = resolve(&root.value, &objects)?;
    unique_fields(catalog, &["Names"])?;
    let mut pending = Vec::new();
    if let Some(names) = catalog.dict_get("Names") {
        let names = resolve(names, &objects)?;
        unique_fields(names, &["EmbeddedFiles"])?;
        if let Some(tree) = names.dict_get("EmbeddedFiles") { pending.push(tree); }
    }
    let mut visited = HashSet::new();
    let mut entries = Vec::new();
    let mut references = HashMap::<ObjRef, usize>::new();
    let mut nodes = 0;
    while let Some(node) = pending.pop() {
        checkpoint()?;
        nodes += 1;
        if nodes > MAX_NODES { return Err("PDF name tree limit".into()); }
        if let Some(id) = node.as_ref() { if !visited.insert(id) { return Err("repeated PDF name-tree node".into()); } }
        let node = resolve(node, &objects)?;
        unique_fields(node, &["Kids", "Names"])?;
        let children = node.dict_get("Kids");
        let names = node.dict_get("Names");
        if children.is_some() == names.is_some() { return Err("invalid PDF name-tree node".into()); }
        if let Some(children) = children {
            let children = resolve(children, &objects)?.as_array().ok_or("invalid PDF name-tree children")?;
            if children.is_empty() || pending.len().saturating_add(children.len()) > MAX_NODES { return Err("PDF name tree limit".into()); }
            pending.extend(children);
        }
        if let Some(names) = names {
            let names = resolve(names, &objects)?.as_array().ok_or("invalid PDF name-tree names")?;
            if names.len() % 2 != 0 || entries.len().saturating_add(names.len() / 2) > MAX_NODES { return Err("PDF name-tree entry limit".into()); }
            for pair in names.chunks_exact(2) {
                let name = text(resolve(&pair[0], &objects)?).ok_or("invalid PDF attachment name")?;
                let reference = pair[1].as_ref().ok_or("PDF attachment is not an indirect FileSpec")?;
                if objects.get(&reference).copied().ok_or("missing PDF FileSpec")?.as_ref().is_some() { return Err("aliased PDF FileSpec".into()); }
                *references.entry(reference).or_default() += 1;
                entries.push((name, reference));
            }
        }
    }
    let mut found = HashSet::new();
    let mut candidates = Vec::new();
    for (name, reference) in entries {
        checkpoint()?;
        if !recognized(&name) { continue; }
        if !found.insert(name.clone()) || references[&reference] != 1 { return Err("ambiguous PDF source name".into()); }
        let spec = resolve(objects.get(&reference).copied().ok_or("missing PDF source FileSpec")?, &objects)?;
        unique_fields(spec, &["Type", "F", "UF", "EF"])?;
        if spec.dict_get("Type").and_then(PdfObject::as_name) != Some("Filespec") { return Err("invalid PDF source FileSpec".into()); }
        let mut has_filename = false;
        for field in ["F", "UF"] {
            if let Some(value) = spec.dict_get(field) {
                has_filename = true;
                if text(resolve(value, &objects)?).as_deref() != Some(name.as_str()) { return Err("PDF source filename mismatch".into()); }
            }
        }
        if !has_filename { return Err("missing PDF source filename".into()); }
        let ef = resolve(spec.dict_get("EF").ok_or("missing PDF source stream")?, &objects)?;
        unique_fields(ef, &["F", "UF"])?;
        let stream = ef.dict_get("F").or_else(|| ef.dict_get("UF")).ok_or("missing PDF source stream")?;
        if let (Some(a), Some(b)) = (ef.dict_get("F"), ef.dict_get("UF")) { if a != b { return Err("ambiguous PDF source stream".into()); } }
        let PdfObject::Stream { data, .. } = resolve(stream, &objects)? else { return Err("invalid PDF source stream".into()); };
        if data.len() > MAX_SOURCE_BYTES { return Err("PDF source limit".into()); }
        let mut lifted = pdf.embedded_files.iter().filter(|file| file.id == name && file.file_name == name && file.listed);
        let file = lifted.next().ok_or("PDF source was not decoded")?;
        if lifted.next().is_some() || data.len() != file.data.len() { return Err("ambiguous PDF source payload".into()); }
        for (index, (a, b)) in data.iter().zip(file.data.iter().copied()).enumerate() {
            if index % 4096 == 0 { checkpoint()?; }
            if a != b { return Err("ambiguous PDF source payload".into()); }
        }
        candidates.push(PdfSourceCandidate { name: &file.file_name, bytes: &file.data });
    }
    for file in &pdf.embedded_files {
        if (recognized(&file.id) || recognized(&file.file_name)) && (!found.contains(&file.id) || file.id != file.file_name || !file.listed) {
            return Err("unmatched PDF source".into());
        }
    }
    Ok(candidates)
}

/// 📥 Decodes a PDF and checks both its raw name tree and lifted Tender source.
/// The current shared decoder is synchronous; this draft is not an admitted interactive import.
pub fn decode_tender_pdf(bytes: &[u8], mut checkpoint: impl FnMut() -> Result<(), String>) -> Result<Option<RecoveredTenderPdf>, String> {
    if bytes.len() > MAX_PDF_BYTES { return Err("PDF input limit".into()); }
    checkpoint()?;
    let pdf = decode_pdf(bytes).map_err(|error| error.to_string())?;
    checkpoint()?;
    let files = source_entries(&pdf, &mut checkpoint)?;
    let Some(source) = recover_pdf_source(files, &mut checkpoint)? else { return Ok(None) };
    Ok(Some(RecoveredTenderPdf { tender: source.tender().clone(), document: source.document().bytes.to_vec(), original: source.original().map(|file| file.bytes.to_vec()) }))
}
