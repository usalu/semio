//! 🔏️ Versioned mixed-profile generation commitment, without physical custody.

use serde_json::Value;
use super::CheckedMixedBundleCandidateV1;

/// 🧬️ The shared framing and canonical JSON contract.
pub const TRUSTED_MIXED_PROFILE_GENERATION_SCHEMA_V1: &str = include_str!("🔣️.json");

fn canonical(value: &Value, out: &mut String) -> Result<(), &'static str> {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(v) => out.push_str(if *v { "true" } else { "false" }),
        Value::Number(v) => { let n = v.as_u64().filter(|n| *n <= 9_007_199_254_740_991).ok_or("noncanonical number")?; out.push_str(&n.to_string()); },
        Value::String(v) => out.push_str(&serde_json::to_string(v).map_err(|_| "canonical string")?),
        Value::Array(values) => { out.push('['); for (i, row) in values.iter().enumerate() { if i != 0 { out.push(','); } canonical(row, out)?; } out.push(']'); },
        Value::Object(values) => { out.push('{'); let mut rows = values.iter().collect::<Vec<_>>(); rows.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes())); for (i, (key, row)) in rows.into_iter().enumerate() { if i != 0 { out.push(','); } out.push_str(&serde_json::to_string(key).map_err(|_| "canonical key")?); out.push(':'); canonical(row, out)?; } out.push('}'); },
    }
    Ok(())
}
fn field(out: &mut Vec<u8>, value: &[u8]) -> Result<(), &'static str> { out.extend_from_slice(&u64::try_from(value.len()).map_err(|_| "field size")?.to_be_bytes()); out.extend_from_slice(value); Ok(()) }
fn count(out: &mut Vec<u8>, value: usize) -> Result<(), &'static str> { out.extend_from_slice(&u32::try_from(value).map_err(|_| "count")?.to_be_bytes()); Ok(()) }

/// 🧮️ Commits exact closure package records and selected targets in declared order.
pub fn trusted_mixed_profile_generation_v1(bundle: &CheckedMixedBundleCandidateV1, profile_id: &str) -> Result<String, &'static str> {
    let profiles = bundle.value["profiles"].as_array().ok_or("profiles")?;
    let matches = profiles.iter().filter(|p| p["id"].as_str() == Some(profile_id)).collect::<Vec<_>>();
    if matches.len() != 1 { return Err("unique profile"); }
    let profile = matches[0]; let closure = profile["selectedClosure"].as_array().ok_or("closure")?; let targets = profile["openTargets"].as_array().ok_or("targets")?;
    let mut out = b"semio/hub/trusted-profile-generation/mixed-v1\0".to_vec();
    field(&mut out, profile_id.as_bytes())?;
    field(&mut out, &crate::decode_digest(profile["selectedClosureSha256"].as_str().ok_or("closure digest")?, "closure digest").map_err(|_| "closure digest")?)?;
    count(&mut out, closure.len())?;
    for identity in closure {
        let matches = bundle.packages.iter().filter(|p| ["pluginId", "packageId", "version"].iter().all(|key| p.get(*key) == identity.get(*key))).collect::<Vec<_>>();
        if matches.len() != 1 { return Err("unique closure package"); }
        let row = matches[0]; field(&mut out, if row.get("group").is_some() { b"group" } else { b"singleton" })?;
        let mut text = String::new(); canonical(row, &mut text)?; field(&mut out, text.as_bytes())?;
    }
    count(&mut out, targets.len())?;
    for target in targets { let mut text = String::new(); canonical(target, &mut text)?; field(&mut out, text.as_bytes())?; }
    Ok(semio_framework_hash::sha256_hex(&out))
}

/// ✅️ Requires the declared generation to equal the versioned mixed commitment.
pub fn verify_mixed_profile_generation_v1(bundle: &CheckedMixedBundleCandidateV1, profile_id: &str) -> Result<(), &'static str> {
    let declared = bundle.profiles.iter().find(|p| p.id == profile_id).ok_or("profile")?;
    if declared.generation_id != trusted_mixed_profile_generation_v1(bundle, profile_id)? { return Err("mixed profile generation differs"); }
    Ok(())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
