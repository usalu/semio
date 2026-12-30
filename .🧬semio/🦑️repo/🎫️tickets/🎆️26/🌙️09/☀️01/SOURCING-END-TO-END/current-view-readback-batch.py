from pathlib import Path
import os
base=Path("✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧩️sourcing-app")
source=r'''//! 🔍️ Bounded actor-snapshot readback of an exact stored PNG descriptor.
use crate::CurationSnapshot;
use std::io::{Cursor, Write};

pub(super) const CAPABILITY: &str = "capture-media-readback-v1";

fn part(input: &[u8]) -> Option<(&str, &[u8])> {
    let colon = input.iter().position(|byte| *byte == b':')?;
    if colon == 0 || colon > 3 || (colon > 1 && input[0] == b'0') { return None; }
    let mut length = 0usize;
    for &byte in &input[..colon] {
        if !byte.is_ascii_digit() { return None; }
        length = length.checked_mul(10)?.checked_add(usize::from(byte - b'0'))?;
    }
    if length == 0 || length > 512 { return None; }
    let rest = input.get(colon + 1..)?;
    let text = std::str::from_utf8(rest.get(..length)?).ok()?;
    if text.trim().is_empty() { return None; }
    Some((text, rest.get(length..)?))
}

fn hex(input: &[u8]) -> Option<u64> {
    let mut value = 0u64;
    for &byte in input {
        let digit = match byte { b'0'..=b'9' => byte - b'0', b'a'..=b'f' => byte - b'a' + 10, _ => return None };
        value = value.checked_mul(16)?.checked_add(u64::from(digit))?;
    }
    Some(value)
}

fn matching(media: &semio_s_artifact_sourcing_curation_catalog::object::Media, width: Option<u32>, height: Option<u32>, digest: &str, size: u64, expected_width: u32, expected_height: u32) -> bool {
    size > 0 && expected_width > 0 && expected_height > 0 && media.media_type == "image/png" && media.uri.strip_prefix("blob:") == Some(digest) && media.sha256.as_deref() == Some(digest) && media.byte_length == Some(size) && width == Some(expected_width) && height == Some(expected_height)
}

pub(super) fn query(snapshot: &CurationSnapshot, revision: u64, payload: &[u8], output: &mut [u8], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> {
    if payload.len() > 1128 || output.len() < 16 { return None; }
    if !admit((payload.len() as u64).checked_mul(4)?.checked_add(16)?) { return None; }
    let (object_id, rest) = part(payload)?;
    let (image_id, rest) = part(rest)?;
    if rest.len() != 96 { return None; }
    let digest = std::str::from_utf8(&rest[..64]).ok()?;
    if !digest.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) { return None; }
    let size = hex(&rest[64..80])?;
    let width = u32::try_from(hex(&rest[80..88])?).ok()?;
    let height = u32::try_from(hex(&rest[88..96])?).ok()?;
    let row_work = (snapshot.stock_extra.len() as u64).checked_mul((object_id.len() as u64).checked_add(1)?)?;
    if !admit(row_work) { return None; }
    let mut objects = snapshot.stock_extra.iter().filter(|row| row.id == object_id);
    let object = objects.next()?;
    if objects.next().is_some() { return None; }
    let image_work = (object.images.len() as u64).checked_mul((image_id.len() as u64).checked_add(1)?)?.checked_add(256)?;
    if !admit(image_work) { return None; }
    let mut images = object.images.iter().filter(|image| image.id == image_id);
    let image = images.next()?;
    if images.next().is_some() || !matching(&image.media, image.width, image.height, digest, size, width, height) { return None; }
    let mut out = Cursor::new(output);
    write!(out, "{revision:016x}").ok()?;
    Some(16)
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_sourcing_curation_catalog::object::Media;
    #[test]
    fn fixture_matches_the_stored_descriptor() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("capture-media-readback.json")).unwrap();
        let digest = fixture["sha256"].as_str().unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let media = Media { uri: row["uri"].as_str().unwrap().into(), media_type: row["mediaType"].as_str().unwrap().into(), byte_length: row["byteLength"].as_u64(), sha256: row["sha256"].as_str().map(str::to_owned) };
            let width = row["width"].as_u64().and_then(|v| u32::try_from(v).ok());
            let height = row["height"].as_u64().and_then(|v| u32::try_from(v).ok());
            assert_eq!(matching(&media, width, height, digest, 12, 2, 3), row["match"].as_bool().unwrap());
        }
    }
    #[test]
    fn descriptor_comparison_requires_every_field() {
        let hash = "ab".repeat(32);
        let mut media = Media { uri: format!("blob:{hash}"), media_type: "image/png".into(), byte_length: Some(12), sha256: Some(hash.clone()) };
        assert!(matching(&media, Some(2), Some(3), &hash, 12, 2, 3));
        assert!(!matching(&media, Some(2), Some(4), &hash, 12, 2, 3));
        media.uri = format!("blob:{}", "cd".repeat(32));
        assert!(!matching(&media, Some(2), Some(3), &hash, 12, 2, 3));
        let mut out = [0; 16];
        assert!(query(&CurationSnapshot::default(), 1, b"1:a1:b", &mut out, &mut |_| false).is_none());
    }
}
'''
p=base/"📷️capture-media-readback.rs"
main=base/"🦀️.rs"
s=main.read_text()
needle="impl ArtifactEditor for SourcingCurationApp {"
assert s.count(needle)==1 and "fn document_query(" not in s
s=s.replace(needle,'#[path = "📷️capture-media-readback.rs"]\nmod capture_media_readback;\n\n'+needle+'\n    fn document_query_full_revision(capability: &str) -> bool { capability == capture_media_readback::CAPABILITY }\n    fn document_query(snapshot: &Self::Snapshot, revision: u64, capability: &str, payload: &[u8], output: &mut [u8], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> {\n        if capability != capture_media_readback::CAPABILITY { return None; }\n        capture_media_readback::query(snapshot, revision, payload, output, admit)\n    }\n')
instance=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs")
t=instance.read_text()
old="""        let revision = u64::from_be_bytes(revision[..8].try_into().ok()?);
        A::document_query(self.stores.store.snapshot_ref(), revision, capability, payload, output, admit)"""
new="""        if A::document_query_full_revision(capability) {
            if output.len() < 64 || !admit(64) { return None; }
            let short = u64::from_be_bytes(revision[..8].try_into().ok()?);
            let length = A::document_query(self.stores.store.snapshot_ref(), short, capability, payload, &mut output[64..], admit)?;
            if length > output.len() - 64 { return None; }
            const HEX: &[u8; 16] = b"0123456789abcdef";
            for (index, byte) in revision.iter().copied().enumerate() {
                output[index * 2] = HEX[usize::from(byte >> 4)];
                output[index * 2 + 1] = HEX[usize::from(byte & 15)];
            }
            return 64usize.checked_add(length);
        }
        let revision = u64::from_be_bytes(revision[..8].try_into().ok()?);
        A::document_query(self.stores.store.snapshot_ref(), revision, capability, payload, output, admit)"""
assert t.count(old)==1
t=t.replace(old,new)
plugin=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration")
traits=[plugin/"🧩️app/🎛️artifact-app-trait/🦀️.rs", plugin/"🪟️surface/✏️artifact-editor-trait/🦀️.rs"]
updates={}
for trait in traits:
 value=trait.read_text()
 needle="    fn document_query(_snapshot: &Self::Snapshot,"
 assert value.count(needle)==1
 value=value.replace(needle,"    /// 🧾️ Requests an exact Store revision prefix for this query's synchronous result.\n    fn document_query_full_revision(_capability: &str) -> bool { false }\n"+needle)
 updates[trait]=value
adapter=plugin/"🪟️surface/🖊️editor-app/🦀️.rs"
value=adapter.read_text()
needle="    fn document_query(snapshot: &Self::Snapshot,"
assert value.count(needle)==1
updates[adapter]=value.replace(needle,"    fn document_query_full_revision(capability: &str) -> bool { E::document_query_full_revision(capability) }\n"+needle)
if os.getenv("CURRENT_VIEW_READBACK_APPLY")=="1":
 p.write_text(source);main.write_text(s);instance.write_text(t)
 (base/"capture-media-readback.json").write_text(Path(__file__).with_name("current-view-readback.json").read_text())
 for file,value in updates.items(): file.write_text(value)
print("capture media readback batch validated (7 files; unapplied unless requested)")
