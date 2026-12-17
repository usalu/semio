//! 📇️ Captures and validates the Original build owner registry without admitting graph generation storage.

use semio_framework_filesystem_workspace::{EntryFacts, Error, ErrorKind, IndexedRead, Workspace};
use semio_framework_schema_validator::{JsonBufferBounds, JsonValue, OwnedJsonSchemaValidator, SchemaError, parse_bounded_buffer};
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

#[path = "../../🔐️authority/📋️sources/🦀️.rs"]
pub mod source;

const OWNER_SCHEMA: &str = include_str!("../../../🧬️schema/📋️owners.json");
const GENERATION_SCHEMA: &str = include_str!("../../🕰️generations/🧬️schema/🔣️.json");
const OBSERVATION_SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
const PATH_PATTERN: &str = r"^(?!/)(?!.*(?:^|/)\.\.(?:/|$))(?!.*\\)(?!.*\u0000).+$";

struct Law {
    validator: OwnedJsonSchemaValidator,
    format: JsonValue,
    file: String,
    maximum: u64,
    ancestors: usize,
}

static LAW: LazyLock<Law> = LazyLock::new(|| {
    let source = |text: &str| decode(text, text.len(), &|| false).expect("registry source schema");
    let observation = source(OBSERVATION_SCHEMA);
    let mut schema = source(OWNER_SCHEMA);
    let properties = schema.as_object_mut().unwrap().get_mut("properties").unwrap().as_object_mut().unwrap();
    let owner = properties.get_mut("owners").unwrap().as_object_mut().unwrap().get_mut("items").unwrap().as_object_mut().unwrap().get_mut("properties").unwrap().as_object_mut().unwrap();
    for field in ["packages","nativeRoots"] {
        assert_eq!(owner.get_mut(field).unwrap().as_object_mut().unwrap().remove("uniqueItems").and_then(|value|value.as_bool()),Some(true));
    }
    let provider = properties.get_mut("catalogProviders").unwrap().as_object_mut().unwrap().get_mut("items").unwrap().as_object_mut().unwrap().get_mut("properties").unwrap().as_object_mut().unwrap();
    assert_eq!(provider.get_mut("consumerRoots").unwrap().as_object_mut().unwrap().remove("uniqueItems").and_then(|value|value.as_bool()),Some(true));
    let path = schema.as_object_mut().unwrap().get_mut("$defs").unwrap().as_object_mut().unwrap().get_mut("Path").unwrap().as_object_mut().unwrap();
    assert_eq!(path.remove("pattern").unwrap().as_str(),Some(PATH_PATTERN));
    let generation = source(GENERATION_SCHEMA);
    let format = generation["definitions"]["Identity"]["const"].clone();
    assert!(format.as_str().is_some());
    let policy = &observation["definitions"]["Policy"]["const"];
    Law {
        validator: OwnedJsonSchemaValidator::compile_value(&schema).expect("owner registry schema"),
        format,
        file: policy["file"].as_str().unwrap().into(),
        maximum: policy["maximumBytes"].as_u64().unwrap(),
        ancestors: policy["maximumAncestors"].as_u64().unwrap() as usize,
    }
});

/// 🚦️ Reports a refused, missing or interrupted registry source observation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegistryError { Missing, Unavailable, Changed, Invalid, Cancelled }

use RegistryError::{Cancelled, Changed, Invalid, Missing, Unavailable};
type Physical = ((u64,u64),u32);

/// 🧷️ A bound physical registry revision and its validated graph generation identity.
#[derive(Debug)]
pub struct RegistryAuthority {
    root: PathBuf,
    ancestry: Vec<Physical>,
    file: EntryFacts,
    identity: String,
    source_digest: String,
}

impl RegistryAuthority {
    /// 📖️ Reads a bounded single-link registry after establishing its original physical ancestry.
    pub fn capture(workspace: &Path,cancelled: &dyn Fn()->bool) -> Result<Self,RegistryError> {
        Self::capture_with(workspace,None,cancelled).map(|(authority,_)|authority)
    }

    /// 🗃️ Captures the same authority while remembering the validated identity under the stat fingerprint of the registry file, so an unchanged settled registry is neither read nor parsed again.
    pub fn capture_remembered(workspace: &Path, observations: &Path, cancelled: &dyn Fn()->bool) -> Result<Self,RegistryError> {
        let _memo=source::memo::Scope::open(observations,workspace);
        Self::capture_with(workspace,None,cancelled).map(|(authority,_)|authority)
    }

    /// 🎯️ Looks up one manifest in the same physically observed, fully validated owner registry.
    pub fn capture_for_owner(workspace:&Path, owner:Option<&str>, cancelled:&dyn Fn()->bool) -> Result<(Self,Option<String>),RegistryError> {
        Self::capture_with(workspace,Some(owner),cancelled)
    }

    fn capture_with(workspace:&Path, selection:Option<Option<&str>>, cancelled:&dyn Fn()->bool) -> Result<(Self,Option<String>),RegistryError> {
        let owner=selection.flatten();
        let ancestry = ancestry(workspace,cancelled)?;
        let directory = Workspace::new(workspace).map_err(observation_error)?;
        if Some(&directory_facts(&directory,cancelled)?) != ancestry.first() { return Err(Changed); }
        let file = file(&directory,cancelled)?;
        let remembered = if selection.is_none() { source::memo::digest(&LAW.file,&file).zip(source::memo::imports(&LAW.file,&file).and_then(|list|list.into_iter().next())) } else { None };
        let (identity,source_digest,manifest) = match remembered {
            Some((digest,identity)) => (identity,digest,None),
            None => {
                let mut bytes = Vec::with_capacity(file.byte_length() as usize);
                let actual = directory.observe_entry_bytes(&LAW.file,LAW.maximum,&file,cancelled,&mut |part|bytes.extend_from_slice(part)).map_err(observation_error)?;
                if actual != IndexedRead::Observed { return Err(Changed); }
                let text = std::str::from_utf8(&bytes).map_err(|_|Invalid)?;
                let (identity,manifest) = identity_for_owner(text,owner,cancelled)?;
                let digest = semio_framework_hash::sha256_hex(&bytes);
                if selection.is_none() { source::memo::remember(&LAW.file,&file,&digest,Some(&[identity.clone()])); }
                (identity,digest,manifest)
            }
        };
        let authority = Self { root:workspace.into(), ancestry, file, identity, source_digest };
        authority.recheck(cancelled)?;
        Ok((authority,manifest))
    }


    /// 📂️ Reads the source coordinates of owners under the already authenticated registry revision.
    pub fn declared_registry(&self, cancelled: &dyn Fn() -> bool) -> Result<(DeclaredRegistry, Workspace), RegistryError> {
        self.recheck(cancelled)?;
        let directory = Workspace::new(&self.root).map_err(observation_error)?;
        if Some(&directory_facts(&directory,cancelled)?) != self.ancestry.first() { return Err(Changed); }
        let mut bytes = Vec::with_capacity(self.file.byte_length() as usize);
        let observation = directory.observe_entry_bytes(&LAW.file, LAW.maximum, &self.file, cancelled, &mut |part| bytes.extend_from_slice(part)).map_err(observation_error)?;
        if observation != IndexedRead::Observed || semio_framework_hash::sha256_hex(&bytes) != self.source_digest { return Err(Changed); }
        let text = std::str::from_utf8(&bytes).map_err(|_| Invalid)?;
        let data = decode(text, LAW.maximum as usize, cancelled)?;
        let mut provider_roots = BTreeSet::new();
        for row in data["catalogProviders"].as_array().ok_or(Invalid)? {
            checkpoint(cancelled)?;
            provider_roots.insert(string(row,"ownerRoot")?.to_owned());
            for root in row["consumerRoots"].as_array().ok_or(Invalid)? {
                checkpoint(cancelled)?;
                provider_roots.insert(root.as_str().ok_or(Invalid)?.to_owned());
            }
        }
        let mut owners = BTreeMap::new();
        for row in data["owners"].as_array().ok_or(Invalid)? {
            checkpoint(cancelled)?;
            let root = string(row,"root")?;
            let manifest = string(row,"manifest")?;
            if !manifest.ends_with("/📋️project.json") || !row["packages"].as_array().is_some_and(Vec::is_empty)
                || row["nativeRoots"].as_array().is_some_and(|roots| !roots.is_empty()) { continue; }
            owners.insert(string(row,"name")?.to_owned(), DeclaredOwner { root: root.into(), manifest: manifest.into() });
        }
        self.recheck(cancelled)?;
        Ok((DeclaredRegistry { owners, provider_roots }, directory))
    }

    /// 🪪️ Returns the digest shared with the retained owner's ordered provider identity.
    pub fn identity(&self) -> &str { &self.identity }

    /// 📌️ Identifies the complete physical owner registry bytes admitted to the command.
    pub fn source_digest(&self) -> &str { &self.source_digest }

    /// 🔁️ Requires the same registry entry and complete physical ancestry before accepting its held result.
    pub fn recheck(&self,cancelled: &dyn Fn()->bool) -> Result<(),RegistryError> {
        if ancestry(&self.root,cancelled)? != self.ancestry { return Err(Changed); }
        let directory = Workspace::new(&self.root).map_err(observation_error)?;
        let actual = file(&directory,cancelled)?;
        if actual != self.file || Some(&directory_facts(&directory,cancelled)?) != self.ancestry.first() { return Err(Changed); }
        checkpoint(cancelled)
    }
}


/// 🧭️ Registry coordinates for the bounded declaration-only planning path.
pub struct DeclaredRegistry {
    owners: BTreeMap<String, DeclaredOwner>,
    provider_roots: BTreeSet<String>,
}

/// 📄️ Identifies a declared owner and its workspace-relative project document.
pub struct DeclaredOwner { pub root: String, pub manifest: String }

impl DeclaredRegistry {
    /// 🔎️ Selects a literal declared project outside provider-owned and consumer roots.
    pub fn owner(&self, name: &str) -> Option<&DeclaredOwner> {
        let row = self.owners.get(name)?;
        if self.provider_roots.contains(".") || self.provider_roots.contains(&row.root)
            || row.root.match_indices('/').any(|(at, _)| self.provider_roots.contains(&row.root[..at])) { return None; }
        Some(row)
    }
}

fn checkpoint(cancelled: &dyn Fn()->bool) -> Result<(),RegistryError> {
    if cancelled() { Err(Cancelled) } else { Ok(()) }
}

fn observation_error(error: Error) -> RegistryError {
    if error.kind==ErrorKind::Cancelled { Cancelled } else { Unavailable }
}

fn ancestry(root: &Path,cancelled: &dyn Fn()->bool) -> Result<Vec<Physical>,RegistryError> {
    checkpoint(cancelled)?;
    if !root.is_absolute() || root.components().collect::<PathBuf>().as_os_str()!=root.as_os_str() { return Err(Unavailable); }
    let mut rows = Vec::new();
    for path in root.ancestors() {
        checkpoint(cancelled)?;
        if rows.len()==LAW.ancestors { return Err(Unavailable); }
        rows.push(ancestry_facts(path,cancelled)?);
    }
    Ok(rows)
}

#[cfg(unix)]
fn ancestry_facts(path: &Path,cancelled: &dyn Fn()->bool) -> Result<Physical,RegistryError> {
    use std::os::unix::fs::MetadataExt;
    let facts=std::fs::symlink_metadata(path).map_err(|_|Unavailable)?;
    checkpoint(cancelled)?;
    if !facts.is_dir() { return Err(Unavailable); }
    Ok(((facts.dev(),facts.ino()),facts.mode()))
}

#[cfg(not(unix))]
fn ancestry_facts(path: &Path,cancelled: &dyn Fn()->bool) -> Result<Physical,RegistryError> {
    let directory=Workspace::new(path).map_err(observation_error)?;
    directory_facts(&directory,cancelled)
}

fn directory_facts(directory: &Workspace,cancelled: &dyn Fn()->bool) -> Result<Physical,RegistryError> {
    let facts=directory.root_entry_facts(cancelled).map_err(observation_error)?;
    if !facts.directory { return Err(Unavailable); }
    Ok((facts.physical_identity(),facts.native_mode()))
}

fn file(directory: &Workspace,cancelled: &dyn Fn()->bool) -> Result<EntryFacts,RegistryError> {
    let row=directory.entry_facts(&LAW.file,cancelled).map_err(observation_error)?.ok_or(Missing)?;
    if row.directory||row.link_count()!=1||row.byte_length()>LAW.maximum { return Err(Unavailable); }
    Ok(row)
}

fn decode(text: &str,maximum: usize,cancelled: &dyn Fn()->bool) -> Result<JsonValue,RegistryError> {
    let interrupted=Cell::new(false);
    let raw=parse_bounded_buffer(text,JsonBufferBounds::for_bytes(maximum),&||{
        interrupted.set(interrupted.get()||cancelled());
        interrupted.get()
    });
    if interrupted.get() { return Err(Cancelled); }
    raw.map_err(|_|Invalid)
}

fn string<'a>(value: &'a JsonValue,key: &str)->Result<&'a str,RegistryError> {
    value[key].as_str().ok_or(Invalid)
}

fn path(value: &str) -> Result<&str,RegistryError> {
    if value.starts_with('/')||value.contains(['\\','\0','\n','\r','\u{2028}','\u{2029}'])||value.split('/').any(|segment|segment=="..") {
        return Err(Invalid);
    }
    Ok(value)
}

fn unique_strings(items: &[JsonValue],cancelled: &dyn Fn()->bool) -> Result<(),RegistryError> {
    let mut seen=BTreeSet::new();
    for item in items {
        checkpoint(cancelled)?;
        if !seen.insert(item.as_str().ok_or(Invalid)?) { return Err(Invalid); }
    }
    Ok(())
}

#[derive(PartialEq)]
struct Owner<'a> {
    root: &'a str,
    manifest: &'a str,
    packages: &'a [JsonValue],
    native_roots: &'a [JsonValue],
}

#[cfg(test)]
fn identity(text:&str,cancelled:&dyn Fn()->bool) -> Result<String,RegistryError> {
    identity_for_owner(text,None,cancelled).map(|(identity,_)|identity)
}

fn identity_for_owner(text:&str, selected:Option<&str>, cancelled:&dyn Fn()->bool) -> Result<(String,Option<String>),RegistryError> {
    let registry=decode(text,LAW.maximum as usize,cancelled)?;
    LAW.validator.validate_value_observing(&registry,&Default::default(),cancelled).map_err(|error|
        if matches!(error,SchemaError::Cancelled) { Cancelled } else { Invalid })?;
    let mut names=BTreeMap::new();
    let mut roots=BTreeSet::new();
    let mut packages=BTreeSet::new();
    for row in registry["owners"].as_array().ok_or(Invalid)? {
        checkpoint(cancelled)?;
        let name=string(row,"name")?;
        let root=path(string(row,"root")?)?;
        let manifest=path(string(row,"manifest")?)?;
        let owner=Owner{root,manifest,packages:row["packages"].as_array().ok_or(Invalid)?,
            native_roots:row["nativeRoots"].as_array().map(Vec::as_slice).unwrap_or_default()};
        if let Some(previous)=names.get(name) {
            if previous!=&owner { return Err(Invalid); }
            continue;
        }
        let relative=if root=="." { manifest } else { manifest.strip_prefix(root).and_then(|suffix|suffix.strip_prefix('/')).ok_or(Invalid)? };
        if !matches!(relative,"📋️project.json"|"Cargo.toml")||!roots.insert(root) { return Err(Invalid); }
        for item in owner.native_roots {
            checkpoint(cancelled)?;
            if !roots.insert(path(item.as_str().ok_or(Invalid)?)?) { return Err(Invalid); }
        }
        for item in owner.packages {
            checkpoint(cancelled)?;
            if !packages.insert(item.as_str().ok_or(Invalid)?) { return Err(Invalid); }
        }
        names.insert(name,owner);
    }
    let mut providers=Vec::new();
    for row in registry["catalogProviders"].as_array().ok_or(Invalid)? {
        checkpoint(cancelled)?;
        let roots=row["consumerRoots"].as_array().ok_or(Invalid)?;
        unique_strings(roots,cancelled)?;
        for root in roots { checkpoint(cancelled)?;path(root.as_str().ok_or(Invalid)?)?; }
        let owner_root=path(string(row,"ownerRoot")?)?;
        let source_path=path(string(row,"sourcePath")?)?;
        providers.push(JsonValue::Array(vec![owner_root.into(),source_path.into()]));
    }
    checkpoint(cancelled)?;
    let canonical=JsonValue::Array(vec![LAW.format.clone(),JsonValue::Array(providers)]).to_string();
    let manifest = selected.and_then(|name| names.get(name)).map(|owner| owner.manifest.to_owned());
    Ok((semio_framework_hash::sha256_hex(canonical.as_bytes()),manifest))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
