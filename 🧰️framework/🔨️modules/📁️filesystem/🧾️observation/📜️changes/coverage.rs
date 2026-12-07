//! 🌿 Exact change coverage and projection fence validation shared by workspace readers.

/// 🕳️ Watcher exclusions or a projection's explicit opacity proof for those exact rules.
pub struct Exclusions<'a> {
    pub rooted: &'a [&'a str],
    pub names: &'a [&'a str],
}

fn valid(path: &str) -> bool {
    !path.is_empty() && path.encode_utf16().count() <= 4096 && !path.contains(['\\', ':', '\0'])
        && path.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

fn valid_name(name: &str) -> bool {
    valid(name) && !name.contains('/') && name.encode_utf16().count() <= 255
}

fn contains(ancestor: &str, path: &str) -> bool {
    ancestor.is_empty() || ancestor == path || path.strip_prefix(ancestor).is_some_and(|tail| tail.starts_with('/'))
}

fn overlaps(left: &str, right: &str, insensitive: bool) -> bool {
    if !insensitive { return contains(left,right) || contains(right,left); }
    if !left.is_ascii() || !right.is_ascii() { return true; }
    let left = left.to_ascii_lowercase();
    let right = right.to_ascii_lowercase();
    contains(&left,&right) || contains(&right,&left)
}

/// 🔎️ Returns the first watcher exclusion the projection does not cover, or an empty string for invalid input.
pub fn uncovered_path<'a>(watch: &Exclusions<'a>, scopes: &[&str], opaque: &Exclusions<'_>, insensitive: bool) -> Option<&'a str> {
    if scopes.is_empty() || !scopes.iter().all(|scope| scope.is_empty() || valid(scope))
        || ![watch.rooted,opaque.rooted].into_iter().flatten().all(|path| valid(path))
        || ![watch.names,opaque.names].into_iter().flatten().all(|name| valid_name(name)) { return Some(""); }
    watch.rooted.iter().copied().find(|root| !opaque.rooted.contains(root) && scopes.iter().any(|scope| overlaps(scope,root,insensitive)))
        .or_else(|| watch.names.iter().copied().find(|name| !opaque.names.contains(name)))
}

/// 🧮️ One exact workspace watcher cursor from the neutral wire format.
#[derive(Clone, Copy)]
pub struct Cursor<'a> {
    pub epoch: &'a str,
    pub seq: u64,
}

fn valid_cursor(cursor: Cursor<'_>) -> bool {
    cursor.seq <= (1 << 53)-1 && cursor.epoch.len() == 16 &&
        cursor.epoch.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// 🔏️ A clean forward fence in the original epoch for the same physical projection identity.
pub fn valid_fence(identity_before: &str, identity_after: &str, before: Cursor<'_>, after: Cursor<'_>, touched: bool) -> bool {
    !touched && !identity_before.is_empty() && identity_before.encode_utf16().count() <= 4096 && identity_before == identity_after
        && valid_cursor(before) && valid_cursor(after) && before.epoch == after.epoch && after.seq > before.seq
}

/// 🧾️ Checks the outer receipt and payload digest before projection-owned decoding.
pub fn valid_record(identity: &str, requested: &str, cursor: Cursor<'_>, digest: &str, payload: &str) -> bool {
    !identity.is_empty() && identity.encode_utf16().count() <= 4096 && identity == requested && valid_cursor(cursor)
        && semio_framework_hash::sha256_hex(payload.as_bytes()) == digest
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn values(value: &Value) -> Vec<&str> {
        value.as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect()
    }

    fn cursor(value: &Value) -> Cursor<'_> {
        Cursor {epoch:value["epoch"].as_str().unwrap(),seq:value["seq"].as_u64().unwrap()}
    }

    #[test]
    fn neutral_coverage_and_fence_vectors() {
        let vectors: Value = serde_json::from_str(include_str!("🧪️tests/coverage.json")).unwrap();
        for row in vectors["coverage"].as_array().unwrap() {
            let watch = Exclusions {rooted:&values(&row["watch"]["rooted"]),names:&values(&row["watch"]["names"])};
            let opaque = Exclusions {rooted:&values(&row["opaque"]["rooted"]),names:&values(&row["opaque"]["names"])};
            assert_eq!(uncovered_path(&watch,&values(&row["scopes"]),&opaque,row["insensitive"].as_bool().unwrap()),row["refused"].as_str(),"{row}");
        }
        for row in vectors["seals"].as_array().unwrap() {
            assert_eq!(valid_fence(row["identityBefore"].as_str().unwrap(),row["identityAfter"].as_str().unwrap(),
                cursor(&row["before"]),cursor(&row["after"]),row["touched"].as_bool().unwrap()),row["sealed"].as_bool().unwrap(),"{row}");
        }
    }

    #[test]
    fn neutral_record_wire_preserves_unicode_payload_and_detects_tampering() {
        let record: Value = serde_json::from_str(include_str!("🧪️tests/projection.json")).unwrap();
        let identity=record["identity"].as_str().unwrap();
        let digest=record["digest"].as_str().unwrap();
        let payload=record["payload"].as_str().unwrap();
        let cursor=cursor(&record["cursor"]);
        assert!(valid_record(identity,identity,cursor,digest,payload));
        assert!(!valid_record(identity,"other-root",cursor,digest,payload));
        assert!(!valid_record(identity,identity,cursor,digest,"[]"));
    }
}
