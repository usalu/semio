//! 🧭️ The dialect of a twin family: how its wire readers are spelled, where its contract lives and which sentence opens each facet. A family declares its dialect in a `🧬️twin-dialect/🔣️.json` beside its schemas.
//! @see 🧭️dialect/🟦️.ts

use crate::json::{self, Json};
use crate::model::{normalize, slash, SchemaModule};
use crate::pattern::Pattern;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// 🗂️ The folder that declares the dialect of every module below it.
pub const DIALECT_DIRECTORY: &str = "🧬️twin-dialect";

/// 🏷️ How a facet folder opens its twin.
#[derive(Clone, Debug)]
pub struct FacetStyle { pub emoji: Option<String>, pub summary: Option<String> }

/// 🧭️ How a family spells its twins.
pub struct Dialect {
    pub enabled: bool,
    pub contract_module: String,
    pub contract_file: Option<String>,
    pub reader_prefix: String,
    pub reader_type: String,
    pub json_type: String,
    pub generated_by: String,
    pub record_prefix: Pattern,
    pub facets: Vec<(String, FacetStyle)>,
    pub leaf_summary: Option<String>,
}

impl Dialect {
    /// 🔤️ The wire reader a family spells for a reader kind (`Object` to `normWireObject`).
    pub fn reader_name(&self, kind: &str) -> String { format!("{}{kind}", self.reader_prefix) }

    /// 🏷️ The style of a facet folder.
    pub fn facet(&self, name: &str) -> Option<&FacetStyle> { self.facets.iter().find(|(key, _)| key == name).map(|(_, style)| style) }
}

fn text_of(node: &Json, key: &str) -> String { node.get(key).map_or_else(|| "undefined".to_owned(), Json::display) }

/// 📖️ Reads a dialect document.
pub fn parse_dialect(document: &Json, directory: &Path) -> Result<Dialect, String> {
    let empty = Json::object([]);
    let ts = document.get("typescript").filter(|value| !matches!(value, Json::Null)).unwrap_or(&empty);
    let facets = document.get("facets").and_then(Json::as_object).map(|map| map.iter().map(|(key, style)| (key.clone(), FacetStyle { emoji: style.get("emoji").map(Json::display), summary: style.get("summary").map(Json::display) })).collect()).unwrap_or_default();
    let source = ts.get("recordPrefix").filter(|value| !matches!(value, Json::Null)).map_or_else(|| "^$".to_owned(), Json::display);
    Ok(Dialect {
        enabled: document.get("projection").and_then(Json::as_str) != Some("off"),
        contract_module: text_of(ts, "contractModule"),
        contract_file: ts.get("contractFile").and_then(Json::as_str).map(|file| normalize(&format!("{}/{file}", slash(directory)))),
        reader_prefix: text_of(ts, "readerPrefix"),
        reader_type: text_of(ts, "readerType"),
        json_type: text_of(ts, "jsonType"),
        generated_by: text_of(ts, "generatedBy"),
        record_prefix: Pattern::compile(&source).map_err(|error| format!("recordPrefix {source:?}: {error}"))?,
        facets,
        leaf_summary: document.get("leaf").and_then(|leaf| leaf.get("summary")).map(Json::display),
    })
}

/// 🗃️ The dialects declared along the folders of one run.
#[derive(Default)]
pub struct Dialects { declared: HashMap<PathBuf, Option<Rc<Dialect>>> }

impl Dialects {
    /// 🔎️ The dialect that governs a module: the nearest ancestor folder that declares one.
    pub fn of(&mut self, module: &SchemaModule) -> Result<Option<Rc<Dialect>>, String> {
        let mut dir = module.dir.clone();
        loop {
            if !self.declared.contains_key(&dir) {
                let path = dir.join(DIALECT_DIRECTORY).join(crate::model::SCHEMA_FILE);
                let found = if path.exists() {
                    let bytes = fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
                    let document = json::parse(&String::from_utf8_lossy(&bytes)).map_err(|error| format!("{}: {error}", path.display()))?;
                    Some(Rc::new(parse_dialect(&document, &dir).map_err(|error| format!("{}: {error}", path.display()))?))
                } else { None };
                self.declared.insert(dir.clone(), found);
            }
            if let Some(Some(dialect)) = self.declared.get(&dir) { return Ok(Some(Rc::clone(dialect))); }
            match dir.parent() { Some(parent) if parent != dir => dir = parent.to_path_buf(), _ => return Ok(None) }
        }
    }
}

/// 🗂️ The facet folder of a module: its text lane, else its own folder name.
pub fn facet_of(module: &SchemaModule) -> String {
    let text = module.dir_text();
    let segments: Vec<&str> = text.split('/').collect();
    if segments.contains(&"📝️text") { "📝️text".to_owned() } else { segments.last().copied().unwrap_or("").to_owned() }
}
