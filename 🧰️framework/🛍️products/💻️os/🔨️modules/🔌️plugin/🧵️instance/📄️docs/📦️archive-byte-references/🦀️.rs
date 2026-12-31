//! 🗂️ Bounded owner-qualified portable archive byte-reference receipt.

use crate::protocol;
use semio_framework_value::DslValue;
use std::collections::BTreeMap;

pub struct ArchiveMemberReferences<'a> {
    pub reference: [&'a str; 4],
    pub owner_parent: [&'a str; 4],
    pub slot: &'a str,
    pub child_id: &'a str,
    pub references: Vec<protocol::ByteReference>,
}

fn archive_transition_varint(payload: &(impl semio_framework_value::ByteReadSource + ?Sized), position: &mut usize) -> Option<u64> {
    let start = *position; let value = protocol::read_varint_u64(payload, position).ok()?;
    let mut length = 1; let mut rest = value; while rest >= 128 { length += 1; rest >>= 7; }
    (*position - start == length).then_some(value)
}

pub fn archive_safe_transition_payload(payload: &(impl semio_framework_value::ByteReadSource + ?Sized)) -> bool {
    let length = payload.byte_len();
    if length > 4096 { return false; }
    let mut position = 0;
    if !matches!(archive_transition_varint(payload, &mut position), Some(0 | 1)) { return false; }
    let Some(count) = archive_transition_varint(payload, &mut position) else { return false };
    if count > 1024 { return false; }
    let mut text = [0u8; 4096];
    for _ in 0..count {
        let Some(size) = archive_transition_varint(payload, &mut position).and_then(|size| usize::try_from(size).ok()) else { return false };
        if size > length.saturating_sub(position) { return false; }
        let mut copied = 0;
        while copied < size {
            let read = payload.read_bytes(position + copied, &mut text[copied..size]);
            if read == 0 || read > size - copied { return false; }
            copied += read;
        }
        if std::str::from_utf8(&text[..size]).is_err() { return false; }
        position += size;
    }
    position == length
}

/// 🧾️ Whether every history transition can be read, so that the byte files it names can be listed: undo, redo, checkpoint,
/// branch, checkout, repin, supersession, load and member events alike.
pub fn archive_safe_transitions<'a>(transitions: impl Iterator<Item = &'a protocol::MutationEnvelope>) -> bool {
    for transition in transitions.filter(|transition| protocol::peek_history_load(&transition.diff.payload).is_none()) {
        if !protocol::is_history_transition(transition) { return false; }
        if !archive_safe_transition_payload(&transition.diff.payload) && protocol::decode_history_transition(&transition.diff.payload).is_err() { return false; }
    }
    true
}

/// 📜️ Collects the byte files one stored reference line names; `None` for a line that does not read.
pub fn archive_collect_line(roots: &mut BTreeMap<[u8; 32], u64>, line: &str) -> Option<()> {
    for reference in protocol::StoredReference::parse(line)?.iter() {
        if let protocol::StoredReference::Bytes(reference) = reference { archive_collect_references(roots, std::slice::from_ref(reference))?; }
    }
    Some(())
}

/// 📥️ The load records of a history, each keeping the document on its other side.
pub fn archive_kept_loads<'a>(transitions: impl Iterator<Item = &'a protocol::MutationEnvelope>) -> Option<Vec<protocol::HistoryLoad>> {
    transitions.filter(|transition| protocol::peek_history_load(&transition.diff.payload).is_some()).map(|transition| match protocol::decode_history_transition(&transition.diff.payload) {
        Ok(protocol::HistoryTransition::Load(load)) => Some(load),
        _ => None,
    }).collect()
}

fn archive_v2_push(output: &mut String, text: &str) -> Option<()> {
    if output.len().checked_add(text.len())? > 65_536 { return None; }
    output.push_str(text); Some(())
}

fn archive_v2_references(output: &mut String, references: &mut [protocol::ByteReference]) -> Option<()> {
    references.sort_unstable();
    archive_v2_push(output, "[")?;
    let mut previous = None;
    for reference in references {
        if previous == Some(*reference) { continue; }
        if previous.is_some() { archive_v2_push(output, ",")?; }
        let line = protocol::StoredReference::line(&[(*reference).into()])?;
        if !matches!(protocol::StoredReference::parse(&line).as_deref(), Some([protocol::StoredReference::Bytes(actual)]) if actual == reference) { return None; }
        archive_v2_push(output, "\"")?; archive_v2_push(output, &line)?; archive_v2_push(output, "\"")?;
        previous = Some(*reference);
    }
    archive_v2_push(output, "]")
}

fn archive_v2_artifact(output: &mut String, fields: [&str; 4]) -> Option<()> {
    archive_v2_push(output, "{\"artifact_id\":")?;
    archive_v2_push(output, &semio_framework_pack_json::to_json_string(&fields[0]))?;
    archive_v2_push(output, ",\"artifact_kind\":")?;
    archive_v2_push(output, &semio_framework_pack_json::to_json_string(&fields[1]))?;
    archive_v2_push(output, ",\"standard\":")?;
    archive_v2_push(output, &semio_framework_pack_json::to_json_string(&fields[2]))?;
    archive_v2_push(output, ",\"subset\":")?;
    archive_v2_push(output, &semio_framework_pack_json::to_json_string(&fields[3]))?;
    archive_v2_push(output, "}")
}

pub fn archive_parse_reference_receipt(bytes: &[u8]) -> Option<Vec<protocol::ByteReference>> {
    let value: DslValue = semio_framework_pack_json::from_json_str(std::str::from_utf8(bytes).ok()?, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
    if value.as_object()?.len() != 2 || value.get("version")?.as_u64()? != 1 { return None; }
    let rows = value.get("references")?.as_array()?;
    if rows.len() > 1024 { return None; }
    let mut references = Vec::new(); references.try_reserve_exact(rows.len()).ok()?;
    for row in rows {
        match protocol::StoredReference::parse(row.as_str()?).as_deref() {
            Some([protocol::StoredReference::Bytes(reference)]) => references.push(*reference),
            _ => return None,
        }
    }
    Some(references)
}

pub fn archive_collect_references(roots: &mut BTreeMap<[u8; 32], u64>, references: &[protocol::ByteReference]) -> Option<()> {
    for reference in references {
        let line = protocol::StoredReference::line(&[(*reference).into()])?;
        if !matches!(protocol::StoredReference::parse(&line).as_deref(), Some([protocol::StoredReference::Bytes(actual)]) if actual == reference) { return None; }
        if roots.get(&reference.root).is_some_and(|size| *size != reference.byte_size) { return None; }
        roots.insert(reference.root, reference.byte_size);
        if roots.len() > 1024 { return None; }
    }
    Some(())
}

pub fn current_byte_reference_query(query: &DslValue) -> bool {
    query.as_object().is_some_and(|fields| fields.len() == 1)
        && query.get("part").and_then(DslValue::as_str) == Some("current-byte-references-v1")
}

/// 🪪 Captures only typed references in the current snapshot together with its complete identity.
pub fn current_byte_reference_receipt(
    revision: [u8; 32],
    generation: u64,
    incarnation: u64,
    enumerate: impl FnOnce(&mut [protocol::ByteReference], &mut dyn FnMut(u64) -> bool) -> Option<usize>,
) -> Option<Vec<u8>> {
    use std::fmt::Write as _;
    let mut scratch = vec![protocol::ByteReference { root: [0; 32], byte_size: 0 }; 1024];
    let mut remaining = 10_000_000u64;
    let mut refused = false;
    let length = enumerate(&mut scratch, &mut |amount| {
        if let Some(after) = remaining.checked_sub(amount).filter(|_| !refused) {
            remaining = after;
            return true;
        }
        refused = true;
        false
    })?;
    if refused { return None; }
    let references = scratch.get_mut(..length)?;
    references.sort_unstable();
    if references.windows(2).any(|pair| pair[0].root == pair[1].root && pair[0].byte_size != pair[1].byte_size) { return None; }
    let mut output = format!("{{\"version\":1,\"generation\":\"{generation}\",\"incarnation\":\"{incarnation}\",\"revision\":\"");
    for byte in revision { write!(&mut output, "{byte:02x}").ok()?; }
    archive_v2_push(&mut output, "\",\"references\":")?;
    archive_v2_references(&mut output, references)?;
    archive_v2_push(&mut output, "}")?;
    Some(output.into_bytes())
}

pub const CURRENT_BYTE_REFERENCE_CAPABILITY: &str = "current-byte-reference-v1";

/// 🔗️ Encodes one ownership receipt for the exact URL inside the actor query's contiguous reply budget.
pub fn current_byte_reference_query_receipt(
    revision: [u8; 32],
    generation: u64,
    incarnation: u64,
    payload: &[u8],
    enumerate: impl FnOnce(&mut [protocol::ByteReference], &mut dyn FnMut(u64) -> bool) -> Option<usize>,
) -> Option<Vec<u8>> {
    if payload == b"identity" {
        return current_byte_reference_receipt(revision, generation, incarnation, |_, _| Some(0));
    }
    if payload.len() > 87 { return None; }
    let reference = std::str::from_utf8(payload).ok()?.strip_prefix("semio-blob:")?;
    let parsed = protocol::StoredReference::parse(reference)?;
    let [protocol::StoredReference::Bytes(expected)] = parsed.as_slice() else { return None };
    if protocol::StoredReference::line(&parsed)?.as_str() != reference { return None; }
    current_byte_reference_receipt(revision, generation, incarnation, |output, admit| {
        let count = enumerate(output, admit)?;
        if !output.get(..count)?.contains(expected) { return None; }
        output[0] = *expected;
        Some(1)
    })
}

pub fn archive_parent_reference_receipt(references: &mut [protocol::ByteReference]) -> Option<Vec<u8>> {
    if references.len() > 1024 { return None; }
    references.sort_unstable();
    if references.windows(2).any(|pair| pair[0].root == pair[1].root && pair[0].byte_size != pair[1].byte_size) { return None; }
    let mut output = String::new();
    archive_v2_push(&mut output, "{\"version\":1,\"references\":")?;
    archive_v2_references(&mut output, references)?;
    archive_v2_push(&mut output, "}")?;
    Some(output.into_bytes())
}

pub fn archive_member_reference_receipt(parent: &[protocol::ByteReference], members: &mut [ArchiveMemberReferences<'_>]) -> Option<Vec<u8>> {
    if members.len() > 1024 { return None; }
    let mut total = parent.len();
    let mut metadata = 0usize;
    for member in members.iter() {
        total = total.checked_add(member.references.len())?;
        for field in member.reference.iter().chain(member.owner_parent.iter()).chain([&member.slot, &member.child_id]) {
            if field.len() > 256 { return None; }
            metadata = metadata.checked_add(field.len())?;
        }
    }
    if total > 1024 || metadata > 8192 { return None; }
    let mut all = Vec::new(); all.try_reserve_exact(total).ok()?;
    all.extend_from_slice(parent);
    for member in members.iter() { all.extend_from_slice(&member.references); }
    all.sort_unstable();
    if all.windows(2).any(|pair| pair[0].root == pair[1].root && pair[0].byte_size != pair[1].byte_size) { return None; }
    members.sort_unstable_by(|a, b| (a.owner_parent[0], a.slot, a.child_id, a.reference[1], a.reference[2], a.reference[3]).cmp(&(b.owner_parent[0], b.slot, b.child_id, b.reference[1], b.reference[2], b.reference[3])));
    if members.windows(2).any(|pair| (pair[0].owner_parent[0], pair[0].slot, pair[0].child_id, pair[0].reference[1], pair[0].reference[2], pair[0].reference[3]) == (pair[1].owner_parent[0], pair[1].slot, pair[1].child_id, pair[1].reference[1], pair[1].reference[2], pair[1].reference[3])) { return None; }
    let mut output = String::new();
    archive_v2_push(&mut output, "{\"version\":2,\"references\":")?;
    let mut parent = parent.to_vec(); archive_v2_references(&mut output, &mut parent)?;
    archive_v2_push(&mut output, ",\"members\":[")?;
    for (ordinal, member) in members.iter_mut().enumerate() {
        if ordinal > 0 { archive_v2_push(&mut output, ",")?; }
        archive_v2_push(&mut output, &format!("{{\"ordinal\":{ordinal},\"reference\":"))?;
        archive_v2_artifact(&mut output, member.reference)?;
        archive_v2_push(&mut output, ",\"owner\":{\"parent\":")?;
        archive_v2_artifact(&mut output, member.owner_parent)?;
        archive_v2_push(&mut output, ",\"slot\":")?; archive_v2_push(&mut output, &semio_framework_pack_json::to_json_string(&member.slot))?;
        archive_v2_push(&mut output, ",\"child_id\":")?; archive_v2_push(&mut output, &semio_framework_pack_json::to_json_string(&member.child_id))?;
        archive_v2_push(&mut output, "},\"references\":")?;
        archive_v2_references(&mut output, &mut member.references)?;
        archive_v2_push(&mut output, "}")?;
    }
    archive_v2_push(&mut output, "]}")?;
    Some(output.into_bytes())
}

#[cfg(test)]
#[path = "🧪️archive-member-byte-references.rs"]
mod tests;

pub fn archive_member_reference_query(query: &DslValue) -> bool {
    matches!(query, DslValue::Object(fields) if fields.len() == 1 && fields[0].0 == "part" && fields[0].1.as_str() == Some("archive-byte-references-v2"))
}

pub fn archive_byte_reference_query(query: &DslValue) -> bool {
    matches!(query, DslValue::Object(fields) if fields.len() == 1 && fields[0].0 == "part" && fields[0].1.as_str() == Some("archive-byte-references-v1"))
}

pub fn archive_byte_reference_dispatch(mut query: impl FnMut(&str, &[u8], &mut [u8], &mut dyn FnMut(u64) -> bool) -> Option<usize>) -> Option<Vec<u8>> {
    let mut output = vec![0; 65_536];
    let mut work = 0u64;
    let mut refused = false;
    let mut admit = |amount: u64| {
        work = work.saturating_add(amount);
        if work > 10_000_000 { refused = true; false } else { true }
    };
    let length = query("archive-byte-references-v1", &[], &mut output, &mut admit)?;
    if refused || length == 0 || length > output.len() { return None; }
    output.truncate(length);
    Some(output)
}

