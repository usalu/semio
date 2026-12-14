//! 🔏️ Cross-language framing and SHA-256 identity of checked group transport data.

use super::{CheckedTrustedReleaseGroupTransportV1, TrustedBundleBrowserActorV1, TrustedBundleComponentV1, TrustedBundleFileV1};

/// 🧬️ The neutral framing specification shared with the TypeScript implementation.
pub const TRUSTED_RELEASE_GROUP_OWNER_SCHEMA_V1: &str = include_str!("🔣️.json");
const DOMAIN: &[u8] = b"semio/hub/trusted-group-owner/v1\0";

fn field(output: &mut Vec<u8>, value: &[u8]) -> Result<(), &'static str> {
    output.extend_from_slice(&u64::try_from(value.len()).map_err(|_| "group field length")?.to_be_bytes()); output.extend_from_slice(value); Ok(())
}
fn count(output: &mut Vec<u8>, value: usize) -> Result<(), &'static str> { output.extend_from_slice(&u32::try_from(value).map_err(|_| "group item count")?.to_be_bytes()); Ok(()) }
fn digest(output: &mut Vec<u8>, value: &str) -> Result<(), &'static str> {
    if value.len() != 64 { return Err("group digest length"); }
    let mut decoded = [0u8; 32];
    for (index, pair) in value.as_bytes().chunks_exact(2).enumerate() {
        let nibble = |byte: u8| match byte { b'0'..=b'9' => Some(byte - b'0'), b'a'..=b'f' => Some(byte - b'a' + 10), _ => None };
        decoded[index] = (nibble(pair[0]).ok_or("group digest")? << 4) | nibble(pair[1]).ok_or("group digest")?;
    }
    field(output, &decoded)
}
fn descriptor(output: &mut Vec<u8>, value: &TrustedBundleFileV1) -> Result<(), &'static str> { field(output, value.path.as_bytes())?; output.extend_from_slice(&value.byte_length.to_be_bytes()); digest(output, &value.sha256) }
fn component(output: &mut Vec<u8>, value: &TrustedBundleComponentV1) -> Result<(), &'static str> { field(output, value.path.as_bytes())?; output.extend_from_slice(&value.byte_length.to_be_bytes()); digest(output, &value.sha256)?; digest(output, &value.blake3) }

/// 🧮️ Frames checked transport in source order without granting byte or publication custody.
pub fn trusted_release_group_owner_bytes_v1(checked: &CheckedTrustedReleaseGroupTransportV1) -> Result<Vec<u8>, &'static str> {
    let group = &checked.transport;
    let app_count = group.factories.iter().try_fold(0usize, |total, factory| total.checked_add(factory.apps.len())).ok_or("group app count")?;
    if app_count > 65_536 { return Err("group app count"); }
    let mut output = DOMAIN.to_vec();
    digest(&mut output, &group.source_cut_digest)?; field(&mut output, group.plugin_id.as_bytes())?; field(&mut output, group.package_id.as_bytes())?; field(&mut output, group.codec_owner.as_bytes())?; descriptor(&mut output, &group.descriptor)?; count(&mut output, group.factories.len())?;
    for row in &group.factories {
        field(&mut output, row.component.as_bytes())?; field(&mut output, row.package.as_bytes())?; count(&mut output, row.apps.len())?;
        for app in &row.apps { field(&mut output, app.as_bytes())?; }
        component(&mut output, &row.component_file)?; descriptor(&mut output, &row.descriptor_file)?; field(&mut output, &row.receipt.encode_canonical())?;
        let TrustedBundleBrowserActorV1::ClosedBrowserActor { schema, codegen_policy, path, byte_length, sha256, source_component_sha256, source_descriptor_byte_sha256, policy_sha256, import_interfaces } = &row.browser_actor else { return Err("closed group actor"); };
        for value in ["closed-browser-actor", schema.as_str(), codegen_policy.as_str(), path.as_str()] { field(&mut output, value.as_bytes())?; }
        output.extend_from_slice(&byte_length.to_be_bytes());
        for value in [sha256, source_component_sha256, source_descriptor_byte_sha256, policy_sha256] { digest(&mut output, value)?; }
        count(&mut output, import_interfaces.len())?; for value in import_interfaces { field(&mut output, value.as_bytes())?; }
    }
    Ok(output)
}

/// 🔏️ Hashes the group frame; its caller retains independent source and file custody.
pub fn trusted_release_group_owner_digest_v1(checked: &CheckedTrustedReleaseGroupTransportV1) -> Result<String, &'static str> { Ok(semio_framework_hash::sha256_hex(&trusted_release_group_owner_bytes_v1(checked)?)) }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[path = "🏠️durable/🦀️.rs"]
pub mod durable;
