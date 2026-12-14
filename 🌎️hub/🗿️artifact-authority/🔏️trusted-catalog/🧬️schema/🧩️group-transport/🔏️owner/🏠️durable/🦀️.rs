//! 🏠️ Durable group identity independent of source-cut and actor provenance.

use super::{count, digest, field};
use super::super::CheckedTrustedReleaseGroupTransportV1;

/// 🧬️ The neutral durable owner framing specification.
pub const TRUSTED_RELEASE_GROUP_DURABLE_OWNER_SCHEMA_V1: &str = include_str!("🔣️.json");

/// 🧮️ Frames the stable app routing and component identities of a checked group.
pub fn trusted_release_group_durable_owner_bytes_v1(checked: &CheckedTrustedReleaseGroupTransportV1) -> Result<Vec<u8>, &'static str> {
    let group = &checked.transport;
    let mut output = b"semio/hub/trusted-group-durable-owner/v1\0".to_vec();
    field(&mut output, group.plugin_id.as_bytes())?; field(&mut output, group.package_id.as_bytes())?; digest(&mut output, &group.descriptor.sha256)?; field(&mut output, group.codec_owner.as_bytes())?; count(&mut output, group.factories.len())?;
    for row in &group.factories {
        field(&mut output, row.component.as_bytes())?; count(&mut output, row.apps.len())?;
        for app in &row.apps { field(&mut output, app.as_bytes())?; }
        digest(&mut output, &row.component_file.sha256)?; output.extend_from_slice(&row.component_file.byte_length.to_be_bytes());
    }
    Ok(output)
}

/// 🔏️ Hashes the durable group identity frame.
pub fn trusted_release_group_durable_owner_digest_v1(checked: &CheckedTrustedReleaseGroupTransportV1) -> Result<String, &'static str> { Ok(semio_framework_hash::sha256_hex(&trusted_release_group_durable_owner_bytes_v1(checked)?)) }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
