import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const root = "🧰️framework/🔨️modules/🗜️deflate";
const generated = join(import.meta.dir, "🗑️generated");
function pinned(file: string, expected: string) {
  const data = readFileSync(file);
  if (createHash("sha256").update(data).digest("hex") !== expected) throw Error("ZIP source digest changed: " + file);
  return data.toString("utf8");
}

function between(s: string, start: string, end?: string) {
  const first = s.indexOf(start);
  const last = end ? s.indexOf(end, first + start.length) : s.length;
  if (first < 0 || last < first || s.indexOf(start, first + start.length) !== -1) throw Error("ZIP source boundary changed: " + start);
  return s.slice(first, last);
}

const tables = pinned(join(root, "📋️errors-and-tables/🦀️.rs"), "4ec184adc2d7c5c37eae8320ab3e294372378bfd963c3ff5479689dd0d6cb65b");
const bits = pinned(join(root, "🔁️bit-io-and-huffman/🦀️.rs"), "5b6c7e2e36ea7c589ad99cf3cb70a7e12dc8247ca52d1a0420d0f6b31b2fd0f9");
const encoder = pinned(join(root, "📤️deflate-encoder/🦀️.rs"), "e4dce7488894de2552d6373d1170beaa2388d4d7e1a84f723260bdfdad031863");
const zip = pinned(join(generated, "zaz-entry-writer/tree", root, "🎒️zip/🦀️.rs"), "175269ee538f94d6905bc1809bcb09386ecb55a300925e91c174efabe0867410");
const owned = pinned(join(generated, "zay-deflate-source/tree", root, "🛫️encode/⏳️cursor/🦀️.rs"), "71e7c9228c28e95b5143d6869d8fff89b7b04f93a2324812728562b6b7d58825");
const evidence = between(owned, "pub struct OwnedDeflateEvidence ", "\n");
const vectors = JSON.parse(readFileSync(join(root, "🧪️tests/🧫️fixtures/🎒️zip-archive-cases/🔣️.json"), "utf8")) as {archives: {entries: {name: string, text: string}[]}[]};
const arrays = vectors.archives.map(({entries}) => "&[" + entries.map(({name, text}) =>
  "(" + JSON.stringify(name) + ", &[" + Array.from(new TextEncoder().encode(text)).join(", ") + "])"
).join(", ") + "]");
const output = join(generated, "part21-values-standalone");
mkdirSync(output, {recursive: true});
const file = join(output, "bim-zip-wire.rs");
writeFileSync(file, `#![allow(dead_code)]
mod errors_and_tables {
${tables}
}
pub use errors_and_tables::*;
mod bit_io_and_huffman {
${bits}
}
use bit_io_and_huffman::*;
mod deflate_encoder {
use super::*;
${between(encoder, "pub(super) const WINDOW_SIZE:")}
}
pub use deflate_encoder::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
${evidence}
mod zip {
use crate::{DeflateError, deflate};
${between(zip, "const LOCAL_HEADER:", "/// 🗂️ One entry of a parsed central directory.")}
${between(zip, "/// 📏️ Bounded CRC preflight", "/// 🧾️ A source-bound completed central record")}
${between(zip, "pub fn deflated_metadata_from_evidence(", "#[cfg(test)]")}
}
const ARCHIVES: &[&[(&str, &[u8])]] = &[${arrays.join(",\n")}];

#[test]
fn metadata_evidence_recreates_canonical_multi_entry_archives() {
    for (case, entries) in ARCHIVES.iter().enumerate() {
        let mut ordinary = zip::ZipWriter::new();
        let mut bytes = Vec::new();
        let mut central = Vec::new();
        for &(name, raw) in *entries {
            let compressed = deflate(raw);
            let crc32 = zip::crc32(raw);
            let evidence = OwnedDeflateEvidence { raw_len: raw.len(), compressed_len: compressed.len(), crc32 };
            let metadata = zip::deflated_metadata_from_evidence(name, evidence, bytes.len()).unwrap();
            let mut scanned = zip::DeflatedEntryPreflight::new(name, raw, compressed.len(), bytes.len()).unwrap();
            assert!(scanned.step(0).is_none());
            let bounded = (0..=raw.len()).find_map(|_| scanned.step(1)).unwrap();
            assert_eq!(metadata, bounded);
            bytes.extend_from_slice(&metadata.local);
            bytes.extend_from_slice(name.as_bytes());
            bytes.extend_from_slice(&compressed);
            central.extend_from_slice(&metadata.central);
            central.extend_from_slice(name.as_bytes());
            ordinary.add(name, raw).unwrap();
        }
        let end = zip::deflated_end_record(entries.len().try_into().unwrap(), bytes.len(), central.len()).unwrap();
        bytes.extend_from_slice(&central);
        bytes.extend_from_slice(&end);
        assert_eq!(bytes, ordinary.finish().unwrap());
        if let Some(dir) = std::env::var_os("BIM_ZIP_WIRE_OUT") {
            std::fs::write(std::path::PathBuf::from(dir).join(format!("{case}.zip")), bytes).unwrap();
        }
    }
}

#[test]
fn metadata_refuses_zip32_sentinels() {
    let evidence = OwnedDeflateEvidence { raw_len: 1, compressed_len: 2, crc32: 0 };
    assert!(zip::deflated_metadata_from_evidence("test", evidence, u32::MAX as usize).is_err());
    assert!(zip::deflated_end_record(u16::MAX, 0, 0).is_err());
    assert!(zip::deflated_end_record(0, 0, u32::MAX as usize).is_err());
}
`);
console.log(file);
