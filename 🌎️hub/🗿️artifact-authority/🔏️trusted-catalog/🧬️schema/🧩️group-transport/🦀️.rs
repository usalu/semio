//! 🚚️ Isolated grouped-asset transport projection, checked against retained factory evidence.

use std::collections::{BTreeMap, BTreeSet};
use directory::os_component_receipt::ComponentReceiptV1;
use serde::Deserialize;
use serde_json::Value;
use crate::schema::{TrustedBundleBrowserActorV1, TrustedBundleComponentV1, TrustedBundleFileV1};
use super::factory_roster::CheckedTrustedReleaseFactoryRosterV1;

/// 🧬️ The shared language-neutral transport contract.
pub const TRUSTED_RELEASE_GROUP_TRANSPORT_SCHEMA_V1: &str = include_str!("🔣️.json");

/// 🧱️ The immutable bundle assets of one checked factory.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TrustedReleaseTransportFactoryV1 {
    component: String,
    package: String,
    apps: Vec<String>,
    component_file: TrustedBundleComponentV1,
    descriptor_file: TrustedBundleFileV1,
    receipt: ComponentReceiptV1,
    browser_actor: TrustedBundleBrowserActorV1,
}

impl TrustedReleaseTransportFactoryV1 {
    /// 🏷️ The selected component identity.
    pub fn component(&self) -> &str { &self.component }
    /// 📦️ The selected Cargo package identity.
    pub fn package(&self) -> &str { &self.package }
    /// 🎯️ The source-authored apps owned by this member, in declaration order.
    pub fn apps(&self) -> &[String] { &self.apps }
    /// 📦️ The bound component bundle file.
    pub fn component_file(&self) -> &TrustedBundleComponentV1 { &self.component_file }
    /// 🧬️ The factory's semantic descriptor bundle file.
    pub fn descriptor_file(&self) -> &TrustedBundleFileV1 { &self.descriptor_file }
    /// 🧾️ The release component receipt.
    pub fn receipt(&self) -> &ComponentReceiptV1 { &self.receipt }
    /// 🎭️ The source-bound browser actor.
    pub fn browser_actor(&self) -> &TrustedBundleBrowserActorV1 { &self.browser_actor }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Transport {
    version: u8,
    source_cut_digest: String,
    plugin_id: String,
    package_id: String,
    descriptor: TrustedBundleFileV1,
    codec_owner: String,
    factories: Vec<TrustedReleaseTransportFactoryV1>,
}

/// 🔐️ An immutable transport verdict, not source or artifact custody.
#[derive(Clone, Debug)]
pub struct CheckedTrustedReleaseGroupTransportV1 { transport: Transport, value: Value, evidence: Vec<Value>, by_app: BTreeMap<String, usize>, codec: usize }

impl CheckedTrustedReleaseGroupTransportV1 {
    /// 🔌️ The verified plugin identity.
    pub fn plugin_id(&self) -> &str { &self.transport.plugin_id }
    /// 📦️ The verified package identity.
    pub fn package_id(&self) -> &str { &self.transport.package_id }
    /// 🌳️ The authenticated source-cut identity.
    pub fn source_cut_digest(&self) -> &str { &self.transport.source_cut_digest }
    /// 🧱️ The verified factories in authored order.
    pub fn factories(&self) -> &[TrustedReleaseTransportFactoryV1] { &self.transport.factories }
    /// 🎯️ The unique asset factory for an authored app.
    pub fn factory_for_app(&self, app: &str) -> Option<&TrustedReleaseTransportFactoryV1> { self.by_app.get(app).and_then(|index| self.transport.factories.get(*index)) }
    /// 🗜️ The explicit codec factory.
    pub fn codec_owner(&self) -> &TrustedReleaseTransportFactoryV1 { &self.transport.factories[self.codec] }
    /// 🧬️ The independently observed merged descriptor file.
    pub fn descriptor(&self) -> &TrustedBundleFileV1 { &self.transport.descriptor }
    pub(crate) fn factory_evidence_for_app(&self, app: &str) -> Option<&Value> { self.by_app.get(app).and_then(|index| self.evidence.get(*index)) }
    pub(crate) fn evidence(&self) -> &Value { &self.value }
}

fn relative_path(value: &str) -> bool { !value.is_empty() && value.encode_utf16().count() <= 256 && !value.starts_with('/') && !value.chars().any(|ch| ch == '\\' || ch == ':' || ch.is_control()) && value.split('/').all(|part| !part.is_empty() && part != "." && part != "..") }
fn same_file(left: &TrustedBundleFileV1, right: &TrustedBundleFileV1) -> bool { left.path == right.path && left.byte_length == right.byte_length && left.sha256 == right.sha256 }

/// 🛂️ Checks a grouped transport against held factory evidence and independently observed merged descriptor bytes.
pub fn read_trusted_release_group_transport_v1(value: Value, roster: &CheckedTrustedReleaseFactoryRosterV1, descriptor: &TrustedBundleFileV1) -> Result<CheckedTrustedReleaseGroupTransportV1, &'static str> {
    let rows = value.get("factories").and_then(Value::as_array).ok_or("factory transport roster")?;
    if rows.len() != roster.members().len() { return Err("factory transport count"); }
    for (index, row) in rows.iter().enumerate() {
        let observed = roster.member_evidence(index).ok_or("observed factory evidence")?;
        for (transport, evidence) in [("component", "component"), ("package", "package"), ("apps", "apps"), ("componentFile", "componentFile"), ("descriptorFile", "descriptorFile"), ("receipt", "receipt"), ("browserActor", "actor")] {
            if row.get(transport).is_none() || row.get(transport) != observed.get(evidence) { return Err("factory transport differs from observed evidence"); }
        }
    }
    let evidence = rows.to_vec();
    let checked_value = value.clone();
    let transport: Transport = serde_json::from_value(value).map_err(|_| "closed grouped transport")?;
    if transport.version != 1 || transport.source_cut_digest != roster.source_cut_digest() || transport.plugin_id != roster.plugin_id() || transport.package_id != roster.package_id() || transport.codec_owner != roster.codec_owner().component() || transport.descriptor.sha256 != roster.descriptor_sha256() || !same_file(&transport.descriptor, descriptor) || !relative_path(&transport.descriptor.path) || !(1..=4_194_304).contains(&transport.descriptor.byte_length) { return Err("group transport identity"); }
    let mut paths = BTreeSet::new(); paths.insert(transport.descriptor.path.to_ascii_lowercase());
    let mut by_app = BTreeMap::new(); let mut codec = None;
    for (index, factory) in transport.factories.iter().enumerate() {
        let declared = &roster.members()[index]; if factory.component != declared.component() || factory.package != declared.package() || factory.apps.as_slice() != declared.apps() { return Err("transported source declaration"); }
        if factory.component == transport.codec_owner { codec = Some(index); }
        for app in &factory.apps { if by_app.insert(app.clone(), index).is_some() { return Err("ambiguous transported app"); } }
        let actor = factory.browser_actor.file().ok_or("closed transported actor")?;
        for path in [&factory.component_file.path, &factory.descriptor_file.path, &actor.path] { if !relative_path(path) || !paths.insert(path.to_ascii_lowercase()) { return Err("colliding transported bundle path"); } }
    }
    Ok(CheckedTrustedReleaseGroupTransportV1 { transport, value: checked_value, evidence, by_app, codec: codec.ok_or("transport codec owner")? })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[path = "🔏️owner/🦀️.rs"]
pub mod owner;
