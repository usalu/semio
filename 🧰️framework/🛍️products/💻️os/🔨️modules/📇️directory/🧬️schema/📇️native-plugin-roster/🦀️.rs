//! 📇️ Authenticated native catalogue projection and canonical identity.
use semio_framework_value_derive::{FromValue, ToValue};
use semio_framework_value::FromValue as _;

/// 🧯️ Maximum encoded roster response.
pub const SPACE_NATIVE_PLUGIN_ROSTER_MAX_BYTES: usize = 4 * 1024 * 1024;

/// 🪪️ A native package dependency.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativePluginDependencyV1 { pub plugin_id: String, pub version: String }

/// 📦️ A native package and its immutable claims.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativePluginPackageV1 {
    pub plugin_id: String, pub package_id: String, pub version: String,
    pub component_sha256: String, pub descriptor_sha256: String, pub receipt_sha256: String,
    pub dependencies: Vec<NativePluginDependencyV1>, pub tags: Vec<String>,
}

/// 📇️ Canonical native roster bound by a SHA-256 identity.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativePluginRosterV1 { pub identity: String, pub packages: Vec<NativePluginPackageV1> }

/// 🌐️ Roster scoped to an authenticated space.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct SpaceNativePluginRosterV1 { pub schema: String, pub space_id: String, pub roster: NativePluginRosterV1 }

/// 🪪️ Validates the space identifier admitted by the wire schema.
pub fn valid_native_roster_space_id(value: &str) -> bool {
    !value.is_empty() && value.len() <= 256 && value.as_bytes()[0].is_ascii_alphanumeric()
        && value.bytes().all(|b| b.is_ascii_alphanumeric() || b"._:-".contains(&b))
}

fn count(bytes: &mut Vec<u8>, value: usize) { bytes.extend_from_slice(&(value as u64).to_be_bytes()); }
fn text(bytes: &mut Vec<u8>, value: &str) { count(bytes, value.len()); bytes.extend_from_slice(value.as_bytes()); }
fn digest(value: &str) -> bool { value.len() == 64 && value.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) }

impl NativePluginRosterV1 {
    /// 🧮️ Sorts claims and computes their canonical identity.
    pub fn new(mut packages: Vec<NativePluginPackageV1>) -> Self {
        packages.sort_by(|a,b| a.plugin_id.as_bytes().cmp(b.plugin_id.as_bytes()));
        let mut bytes = b"semio/hub/native-roster/v1\0".to_vec();
        count(&mut bytes, packages.len());
        for p in &mut packages {
            p.dependencies.sort_by(|a,b| a.plugin_id.as_bytes().cmp(b.plugin_id.as_bytes()).then_with(|| a.version.as_bytes().cmp(b.version.as_bytes())));
            p.tags.sort_by(|a,b| a.as_bytes().cmp(b.as_bytes()));
            for field in [&p.plugin_id,&p.package_id,&p.version,&p.component_sha256,&p.descriptor_sha256,&p.receipt_sha256] { text(&mut bytes,field); }
            count(&mut bytes,p.dependencies.len());
            for d in &p.dependencies { text(&mut bytes,&d.plugin_id); text(&mut bytes,&d.version); }
            count(&mut bytes,p.tags.len());
            for tag in &p.tags { text(&mut bytes,tag); }
        }
        let identity = semio_framework_hash::Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
        Self { identity, packages }
    }

    /// 🛡️ Requires ordered distinct rows and their exact canonical digest.
    pub fn validate(&self) -> bool {
        digest(&self.identity)
            && self.packages.windows(2).all(|p| p[0].plugin_id < p[1].plugin_id)
            && self.packages.iter().all(|p| !p.plugin_id.is_empty() && !p.package_id.is_empty() && !p.version.is_empty()
                && digest(&p.component_sha256) && digest(&p.descriptor_sha256) && digest(&p.receipt_sha256)
                && p.dependencies.iter().all(|d| !d.plugin_id.is_empty() && !d.version.is_empty())
                && p.dependencies.windows(2).all(|d| d[0].plugin_id < d[1].plugin_id)
                && p.tags.windows(2).all(|t| t[0] < t[1]))
            && Self::new(self.packages.clone()).identity == self.identity
    }
}

impl SpaceNativePluginRosterV1 {
    /// 📥️ Decodes a bounded closed response and verifies its canonical identity.
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() > SPACE_NATIVE_PLUGIN_ROSTER_MAX_BYTES { return Err("native roster exceeds byte limit".into()); }
        let json = semio_framework_pack_json::parse_bytes(bytes, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|e| e.to_string())?;
        let value = Self::from_value(semio_framework_pack_json::to_dsl_value(&json)).map_err(|e| e.to_string())?;
        if value.schema != "semio.hub.space-native-roster/v1" || !valid_native_roster_space_id(&value.space_id) || !value.roster.validate() {
            return Err("native roster is invalid".into());
        }
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn canonical_fixture_and_refusals() {
        let bytes = include_bytes!("🔣️.json");
        let value = SpaceNativePluginRosterV1::decode(bytes).unwrap();
        assert_eq!(value.space_id, "atelier-1");
        assert_eq!(value.roster.identity, "46f03e2c94b1eef5e053287b58d697aad00f4ba612fa85bcbaf5eae47f0c842d");
        let mut changed = value.roster.clone();
        changed.packages[0].version.push('x');
        assert!(!changed.validate());
        let mut duplicate = value.roster.clone();
        duplicate.packages.push(duplicate.packages[0].clone());
        assert!(!duplicate.validate());
        assert!(!valid_native_roster_space_id("../other"));
        assert!(SpaceNativePluginRosterV1::decode(&vec![b' '; SPACE_NATIVE_PLUGIN_ROSTER_MAX_BYTES + 1]).is_err());
    }
}
