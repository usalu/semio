//! 📦️ Non-authorizing mixed bundle envelope checked against grouped package data.

use std::collections::{BTreeMap, BTreeSet};
use serde::Deserialize;
use serde_json::Value;
use crate::{append_document_open_catalog_field, decode_digest, valid_identity, valid_package_id};
use crate::schema::{group_package::CheckedTrustedBundleGroupedPackageV1, TrustedBundleIdentityV1, TrustedBundleOpenTargetV1, TrustedBundlePackageV1, TrustedBundleProfileV1};

/// 🧬️ The mixed envelope schema. The live loader accepts only the separate singleton schema.
pub const TRUSTED_BUNDLE_MIXED_SCHEMA_V1: &str = include_str!("🔣️.json");

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Envelope { schema_version: u32, profiles: Vec<TrustedBundleProfileV1>, packages: Vec<Value> }

/// 🛂️ An envelope verdict only; profile generation and physical asset custody remain unverified.
pub struct CheckedMixedBundleCandidateV1 { profiles: Vec<TrustedBundleProfileV1>, packages: Vec<Value>, value: Value }

impl CheckedMixedBundleCandidateV1 {
    /// 📋️ Profiles whose closure and target membership were checked.
    pub fn profiles(&self) -> &[TrustedBundleProfileV1] { &self.profiles }
    /// 📦️ Closed package records in bundle order.
    pub fn packages(&self) -> &[Value] { &self.packages }
}

struct Metadata { identity: TrustedBundleIdentityV1, dependencies: Vec<TrustedBundleIdentityV1>, targets: Vec<TrustedBundleOpenTargetV1> }
fn identity(value: &TrustedBundleIdentityV1) -> bool {
    valid_identity(&value.plugin_id) && valid_package_id(&value.package_id) && valid_identity(&value.version) && semio_framework::Version::parse(&value.version).is_ok()
}
fn digest(closure: &[TrustedBundleIdentityV1]) -> Result<String, &'static str> {
    let mut bytes = b"semio/hub/trusted-profile-selected-closure/v1\0".to_vec();
    bytes.extend_from_slice(&u32::try_from(closure.len()).map_err(|_| "closure count")?.to_be_bytes());
    for row in closure { for value in [&row.plugin_id, &row.package_id, &row.version] { append_document_open_catalog_field(&mut bytes, value.as_bytes()).map_err(|_| "closure field")?; } }
    Ok(semio_framework_hash::sha256_hex(&bytes))
}

/// 🔍️ Checks envelope shape, exact grouped data, canonical closure, dependency order and targets.
/// This candidate is not a verified catalog: callers must independently verify every singleton,
/// every grouped asset and module, and a versioned mixed profile-generation commitment.
pub fn read_checked_mixed_bundle_candidate_v1(bytes: &[u8], groups: &[CheckedTrustedBundleGroupedPackageV1]) -> Result<CheckedMixedBundleCandidateV1, &'static str> {
    if u64::try_from(bytes.len()).map_err(|_| "mixed bundle size")? > crate::TRUSTED_BUNDLE_MAX_BYTES { return Err("mixed bundle size"); }
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "mixed bundle JSON")?;
    let envelope: Envelope = serde_json::from_value(value.clone()).map_err(|_| "closed mixed bundle")?;
    if envelope.schema_version != 5 || envelope.packages.is_empty() || envelope.packages.len() > 4096 || envelope.profiles.is_empty() || envelope.profiles.len() > 256 || groups.is_empty() { return Err("mixed bundle version or size"); }
    let mut seen_groups = BTreeSet::new(); let mut plugins = BTreeMap::new(); let mut package_ids = BTreeSet::new(); let mut metadata = Vec::new();
    for (index, row) in envelope.packages.iter().enumerate() {
        if row.get("group").is_some() {
            let matching = groups.iter().enumerate().filter(|(_, group)| group.evidence() == row).map(|(i, _)| i).collect::<Vec<_>>();
            if matching.len() != 1 || !seen_groups.insert(matching[0]) { return Err("mixed grouped package evidence"); }
        } else { let _: TrustedBundlePackageV1 = serde_json::from_value(row.clone()).map_err(|_| "closed singleton package")?; }
        let text = |name| row.get(name).and_then(Value::as_str).map(str::to_owned).ok_or("package identity");
        let id = TrustedBundleIdentityV1 { plugin_id: text("pluginId")?, package_id: text("packageId")?, version: text("version")? };
        if !identity(&id) || plugins.insert(id.plugin_id.clone(), index).is_some() || !package_ids.insert(id.package_id.clone()) { return Err("duplicate or invalid package identity"); }
        let dependencies: Vec<TrustedBundleIdentityV1> = serde_json::from_value(row.get("dependencies").cloned().ok_or("dependencies")?).map_err(|_| "dependencies")?;
        let targets: Vec<TrustedBundleOpenTargetV1> = serde_json::from_value(row.get("openTargets").cloned().ok_or("targets")?).map_err(|_| "targets")?;
        if dependencies.len() > 256 || targets.len() > 1024 || dependencies.iter().any(|d| !identity(d) || d.plugin_id == id.plugin_id) || dependencies.iter().collect::<BTreeSet<_>>().len() != dependencies.len() { return Err("package dependencies or targets"); }
        metadata.push(Metadata { identity: id, dependencies, targets });
    }
    if seen_groups.len() != groups.len() { return Err("unused grouped package evidence"); }
    let mut names = BTreeSet::new();
    for profile in &envelope.profiles {
        if !valid_identity(&profile.id) || !names.insert(&profile.id) || profile.selected_closure.is_empty() || profile.selected_closure.len() > 4096 || profile.open_targets.is_empty() || profile.open_targets.len() > 1024 || decode_digest(&profile.generation_id, "generation").map_err(|_| "generation")? == [0; 32] || digest(&profile.selected_closure)? != profile.selected_closure_sha256 { return Err("profile identity or closure digest"); }
        let mut closure = BTreeSet::new(); let mut prior = None;
        for id in &profile.selected_closure {
            if !identity(id) || prior.is_some_and(|p: &str| p >= id.plugin_id.as_str()) { return Err("closure order"); }
            prior = Some(id.plugin_id.as_str());
            let index = *plugins.get(&id.plugin_id).ok_or("closure package")?;
            if metadata[index].identity != *id || !closure.insert(index) { return Err("closure identity"); }
        }
        let mut pending = closure.clone();
        while !pending.is_empty() {
            let ready = pending.iter().copied().filter(|i| metadata[*i].dependencies.iter().all(|d| plugins.get(&d.plugin_id).is_some_and(|j| closure.contains(j) && metadata[*j].identity == *d && !pending.contains(j)))).collect::<Vec<_>>();
            if ready.is_empty() { return Err("dependency closure or cycle"); }
            for index in ready { pending.remove(&index); }
        }
        let mut targets = BTreeSet::new();
        for selection in &profile.open_targets {
            let index = *plugins.get(&selection.package.plugin_id).ok_or("target package")?;
            let target = &selection.target;
            if !closure.contains(&index) || metadata[index].identity != selection.package || !metadata[index].targets.contains(target) || !targets.insert((index, &target.artifact_kind, &target.artifact_schema, &target.surface_id, target.role as u8)) { return Err("profile target membership"); }
        }
    }
    Ok(CheckedMixedBundleCandidateV1 { profiles: envelope.profiles, packages: envelope.packages, value })
}

#[path = "🔏️generation/🦀️.rs"]
pub mod generation;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
