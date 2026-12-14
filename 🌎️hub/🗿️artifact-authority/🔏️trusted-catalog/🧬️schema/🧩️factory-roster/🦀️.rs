//! 🧩️ Data-only projection of the trusted release factory roster schema.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path};
use directory::os_component_receipt::{ComponentProfileV1, ComponentReceiptV1};
use directory::os_directory::schema::DocumentBrowserActorSourceV1;
use serde::Deserialize;
use serde_json::Value;
use crate::schema::{TrustedBundleBrowserActorV1, TrustedBundleComponentV1, TrustedBundleFileV1};

/// 🧬️ The shared language-neutral contract document.
pub const TRUSTED_RELEASE_FACTORY_ROSTER_SCHEMA_V1: &str = include_str!("🔣️.json");

/// 🧾️ Independent source declarations and observed production facts supplied by the owning caller.
#[derive(Clone, Debug)]
pub struct TrustedReleaseFactoryExpectationV1 {
    pub source_cut_digest: String,
    pub plugin_id: String,
    pub package_id: String,
    pub descriptor_sha256: String,
    pub codec_owner: String,
    pub apps: Vec<String>,
    pub members: Vec<Value>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct OriginalArtifact { path: Option<String>, sha256: String, byte_length: u64 }

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CompilerReference { version: u8, mode: String, kind: String, pass: String, receipt_sha256: String, index_sha256: String, original_artifact: Option<OriginalArtifact> }

/// 🧱️ One immutable factory whose evidence was checked against its independently supplied expectation.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TrustedReleaseFactoryMemberV1 {
    component: String,
    package: String,
    crate_path: String,
    apps: Vec<String>,
    source_cut_digest: String,
    model_generation: String,
    component_file: TrustedBundleComponentV1,
    descriptor_file: TrustedBundleFileV1,
    receipt: ComponentReceiptV1,
    compiler: CompilerReference,
    actor: TrustedBundleBrowserActorV1,
    actor_producer_sha256: String,
}

impl TrustedReleaseFactoryMemberV1 {
    /// 🏷️ The declared component that owns this member's apps.
    pub fn component(&self) -> &str { &self.component }
    /// 📦️ The selected Cargo package.
    pub fn package(&self) -> &str { &self.package }
    /// 📂️ The selected source crate path.
    pub fn crate_path(&self) -> &str { &self.crate_path }
    /// 📋️ The exact source-declared app order.
    pub fn apps(&self) -> &[String] { &self.apps }
    /// 📦️ The bundle-relative component file and its two digests.
    pub fn component_file(&self) -> &TrustedBundleComponentV1 { &self.component_file }
    /// 🧬️ The bundle-relative semantic descriptor file.
    pub fn descriptor_file(&self) -> &TrustedBundleFileV1 { &self.descriptor_file }
    /// 🧾️ The bound canonical release component receipt.
    pub fn receipt(&self) -> &ComponentReceiptV1 { &self.receipt }
    /// 🎭️ The source-bound closed browser actor.
    pub fn actor(&self) -> &TrustedBundleBrowserActorV1 { &self.actor }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Roster {
    version: u8,
    source_cut_digest: String,
    plugin_id: String,
    package_id: String,
    descriptor_sha256: String,
    codec_owner: String,
    members: Vec<TrustedReleaseFactoryMemberV1>,
}

/// 🔐️ An immutable data verdict; this type does not issue source or artifact custody.
#[derive(Clone, Debug)]
pub struct CheckedTrustedReleaseFactoryRosterV1 { roster: Roster, evidence: Vec<Value>, by_app: BTreeMap<String, usize>, codec: usize }

impl CheckedTrustedReleaseFactoryRosterV1 {
    /// 🎯️ The unique component declared for this app.
    pub fn factory_for_app(&self, app: &str) -> Option<&TrustedReleaseFactoryMemberV1> { self.by_app.get(app).and_then(|index| self.roster.members.get(*index)) }
    /// 🗜️ The explicitly declared codec owner.
    pub fn codec_owner(&self) -> &TrustedReleaseFactoryMemberV1 { &self.roster.members[self.codec] }
    /// 📚️ The checked source order of the factories.
    pub fn members(&self) -> &[TrustedReleaseFactoryMemberV1] { &self.roster.members }
    /// 📸️ The retained source-cut identity.
    pub fn source_cut_digest(&self) -> &str { &self.roster.source_cut_digest }
    /// 🏷️ The selected plugin identity.
    pub fn plugin_id(&self) -> &str { &self.roster.plugin_id }
    /// 📦️ The selected package identity.
    pub fn package_id(&self) -> &str { &self.roster.package_id }
    /// 🧬️ The separately verified merged descriptor digest.
    pub fn descriptor_sha256(&self) -> &str { &self.roster.descriptor_sha256 }
    pub(crate) fn member_evidence(&self, index: usize) -> Option<&Value> { self.evidence.get(index) }
}

fn units(value: &str) -> usize { value.encode_utf16().count() }
fn bounded(value: &str, max: usize) -> bool { !value.is_empty() && units(value) <= max }
fn digest(value: &str, size: usize) -> bool { value.len() == size && value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) }
fn relative_path(value: &str) -> bool { bounded(value, 256) && !value.starts_with('/') && !value.chars().any(|ch| ch == '\\' || ch == ':' || ch.is_control()) && value.split('/').all(|part| !part.is_empty() && part != "." && part != "..") }
fn absolute_path(value: &str) -> bool { bounded(value, 1024) && Path::new(value).is_absolute() && !value.split(['/', '\\']).any(|part| part == "." || part == "..") && !Path::new(value).components().any(|part| matches!(part, Component::CurDir | Component::ParentDir)) }
fn original_artifact_present(value: &Value) -> bool { value.get("compiler").and_then(Value::as_object).is_some_and(|compiler| compiler.contains_key("originalArtifact")) }

/// 🛂️ Checks the source roster against separately observed release evidence, without minting custody.
pub fn read_trusted_release_factory_roster_v1(value: Value, expected: &TrustedReleaseFactoryExpectationV1) -> Result<CheckedTrustedReleaseFactoryRosterV1, &'static str> {
    read_roster_v1(value, expected, true)
}

pub(crate) fn read_published_release_factory_roster_v1(value: Value, expected: &TrustedReleaseFactoryExpectationV1) -> Result<CheckedTrustedReleaseFactoryRosterV1, &'static str> {
    read_roster_v1(value, expected, false)
}

fn read_roster_v1(value: Value, expected: &TrustedReleaseFactoryExpectationV1, physical_compiler_path: bool) -> Result<CheckedTrustedReleaseFactoryRosterV1, &'static str> {
    let rows = value.get("members").and_then(Value::as_array).ok_or("factory members")?;
    if rows.len() != expected.members.len() || rows.iter().zip(&expected.members).any(|(actual, observed)| actual != observed || !original_artifact_present(actual) || (!physical_compiler_path && actual.get("compiler").and_then(|v| v.get("originalArtifact")).and_then(Value::as_object).is_some_and(|v| v.contains_key("path")))) { return Err("observed factory evidence"); }
    let evidence = rows.to_vec();
    let roster: Roster = serde_json::from_value(value).map_err(|_| "closed factory roster")?;
    if roster.version != 1 || !digest(&roster.source_cut_digest, 64) || !digest(&roster.descriptor_sha256, 64) || !bounded(&roster.plugin_id, 128) || !bounded(&roster.package_id, 256) || !bounded(&roster.codec_owner, 128) || roster.members.is_empty() || roster.members.len() > 64 || roster.source_cut_digest != expected.source_cut_digest || roster.plugin_id != expected.plugin_id || roster.package_id != expected.package_id || roster.descriptor_sha256 != expected.descriptor_sha256 || roster.codec_owner != expected.codec_owner { return Err("source and group identity"); }
    let mut components = BTreeSet::new(); let mut packages = BTreeSet::new(); let mut bases = BTreeSet::new(); let mut paths = BTreeSet::new(); let mut bundle_paths = BTreeSet::new(); let mut by_app = BTreeMap::new(); let mut codec = None;
    for (index, row) in roster.members.iter().enumerate() {
        if !bounded(&row.component, 128) || !bounded(&row.package, 256) || !relative_path(&row.crate_path) || !digest(&row.model_generation, 24) || !digest(&row.actor_producer_sha256, 64) || row.source_cut_digest != roster.source_cut_digest || row.apps.is_empty() || !components.insert(row.component.clone()) || !packages.insert(row.package.clone()) || !bases.insert(row.package.replace('-', "_")) || !paths.insert(row.crate_path.clone()) { return Err("factory identity"); }
        if row.component == roster.codec_owner { codec = Some(index); }
        for app in &row.apps { if !bounded(app, 256) || by_app.insert(app.clone(), index).is_some() { return Err("ambiguous app"); } }
        let receipt = &row.receipt; receipt.validate().map_err(|_| "component receipt")?;
        if receipt.profile != ComponentProfileV1::Release || receipt.plugin_id != roster.plugin_id || receipt.package_id != roster.package_id { return Err("release component identity"); }
        let component = &row.component_file; let descriptor = &row.descriptor_file;
        if !relative_path(&component.path) || !relative_path(&descriptor.path) || !bundle_paths.insert(component.path.to_ascii_lowercase()) || !bundle_paths.insert(descriptor.path.to_ascii_lowercase()) || !(1..=1_073_741_824).contains(&component.byte_length) || !(1..=4_194_304).contains(&descriptor.byte_length) || !digest(&component.sha256, 64) || !digest(&component.blake3, 64) || !digest(&descriptor.sha256, 64) || component.sha256 != receipt.wasm_sha256 || component.byte_length != receipt.wasm_bytes || descriptor.sha256 != receipt.semantic_descriptor_sha256 { return Err("bundle component and descriptor binding"); }
        let compiler = &row.compiler; let original = compiler.original_artifact.as_ref().ok_or("component compiler artifact")?;
        let valid_path = if physical_compiler_path { original.path.as_deref().is_some_and(absolute_path) } else { original.path.is_none() };
        if compiler.version != 1 || compiler.mode != "release" || compiler.kind != "component" || !bounded(&compiler.pass, 128) || !compiler.pass.bytes().all(|ch| ch.is_ascii_alphanumeric() || b"._:-".contains(&ch)) || !digest(&compiler.receipt_sha256, 64) || !digest(&compiler.index_sha256, 64) || !valid_path || !digest(&original.sha256, 64) || original.sha256 != receipt.wasm_sha256 || original.byte_length != receipt.wasm_bytes || !(1..=536_870_912).contains(&original.byte_length) { return Err("compiler component binding"); }
        row.actor.validate(DocumentBrowserActorSourceV1 { component_sha256: &receipt.wasm_sha256, descriptor_byte_sha256: &receipt.semantic_descriptor_sha256 }, "wasm").map_err(|_| "closed actor binding")?;
        let actor = row.actor.file().ok_or("closed actor")?; if !relative_path(&actor.path) || !bundle_paths.insert(actor.path.to_ascii_lowercase()) { return Err("actor path"); }
    }
    let expected_apps: BTreeSet<_> = expected.apps.iter().cloned().collect();
    if expected_apps.len() != expected.apps.len() || expected_apps != by_app.keys().cloned().collect() { return Err("incomplete app roster"); }
    Ok(CheckedTrustedReleaseFactoryRosterV1 { roster, evidence, by_app, codec: codec.ok_or("codec owner")? })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
