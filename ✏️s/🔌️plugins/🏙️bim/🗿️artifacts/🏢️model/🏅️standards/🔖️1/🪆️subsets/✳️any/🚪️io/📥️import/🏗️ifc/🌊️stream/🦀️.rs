//! 🌊️ The incremental IFC reader: a file is handed over in chunks of any size, complete statements are parsed with the Part-21 reader in small batches, geometry is held compactly
//! ([`Geometry`]), records no mapping reads are dropped as they arrive, and the text of the file is never held as a whole. [`IfcCursor::finish_step`] runs the one IFC mapping over the result in bounded steps.
//!
//! @see https://www.iso.org/standard/63141.html — ISO 10303-21, the clear text encoding this splits into statements.

use super::map;
use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::Schema;
use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::reader::Geometry;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_stdio_contract::part21::{parse_part21, Part21Document, Part21Header, Part21Instance};
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

/// 📏️ The statement text collected before it is parsed.
pub const BATCH_BYTES: usize = 32 * 1024;
/// 📏️ The longest single statement; a longer one is refused.
pub const STATEMENT_BYTES: usize = 64 * 1024 * 1024;
/// 🗑️ Record classes the mapping never reads: presentation, space boundaries, connections and face sets it takes no bounds from.
pub const UNREAD: [&str; 18] = [
    "IFCSTYLEDITEM", "IFCSTYLEDREPRESENTATION", "IFCPRESENTATIONSTYLEASSIGNMENT", "IFCSURFACESTYLE", "IFCSURFACESTYLERENDERING", "IFCSURFACESTYLESHADING", "IFCCOLOURRGB", "IFCCOLOURRGBLIST", "IFCINDEXEDCOLOURMAP",
    "IFCPRESENTATIONLAYERASSIGNMENT", "IFCCURVESTYLE", "IFCFILLAREASTYLE", "IFCTEXTSTYLE", "IFCRELSPACEBOUNDARY", "IFCRELCONNECTSPATHELEMENTS", "IFCRELCONNECTSELEMENTS", "IFCPOLYGONALFACESET", "IFCINDEXEDPOLYGONALFACE",
];
/// 🧧️ The exchange structure a batch of statements is parsed inside.
const BATCH_HEAD: &str = "ISO-10303-21;HEADER;FILE_DESCRIPTION();FILE_NAME();FILE_SCHEMA();ENDSEC;DATA;";
const BATCH_TAIL: &str = "ENDSEC;END-ISO-10303-21;";
const NOT_PART21: &str = "not an IFC file: it does not start with ISO-10303-21 (IFC-XML and zipped IFC are not read)";

/// 🔤️ Where the statement splitter stands.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Lex {
    #[default]
    Code,
    Text,
    Comment,
}

/// 🧭️ The section of the file the next statement belongs to.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Section {
    #[default]
    Header,
    Data,
    Tail,
    Done,
}

/// 🗺️ The mapping of a fully read file, owning the document it reads.
type Mapping = Pin<Box<dyn Future<Output = Result<(ModelSnapshot, Vec<String>), String>> + Send>>;

/// 🌊️ The state of one import between two chunks.
#[derive(Default)]
pub struct IfcCursor {
    lex: Lex,
    previous: u8,
    section: Section,
    statement: Vec<u8>,
    preamble: Vec<u8>,
    batch: Vec<u8>,
    header: Option<(Schema, Part21Header)>,
    instances: Vec<Part21Instance>,
    geometry: Geometry,
    bytes: usize,
    mapping: Option<Mapping>,
}

/// 🧹️ The statement without its leading white space, byte order mark and comments.
fn code(mut statement: &[u8]) -> &[u8] {
    loop {
        statement = statement.strip_prefix("\u{feff}".as_bytes()).unwrap_or(statement).trim_ascii_start();
        let Some(rest) = statement.strip_prefix(b"/*".as_slice()) else { return statement };
        statement = rest.windows(2).position(|pair| pair == b"*/").map_or(&[][..], |at| &rest[at + 2..]);
    }
}

/// 🏷️ The entity name of an instance statement, empty for a complex instance.
fn entity(statement: &[u8]) -> &[u8] {
    let after = statement.iter().position(|byte| *byte == b'=').map_or(&[][..], |at| statement[at + 1..].trim_ascii_start());
    &after[..after.iter().take_while(|byte| byte.is_ascii_alphanumeric() || **byte == b'_').count()]
}

/// 📥️ The Part-21 document of a whole exchange text.
fn parsed(text: Vec<u8>) -> Result<Part21Document, String> {
    let text = String::from_utf8(text).map_err(|error| format!("ifc: not valid utf-8: {error}"))?;
    parse_part21(&text).map_err(|error| format!("ifc parse: {error}"))
}

impl IfcCursor {
    /// 📊️ The bytes taken so far and the records held as instances.
    pub fn progress(&self) -> (usize, usize) {
        (self.bytes, self.instances.len())
    }

    /// 📥️ Takes the next chunk of the file; a chunk may end anywhere, inside a string, a number or a character.
    pub fn push(&mut self, chunk: &[u8]) -> Result<(), String> {
        for &byte in chunk {
            self.bytes += 1;
            if self.section == Section::Done {
                continue;
            }
            self.statement.push(byte);
            let previous = std::mem::replace(&mut self.previous, byte);
            match self.lex {
                Lex::Code if byte == b'\'' => self.lex = Lex::Text,
                Lex::Code if byte == b'*' && previous == b'/' => {
                    self.lex = Lex::Comment;
                    self.previous = 0;
                }
                Lex::Code if byte == b';' => self.statement_ends()?,
                Lex::Text if byte == b'\'' => self.lex = Lex::Code,
                Lex::Comment if byte == b'/' && previous == b'*' => {
                    self.lex = Lex::Code;
                    self.previous = 0;
                }
                _ => {}
            }
            if self.statement.len() > STATEMENT_BYTES {
                return Err("ifc: a single record is longer than 64 MiB".to_string());
            }
        }
        Ok(())
    }

    fn statement_ends(&mut self) -> Result<(), String> {
        let mut statement = std::mem::take(&mut self.statement);
        let text = code(&statement);
        match self.section {
            Section::Header => {
                if self.preamble.is_empty() && text != b"ISO-10303-21;" {
                    return Err(NOT_PART21.to_string());
                }
                if text.strip_suffix(b";".as_slice()).map(<[u8]>::trim_ascii_end) == Some(b"DATA".as_slice()) {
                    self.open_data()?;
                } else {
                    self.preamble.extend_from_slice(&statement);
                }
            }
            Section::Data => {
                if text.starts_with(b"ENDSEC") {
                    self.flush()?;
                    self.section = Section::Tail;
                } else if !UNREAD.iter().any(|class| class.as_bytes().eq_ignore_ascii_case(entity(text))) {
                    self.batch.extend_from_slice(&statement);
                    if self.batch.len() >= BATCH_BYTES {
                        self.flush()?;
                    }
                }
            }
            Section::Tail => {
                if text.starts_with(b"END-ISO-10303-21") {
                    self.section = Section::Done;
                }
            }
            Section::Done => {}
        }
        statement.clear();
        statement.shrink_to(BATCH_BYTES);
        self.statement = statement;
        Ok(())
    }

    fn open_data(&mut self) -> Result<(), String> {
        let mut text = std::mem::take(&mut self.preamble);
        text = code(&text).to_vec();
        text.extend_from_slice(b"DATA;");
        text.extend_from_slice(BATCH_TAIL.as_bytes());
        let header = parsed(text)?.header;
        let declares = |name: &str| header.file_schema.iter().any(|value| value.as_list().is_some_and(|items| items.iter().any(|item| item.as_str() == Some(name))));
        let schema = match (declares("IFC2X3"), declares("IFC4") || declares("IFC4X3_ADD2")) {
            (true, _) => Schema::Ifc2x3,
            (false, true) => Schema::Ifc4,
            (false, false) => return Err("only IFC 2x3, IFC4 and IFC 4.3 files are imported".to_string()),
        };
        self.header = Some((schema, header));
        self.section = Section::Data;
        Ok(())
    }

    fn flush(&mut self) -> Result<(), String> {
        if self.batch.is_empty() {
            return Ok(());
        }
        let mut text = BATCH_HEAD.as_bytes().to_vec();
        text.append(&mut self.batch);
        text.extend_from_slice(BATCH_TAIL.as_bytes());
        for instance in parsed(text)?.instances {
            self.instances.extend(self.geometry.absorb(instance));
        }
        Ok(())
    }

    /// 🪜️ One bounded step of the mapping, after the last chunk: the model of the whole file plus one note per entity class or item that was not imported once it is there.
    /// Dropping the cursor between two steps cancels the import.
    pub fn finish_step(&mut self) -> Result<Option<(ModelSnapshot, Vec<String>)>, String> {
        if self.mapping.is_none() {
            if self.header.is_some() && self.section != Section::Done {
                return Err("ifc: the file is cut off before END-ISO-10303-21".to_string());
            }
            let Some((schema, header)) = self.header.take() else { return Err(NOT_PART21.to_string()) };
            let document = Part21Document { header, instances: std::mem::take(&mut self.instances) };
            let geometry = std::mem::take(&mut self.geometry);
            self.mapping = Some(Box::pin(async move { map(schema, &document, geometry).await }));
        }
        let Some(mapping) = self.mapping.as_mut() else { return Ok(None) };
        match mapping.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Pending => Ok(None),
            Poll::Ready(mapped) => {
                self.mapping = None;
                mapped.map(Some)
            }
        }
    }

    /// 🏁️ [`Self::finish_step`] until the model is there.
    pub fn finish(mut self) -> Result<(ModelSnapshot, Vec<String>), String> {
        loop {
            if let Some(mapped) = self.finish_step()? {
                return Ok(mapped);
            }
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
