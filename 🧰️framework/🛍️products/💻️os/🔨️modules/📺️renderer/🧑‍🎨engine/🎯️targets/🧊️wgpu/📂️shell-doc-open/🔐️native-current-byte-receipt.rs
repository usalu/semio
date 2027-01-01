//! 🔐 Validates compact actor receipts before a native download can use snapshot byte roots.

use semio_framework_replication_mutation::{address_text, parse_address_text, parse_byte_file_url, ByteReference};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireReceipt { version: u8, generation: String, incarnation: String, revision: String, references: Vec<String> }

/// 🪪 The actor's exact committed snapshot identity, captured for one native transaction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CurrentByteIdentity { pub generation: u64, pub incarnation: u64, pub revision: [u8; 32] }

fn decode(bytes: &[u8]) -> Result<(CurrentByteIdentity, Vec<ByteReference>), &'static str> {
    if bytes.len() > 2048 { return Err("current-byte-references.invalid-receipt"); }
    let wire: WireReceipt = serde_json::from_slice(bytes).map_err(|_| "current-byte-references.invalid-receipt")?;
    let counter = |text: &str| text.parse::<u64>().ok().filter(|value| value.to_string() == text);
    let generation = counter(&wire.generation).ok_or("current-byte-references.invalid-receipt")?;
    let incarnation = counter(&wire.incarnation).ok_or("current-byte-references.invalid-receipt")?;
    let revision = parse_address_text(&wire.revision).ok_or("current-byte-references.invalid-receipt")?;
    if wire.version != 1 || wire.references.len() > 1024 { return Err("current-byte-references.invalid-receipt"); }
    let mut previous = None;
    let mut roots = Vec::with_capacity(wire.references.len());
    for line in wire.references {
        let url = format!("semio-blob:{line}");
        let root = parse_byte_file_url(&url).ok_or("current-byte-references.invalid-receipt")?;
        if line != format!("{}:{}b", address_text(&root.root), root.byte_size) || previous.is_some_and(|old| old >= root.root) {
            return Err("current-byte-references.invalid-receipt");
        }
        previous = Some(root.root);
        roots.push(root);
    }
    Ok((CurrentByteIdentity { generation, incarnation, revision }, roots))
}

impl CurrentByteIdentity {
    /// 📸 Captures an identity-only actor reply at the plan's exact revision.
    pub fn capture(bytes: &[u8], expected_revision: [u8; 32]) -> Result<Self, &'static str> {
        let (identity, roots) = decode(bytes)?;
        if !roots.is_empty() || identity.revision != expected_revision { return Err("current-byte-references.changed"); }
        Ok(identity)
    }

    /// 🔗️ Captures the current actor identity and authorizes one exact retained URL in the same reply.
    pub fn capture_owned(url: &str, expected_revision: [u8; 32], bytes: &[u8]) -> Result<(Self, ByteReference), &'static str> {
        let expected = parse_byte_file_url(url).ok_or("current-byte-references.unowned")?;
        let (identity, roots) = decode(bytes)?;
        if identity.revision != expected_revision { return Err("current-byte-references.changed"); }
        if roots.as_slice() != [expected] { return Err("current-byte-references.unowned"); }
        Ok((identity, expected))
    }

    /// 🎯 Accepts one canonical URL only when its fresh actor reply matches this same snapshot identity.
    pub fn authorize(self, url: &str, bytes: &[u8]) -> Result<ByteReference, &'static str> {
        let expected = parse_byte_file_url(url).ok_or("current-byte-references.unowned")?;
        let (identity, roots) = decode(bytes)?;
        if identity != self { return Err("current-byte-references.changed"); }
        if roots.as_slice() != [expected] { return Err("current-byte-references.unowned"); }
        Ok(expected)
    }

    /// 🔁 Revalidates the original actor identity immediately before publication.
    pub fn revalidate(self, bytes: &[u8]) -> Result<(), &'static str> {
        if Self::capture(bytes, self.revision)? != self { return Err("current-byte-references.changed"); }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn receipt(generation: &str, incarnation: &str, revision: &str, references: &[String]) -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({"version":1,"generation":generation,"incarnation":incarnation,"revision":revision,"references":references})).unwrap()
    }

    #[test]
    fn accepts_only_exact_identity_and_single_owned_reference() {
        let revision = "01".repeat(32);
        let hash = "ab".repeat(32);
        let line = format!("{hash}:17b");
        let url = format!("semio-blob:{line}");
        let held = CurrentByteIdentity::capture(&receipt("2", "3", &revision, &[]), [1; 32]).unwrap();
        assert_eq!(held.authorize(&url, &receipt("2", "3", &revision, &[line.clone()])).unwrap().byte_size, 17);
        assert!(held.authorize(&url, &receipt("2", "4", &revision, &[line.clone()])).is_err());
        assert!(held.authorize(&url, &receipt("2", "3", &revision, &[])).is_err());
        assert!(held.authorize(&url, &receipt("2", "3", &revision, &[line.clone(), line])).is_err());
        assert!(CurrentByteIdentity::capture(&receipt("02", "3", &revision, &[]), [1; 32]).is_err());
        assert!(held.revalidate(&receipt("2", "3", &"02".repeat(32), &[])).is_err());
    }
}

#[cfg(test)]
mod membership_tests {
    use super::*;

    #[test]
    fn exact_membership_reply_captures_and_revalidates_current_actor() {
        let contract: serde_json::Value = serde_json::from_str(include_str!("native-current-byte-membership.json")).unwrap();
        let correct = format!("{}:17b", "ab".repeat(32));
        let other = format!("{}:17b", "cd".repeat(32));
        let url = format!("semio-blob:{correct}");
        let mut original = None;
        for row in contract["cases"].as_array().unwrap() {
            let references: Vec<_> = row["references"].as_array().unwrap().iter().map(|value| {
                match value.as_str().unwrap() { "expected" => &correct, "other" => &other, _ => panic!("fixture reference") }
            }).collect();
            let wire = serde_json::json!({
                "version": 1, "generation": row["generation"], "incarnation": row["incarnation"],
                "revision": (if row["revision"] == "original" { "01" } else { "02" }).repeat(32),
                "references": references,
            });
            let packet = serde_json::to_vec(&wire).unwrap();
            let captured = CurrentByteIdentity::capture_owned(&url, [1; 32], &packet);
            assert_eq!(captured.is_ok(), row["capture"].as_bool().unwrap(), "{row}");
            if let Some((identity, _)) = original {
                assert_eq!(CurrentByteIdentity::authorize(identity, &url, &packet).is_ok(), row["current"].as_bool().unwrap(), "{row}");
            } else {
                original = Some(captured.unwrap());
            }
        }
    }
}
