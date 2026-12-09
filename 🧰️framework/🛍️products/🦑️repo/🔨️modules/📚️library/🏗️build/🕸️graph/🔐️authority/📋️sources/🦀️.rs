//! 🧾️ Captures the same ordered material rows as the current Graph producer.

use super::{ancestry, checkpoint, decode, directory_facts, observation_error, Physical, RegistryError};
use RegistryError::{Changed, Invalid, Missing, Unavailable};
use semio_framework_filesystem_workspace::{EntryFacts, ErrorKind, IndexedRead, Workspace};
use semio_framework_hash::{hex_lower, sha256_hex, Sha256};
use semio_framework_schema_validator::{JsonValue, OwnedJsonSchemaValidator};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

pub(crate) mod memo;
mod parallel;
#[path = "🔖️receipts/🦀️.rs"]
mod receipts;
pub use receipts::{CurrentSourceAuthority,DerivedStamp};

const MATERIALS: &str = include_str!("🔣️.json");
const SCHEMA: &str = include_str!("🧬️.json");
const LIMITS: &str = include_str!("../../../📥️inputs/🔏️revision/🧬️schema/🔣️.json");
const OWN: &str = "🏗️build/🕸️graph/🔐️authority/📋️sources/🔣️.json";
const COMPONENT_SCHEMA: &str = include_str!("../../📥️inference/🗂️components/🧬️schema/🔣️.json");
static COMPONENTS: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    OwnedJsonSchemaValidator::compile(COMPONENT_SCHEMA).expect("component roster schema")
});

const MANAGER_OWNER: &str = include_str!("../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/🟨️.cjs");

struct Law {
    roster: JsonValue,
    max_files: usize,
    max_bytes: u64,
    max_file: u64,
    max_text: u64,
}

static LAW: LazyLock<Law> = LazyLock::new(|| {
    let contract = |text: &str| decode(text, text.len(), &||false).expect("material capture contract");
    let schema = contract(SCHEMA);
    let roster = contract(MATERIALS);
    OwnedJsonSchemaValidator::compile_value(&schema).and_then(|validator| validator.validate_value(&roster)).expect("material roster");
    let policy = &schema["definitions"]["NativeCapture"]["const"];
    let revision = contract(LIMITS);
    let limits = &revision["definitions"]["Policy"]["const"];
    Law {
        roster,
        max_files: policy["maximumUniqueFiles"].as_u64().unwrap() as usize,
        max_bytes: policy["maximumBytes"].as_u64().unwrap(),
        max_file: limits["maximumSourceBytes"].as_u64().unwrap(),
        max_text: limits["maximumTextBytes"].as_u64().unwrap(),
    }
});

/// 📄️ One ordered workspace-relative digest held by the native material read.
#[derive(Debug, Eq, PartialEq)]
pub struct MaterialRow {
    pub path: String,
    pub digest: String,
}

/// 🔏️ A complete material witness. Conformance receipts and the generation lease require separate admission.
pub struct MaterialAuthority {
    root: PathBuf,
    workspace: Workspace,
    ancestry: Vec<Physical>,
    observations: BTreeMap<String, Observation>,
    rows: Vec<MaterialRow>,
    graph_rows: usize,
    protocol: String,
}

struct Observation {
    facts: EntryFacts,
    digest: String,
    text: Option<String>,
}

impl MaterialAuthority {
    /// 📥️ Captures the authored graph rows, producer rows and observed inference protocol under one physical root.
    pub fn capture(root: &Path, cancelled: &dyn Fn()->bool) -> Result<Self, RegistryError> {
        let ancestry = ancestry(root, cancelled)?;
        let workspace = Workspace::new(root).map_err(observation_error)?;
        let mut authority = Self {
            root: root.into(), workspace, ancestry, observations: BTreeMap::new(),
            rows: Vec::new(), graph_rows: 0, protocol: String::new(),
        };
        let mut remaining = LAW.max_bytes;
        authority.check_root(cancelled)?;
        if authority.observe(&library_path(OWN)?, false, &mut remaining, cancelled)?.digest != sha256_hex(MATERIALS.as_bytes()) {
            return Err(Changed);
        }
        let policy = library_path(string(&LAW.roster, "sections")?)?;
        let sections = json(authority.observe(&policy, true, &mut remaining, cancelled)?, cancelled)?;
        let ignored = sections["definitions"]["Sections"]["const"]["files"].as_object().ok_or(Invalid)?;
        for path in strings(&LAW.roster["graphSelf"])?.into_iter().chain(strings(&LAW.roster["graphAdditional"])?) {
            let path = library_path(path)?;
            let digest = authority.observe(&path, false, &mut remaining, cancelled)?.digest.clone();
            authority.rows.push(MaterialRow { path, digest });
        }
        authority.graph_rows = authority.rows.len();
        let roster = authority.producer_paths(&mut remaining, cancelled)?;
        for (local,path) in roster {
            checkpoint(cancelled)?;
            let sections = ignored.get(&local).map(strings).transpose()?;
            let proof = authority.observe(&path, sections.is_some(), &mut remaining, cancelled)?;
            let digest = match sections {
                Some(sections) => section_digest(proof, &sections, cancelled)?,
                None => proof.digest.clone(),
            };
            authority.rows.push(MaterialRow { path, digest });
        }
        let path = library_path(string(&LAW.roster, "registryProtocol")?)?;
        authority.protocol = authority.observe(&path, false, &mut remaining, cancelled)?.digest.clone();
        authority.recheck(cancelled)?;
        Ok(authority)
    }

    /// 📋️ Returns graph rows followed by producer rows, preserving cross-roster duplicates.
    pub fn rows(&self) -> &[MaterialRow] { &self.rows }

    /// 🔢️ Locates the boundary between the two independent source orderings.
    pub fn graph_rows(&self) -> usize { self.graph_rows }

    /// 🧬️ Returns the digest of the physically observed inference protocol.
    pub fn protocol_digest(&self) -> &str { &self.protocol }

    /// 🔁️ Refuses path, content metadata and ancestry changes before the generation is used.
    pub fn recheck(&self, cancelled: &dyn Fn()->bool) -> Result<(), RegistryError> {
        self.check_root(cancelled)?;
        let rows: Vec<(&str, &EntryFacts)> = self.observations.iter().map(|(path, seen)| (path.as_str(), &seen.facts)).collect();
        parallel::unchanged(&self.workspace, &rows, cancelled)?;
        self.check_root(cancelled)
    }

    fn check_root(&self, cancelled: &dyn Fn()->bool) -> Result<(), RegistryError> {
        if ancestry(&self.root, cancelled)?!=self.ancestry
            || Some(&directory_facts(&self.workspace, cancelled)?)!=self.ancestry.first()
        {
            return Err(Changed);
        }
        Ok(())
    }

    fn observe(&mut self, path: &str, retain: bool, remaining: &mut u64, cancelled: &dyn Fn()->bool) -> Result<&Observation, RegistryError> {
        checkpoint(cancelled)?;
        let previous = self.observations.get(path);
        if previous.is_some_and(|row| !retain || row.text.is_some()) {
            return self.observations.get(path).ok_or(Changed);
        }
        let maximum = (if retain { LAW.max_text } else { LAW.max_file }).min(*remaining);
        let mut hash = Sha256::new();
        let mut content = retain.then(Vec::new);
        let mut read = |chunk: &[u8]| {
            hash.update(chunk);
            if let Some(bytes)=&mut content { bytes.extend_from_slice(chunk); }
        };
        let facts = if let Some(previous)=previous {
            let facts=&previous.facts;
            if facts.byte_length()>maximum { return Err(Unavailable); }
            match self.workspace.observe_entry_bytes(path,maximum,facts,cancelled,&mut read).map_err(observation_error)? {
                IndexedRead::Missing=>return Err(Missing),
                IndexedRead::Stale=>return Err(Changed),
                IndexedRead::Observed=>facts.clone(),
            }
        } else {
            if self.observations.len()>=LAW.max_files { return Err(Unavailable); }
            let known=if retain { None } else {
                self.workspace.entry_facts(path,cancelled).map_err(observation_error)?
                    .filter(|facts| !facts.directory && facts.link_count()==1 && facts.byte_length()<=maximum)
                    .and_then(|facts| memo::digest(path,&facts).map(|digest| (facts,digest)))
            };
            if let Some((facts,digest))=known {
                *remaining = remaining.checked_sub(facts.byte_length()).ok_or(Unavailable)?;
                self.observations.insert(path.into(), Observation { facts, digest, text: None });
                return self.observations.get(path).ok_or(Changed);
            }
            self.workspace.observe_owned_file_bytes(path,maximum,None,cancelled,&mut read)
                .map_err(|error| if error.kind==ErrorKind::Conflict { Changed } else { observation_error(error) })?
                .ok_or(Missing)?
        };
        *remaining = remaining.checked_sub(facts.byte_length()).ok_or(Unavailable)?;
        let digest = hex_lower(&hash.finalize());
        if previous.is_some_and(|seen| seen.digest!=digest) { return Err(Changed); }
        if !retain && previous.is_none() { memo::remember(path,&facts,&digest,None); }
        let text = content.map(String::from_utf8).transpose().map_err(|_|Invalid)?;
        self.observations.insert(path.into(), Observation { facts, digest, text });
        self.observations.get(path).ok_or(Changed)
    }

    fn producer_paths(&mut self, remaining: &mut u64, cancelled: &dyn Fn()->bool) -> Result<Vec<(String,String)>,RegistryError> {
        let plan = &LAW.roster["producer"];
        let inference = string(plan, "directory")?;
        let components = child(inference, string(plan, "components")?);
        let manifest = json(self.observe(&library_path(&components)?, true, remaining, cancelled)?, cancelled)?;
        let component_paths = component_paths(&manifest, cancelled)?;
        let mut local = vec![child(inference, string(plan, "entry")?), child(inference, string(plan, "kernel")?), components];
        local.extend(component_paths.into_iter().map(|path| child(inference, path)));
        let managers = string(plan, "managers")?;
        let manager_entry = child(managers, string(plan, "managerEntry")?);
        let observed = self.observe(&library_path(&manager_entry)?, false, remaining, cancelled)?;
        if observed.digest!=sha256_hex(MANAGER_OWNER.as_bytes()) { return Err(Unavailable); }
        let catalogue = child(managers, string(plan, "managerCatalog")?);
        let catalog = json(self.observe(&library_path(&catalogue)?, true, remaining, cancelled)?, cancelled)?;
        if catalog["version"].as_u64()!=Some(1) { return Err(Invalid); }
        local.extend([manager_entry, catalogue, child(managers, string(plan, "managerPolicy")?)]);
        let descriptor = string(plan, "managerDescriptor")?;
        let adapters = catalog["adapters"].as_object().ok_or(Invalid)?;
        for (name, folder) in adapters.iter() {
            checkpoint(cancelled)?;
            let folder = folder.as_str().ok_or(Invalid)?;
            if js_index(name).is_some() || !ordinary_segment(folder) { return Err(Invalid); }
            local.push(child(&child(managers, folder), descriptor));
        }
        local.extend(strings(&LAW.roster["producerAdditional"])?.into_iter()
            .filter(|path| !path.ends_with("taxonomy.json")).map(str::to_owned));
        let mut known = BTreeSet::new();
        let mut ordered = Vec::new();
        for local in local {
            checkpoint(cancelled)?;
            let path=library_path(&local)?;
            if known.insert(path.clone()) { ordered.push((local,path)); }
        }
        Ok(ordered)
    }
}

fn strings(value: &JsonValue) -> Result<Vec<&str>,RegistryError> {
    value.as_array().ok_or(Invalid)?.iter().map(|value|value.as_str().ok_or(Invalid)).collect()
}

fn string<'a>(value: &'a JsonValue, name: &str) -> Result<&'a str,RegistryError> {
    value[name].as_str().ok_or(Invalid)
}

fn json(row: &Observation, cancelled: &dyn Fn()->bool) -> Result<JsonValue, RegistryError> {
    let text=row.text.as_deref().ok_or(Invalid)?;
    decode(text, LAW.max_text as usize, cancelled)
}

fn child(base: &str, path: &str) -> String { format!("{base}/{path}") }

fn ordinary_segment(part: &str) -> bool {
    !matches!(part,""|"."|"..") && !part.contains(['/', '\\', ':', '\0', '?', '#'])
        && !part.chars().any(char::is_control)
}

fn library_path(local: &str) -> Result<String, RegistryError> {
    let mut parts = string(&LAW.roster,"workspaceLibraryPath")?.split('/').collect::<Vec<_>>();
    for part in local.split('/') {
        if part==".." {
            parts.pop().ok_or(Invalid)?;
        } else if ordinary_segment(part) {
            parts.push(part);
        } else {
            return Err(Invalid);
        }
    }
    if parts.is_empty() { return Err(Invalid); }
    Ok(parts.join("/"))
}

fn component_paths<'a>(document: &'a JsonValue, cancelled: &dyn Fn()->bool) -> Result<Vec<&'a str>, RegistryError> {
    checkpoint(cancelled)?;
    let components=document["components"].as_array().ok_or(Invalid)?;
    if components.len()>LAW.max_files { return Err(Invalid); }
    COMPONENTS.validate_value(document).map_err(|_|Invalid)?;
    let mut names=BTreeSet::new();
    let mut paths=Vec::with_capacity(components.len());
    for row in components {
        checkpoint(cancelled)?;
        let name=string(row,"name")?;
        let path=string(row,"path")?.strip_prefix("./").ok_or(Invalid)?;
        if !path.split('/').all(ordinary_segment) { return Err(Invalid); }
        let mut needs=BTreeSet::new();
        for need in strings(&row["needs"])? {
            if !names.contains(need) || !needs.insert(need) { return Err(Invalid); }
        }
        if !names.insert(name) { return Err(Invalid); }
        paths.push(path);
    }
    Ok(paths)
}

fn js_index(key: &str) -> Option<u32> {
    key.parse::<u32>().ok().filter(|value| *value!=u32::MAX && value.to_string()==key)
}

fn order(left: &str,right: &str) -> Ordering {
    match (js_index(left),js_index(right)) {
        (Some(left),Some(right)) => left.cmp(&right),
        (Some(_),None) => Ordering::Less,
        (None,Some(_)) => Ordering::Greater,
        (None,None) => left.cmp(right),
    }
}

fn section_digest(row: &Observation, ignored: &[&str], cancelled: &dyn Fn()->bool) -> Result<String, RegistryError> {
    let mut value=json(row, cancelled)?;
    let object=value.as_object_mut().ok_or(Unavailable)?;
    if object.contains_key("__proto__") { return Err(Unavailable); }
    for key in ignored { object.remove(key); }
    canonicalize(&mut value, cancelled, &order)?;
    Ok(sha256_hex(value.to_string().as_bytes()))
}

fn canonicalize(value: &mut JsonValue, cancelled: &dyn Fn()->bool, compare: &dyn Fn(&str,&str)->Ordering) -> Result<(), RegistryError> {
    checkpoint(cancelled)?;
    if matches!(value, JsonValue::Number(_)) {
        let integer=value.as_i64().filter(|value| value.unsigned_abs()<=9_007_199_254_740_991).ok_or(Unavailable)?;
        *value=JsonValue::from(integer);
    } else if let Some(rows)=value.as_array_mut() {
        for row in rows { canonicalize(row,cancelled,compare)?; }
    } else if let Some(object)=value.as_object_mut() {
        let mut rows=Vec::with_capacity(object.len());
        while let Some(row)=object.pop_member() { rows.push(row); }
        rows.sort_unstable_by(|(left,_),(right,_)| compare(left,right));
        for (key,mut row) in rows {
            canonicalize(&mut row,cancelled,compare)?;
            object.insert_unique(key,row).map_err(|_|Invalid)?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
