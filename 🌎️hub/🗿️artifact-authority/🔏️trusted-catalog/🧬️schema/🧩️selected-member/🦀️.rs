//! 🎯️ Closed selected-member data checked against a previously verified group transport.

use serde::Deserialize;
use serde_json::Value;
use crate::schema::{group_transport::{owner::{durable::trusted_release_group_durable_owner_digest_v1, trusted_release_group_owner_digest_v1}, CheckedTrustedReleaseGroupTransportV1, TrustedReleaseTransportFactoryV1}, TrustedBundleFileV1};

/// 🧬️ The shared language-neutral selected-member contract.
pub const TRUSTED_RELEASE_SELECTED_MEMBER_SCHEMA_V1: &str = include_str!("🔣️.json");

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Selection { version: u8, group_owner_sha256: String, group_evidence_sha256: String, group_descriptor: TrustedBundleFileV1, selected_app: String, member: Value }

/// 🔐️ An immutable data verdict; the enclosing caller must retain the actual artifact custody.
#[derive(Clone, Debug)]
pub struct CheckedTrustedReleaseSelectedMemberV1 { group_owner_sha256: String, group_evidence_sha256: String, group_descriptor: TrustedBundleFileV1, app: String, member: TrustedReleaseTransportFactoryV1 }

impl CheckedTrustedReleaseSelectedMemberV1 {
    /// 🏠️ The durable identity of the complete verified group.
    pub fn group_owner_sha256(&self) -> &str { &self.group_owner_sha256 }
    /// 🔏️ The exact cut and asset evidence identity.
    pub fn group_evidence_sha256(&self) -> &str { &self.group_evidence_sha256 }
    /// 🧬️ The merged group descriptor, distinct from the selected member descriptor.
    pub fn group_descriptor(&self) -> &TrustedBundleFileV1 { &self.group_descriptor }
    /// 🎯️ The source-authored selected app.
    pub fn app(&self) -> &str { &self.app }
    /// 🧱️ The unique verified member that owns the app.
    pub fn member(&self) -> &TrustedReleaseTransportFactoryV1 { &self.member }
}

/// 🛂️ Resolves the selected app from the checked group and requires every supplied proof field to match.
pub fn read_trusted_release_selected_member_v1(value: Value, group: &CheckedTrustedReleaseGroupTransportV1) -> Result<CheckedTrustedReleaseSelectedMemberV1, &'static str> {
    let selection: Selection = serde_json::from_value(value).map_err(|_| "closed selected member")?;
    let descriptor = group.descriptor();
    if selection.version != 1 || selection.group_owner_sha256 != trusted_release_group_durable_owner_digest_v1(group)? || selection.group_evidence_sha256 != trusted_release_group_owner_digest_v1(group)? || selection.group_descriptor.path != descriptor.path || selection.group_descriptor.byte_length != descriptor.byte_length || selection.group_descriptor.sha256 != descriptor.sha256 { return Err("selected group identity"); }
    let expected = group.factory_evidence_for_app(&selection.selected_app).ok_or("selected app")?;
    if &selection.member != expected { return Err("selected member evidence"); }
    let member = group.factory_for_app(&selection.selected_app).ok_or("selected app")?.clone();
    Ok(CheckedTrustedReleaseSelectedMemberV1 { group_owner_sha256: selection.group_owner_sha256, group_evidence_sha256: selection.group_evidence_sha256, group_descriptor: selection.group_descriptor, app: selection.selected_app, member })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
