//! 🧮️ Encodes the binary fact index (`SFI1`) of a generation: the file digests every owner was inferred from.
//! @see ../🕰️generations/🧮️fact-codec/🧬️schema/🔣️.json

use std::collections::BTreeMap;

fn varint(out: &mut Vec<u8>, mut value: u64) {
    while value >= 128 { out.push((value % 128) as u8 | 128); value /= 128; }
    out.push(value as u8);
}

fn list(out: &mut Vec<u8>, ids: &[usize]) {
    varint(out, ids.len() as u64);
    let mut previous = 0i64;
    for id in ids {
        let delta = *id as i64 - previous;
        varint(out, if delta >= 0 { delta as u64 * 2 } else { (-delta) as u64 * 2 - 1 });
        previous = *id as i64;
    }
}

fn digest_bytes(hex: &str) -> Option<[u8; 32]> {
    if hex.len() != 64 { return None; }
    let mut bytes = [0u8; 32];
    for (index, pair) in hex.as_bytes().chunks(2).enumerate() {
        bytes[index] = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
    }
    Some(bytes)
}

/// 🧱️ Encodes `(owner, [(path, sha256)])` rows, owners in index order, into the canonical binary document.
pub fn encode(owners: &[(&str, &[(String, String)])]) -> Vec<u8> {
    let mut paths: BTreeMap<&str, &str> = BTreeMap::new();
    for (_, files) in owners { for (path, sha) in *files { paths.insert(path, sha); } }
    let mut strings: Vec<&str> = owners.iter().map(|(name, _)| *name).chain(paths.keys().copied()).chain(std::iter::once("digest")).collect();
    strings.sort_by(|left, right| left.as_bytes().cmp(right.as_bytes()));
    strings.dedup();
    let rank = |text: &str| strings.binary_search_by(|probe| probe.as_bytes().cmp(text.as_bytes())).expect("collected text");
    let mut facts: Vec<&str> = Vec::new();
    let mut fact_of: BTreeMap<&str, usize> = BTreeMap::new();
    let rows: Vec<(&str, usize)> = paths.iter().map(|(path, sha)| {
        let id = *fact_of.entry(sha).or_insert_with(|| { facts.push(sha); facts.len() - 1 });
        (*path, id)
    }).collect();
    let row_of: BTreeMap<&str, usize> = rows.iter().enumerate().map(|(index, (path, _))| (*path, index)).collect();
    let mut out = b"SFI1".to_vec();
    for count in [strings.len(), 1, owners.len(), facts.len(), rows.len(), owners.len()] { varint(&mut out, count as u64); }
    let mut previous: &[u8] = &[];
    for text in &strings {
        let bytes = text.as_bytes();
        let shared = previous.iter().zip(bytes).take_while(|(left, right)| left == right).count();
        varint(&mut out, shared as u64);
        varint(&mut out, (bytes.len() - shared) as u64);
        out.extend_from_slice(&bytes[shared..]);
        previous = bytes;
    }
    varint(&mut out, rank("digest") as u64);
    for (name, _) in owners { varint(&mut out, rank(name) as u64); }
    for sha in &facts { out.push(9); out.extend_from_slice(&digest_bytes(sha).unwrap_or([0; 32])); }
    for (path, fact) in &rows { varint(&mut out, 0); varint(&mut out, rank(path) as u64); varint(&mut out, *fact as u64); }
    for (index, (_, files)) in owners.iter().enumerate() {
        let mut ids: Vec<usize> = files.iter().map(|(path, _)| row_of[path.as_str()]).collect();
        ids.sort_unstable();
        ids.dedup();
        list(&mut out, &ids);
        list(&mut out, &[index]);
    }
    out
}
