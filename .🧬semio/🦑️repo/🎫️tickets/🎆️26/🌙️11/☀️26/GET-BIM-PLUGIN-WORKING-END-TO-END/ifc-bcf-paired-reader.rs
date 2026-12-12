//! 🔗️ Draft strict preflight for an IFC/BCF pair held in one archive.

use std::collections::{BTreeMap, BTreeSet};
use semio_framework_deflate::zip_archive::ZipArchive;
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::authored_global_id;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::io::export::ifc::codec;
use semio_framework_value_derive::FromValue;

#[derive(FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
struct Member { path: String, sha256: String, bytes: usize }

#[derive(FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
struct Receipt {
    version: u8,
    dialect: String,
    source_revision: String,
    ifc: Member,
    bcf: Member,
    authored: BTreeMap<String, String>,
    topics: BTreeMap<String, String>,
    comments: BTreeMap<String, String>,
}

/// 🔒️ A pair whose members and authored-root claims were checked together.
pub struct VerifiedPair {
    ifc: Vec<u8>,
    bcf: Vec<u8>,
    receipt: Receipt,
}

fn unique_values(values: impl Iterator<Item = String>) -> bool {
    let mut seen = BTreeSet::new();
    values.into_iter().all(|value| !value.is_empty() && seen.insert(value))
}

/// 🔎️ Checks member bounds, hashes, IFC roots, component references and identity map cardinality.
pub fn verify_pair(bytes: &[u8]) -> Result<VerifiedPair, String> {
    let archive = ZipArchive::parse(bytes).map_err(|error| error.to_string())?;
    let names: Vec<&str> = archive.entries().iter().map(|entry| entry.name.as_str()).collect();
    if names.len() != 3 || names.iter().copied().collect::<BTreeSet<_>>() != BTreeSet::from(["model.ifc", "issues.bcfzip", "receipt.json"]) {
        return Err("a pair must contain each declared member exactly once".into());
    }
    let receipt_bytes = archive.read("receipt.json", 4 * 1024 * 1024).map_err(|error| error.to_string())?;
    let receipt_text = std::str::from_utf8(&receipt_bytes).map_err(|error| error.to_string())?;
    let receipt: Receipt = from_json_str(receipt_text, JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
    if receipt.version != 1 || !matches!(receipt.dialect.as_str(), "ifc2x3" | "ifc4") || receipt.source_revision.len() != 64 || !receipt.source_revision.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) {
        return Err("invalid pair receipt".into());
    }
    if receipt.ifc.path != "model.ifc" || receipt.bcf.path != "issues.bcfzip" {
        return Err("invalid pair member path".into());
    }
    let ifc = archive.read("model.ifc", 128 * 1024 * 1024).map_err(|error| error.to_string())?;
    let bcf = archive.read("issues.bcfzip", 64 * 1024 * 1024).map_err(|error| error.to_string())?;
    for (member, data) in [(&receipt.ifc, &ifc), (&receipt.bcf, &bcf)] {
        if member.bytes != data.len() || member.sha256 != semio_framework_hash::sha256_hex(data) {
            return Err("pair member hash or size mismatch".into());
        }
    }
    if !unique_values(receipt.authored.values().cloned()) || !unique_values(receipt.topics.values().cloned()) || !unique_values(receipt.comments.values().cloned()) {
        return Err("duplicate pair identity".into());
    }
    for (id, guid) in &receipt.authored {
        if id.is_empty() || authored_global_id(id) != *guid { return Err("invalid authored component identity".into()); }
    }
    let document = if receipt.dialect == "ifc4" { codec::decode_ifc4(&ifc)? } else { codec::decode_document(&ifc)? };
    for guid in receipt.authored.values() {
        let count = document.instances.iter().filter(|instance| instance.primary().is_some_and(|(_, args)| args.first().and_then(|value| value.as_str()) == Some(guid.as_str()))).count();
        if count != 1 { return Err(format!("IFC root is absent or duplicated: {guid}")); }
    }
    for (guid, id) in receipt.topics.iter().chain(receipt.comments.iter()) {
        if super::bcf::guid_of(id) != *guid { return Err("invalid topic or comment identity".into()); }
    }
    let bcf_doc = super::bcf::read_document(&bcf)?;
    let mut topics = BTreeSet::new();
    let mut comments = BTreeSet::new();
    let guids: BTreeSet<&str> = receipt.authored.values().map(String::as_str).collect();
    for topic in &bcf_doc.topics {
        if !topics.insert(topic.guid.as_str()) || !receipt.topics.contains_key(&topic.guid) { return Err("unmapped BCF topic".into()); }
        for comment in &topic.comments {
            if !comments.insert(comment.guid.as_str()) || !receipt.comments.contains_key(&comment.guid) { return Err("unmapped BCF comment".into()); }
        }
        for viewpoint in &topic.viewpoints {
            if viewpoint.selection.iter().chain(viewpoint.exceptions.iter()).any(|guid| !guids.contains(guid.as_str())) { return Err("BCF component is absent from paired IFC".into()); }
        }
    }
    if topics.len() != receipt.topics.len() || comments.len() != receipt.comments.len() { return Err("unused topic or comment identity".into()); }
    Ok(VerifiedPair { ifc, bcf, receipt })
}

/// 📥️ The separately declared paired IFC/BCF import dialect.
pub const PAIR_DIALECT: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect {
    artifact_kind: "s.stdio.ifc-bcf", standard: semio_framework_artifact_reference::StandardId("1"), subset: semio_framework_artifact_reference::SubsetId::ANY,
};

/// 🔄️ Imports a verified pair while restoring the author identities from its receipt.
pub fn import_pair(pair: VerifiedPair) -> Result<(semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot, Vec<String>), String> {
    use semio_s_artifact_bim_model_ifc_2::standards::v1::subsets::any::io::import::ifc::{import_ifc2x3, import_ifc4};
    let (mut model, notes) = if pair.receipt.dialect == "ifc4" { import_ifc4(&pair.ifc)? } else { import_ifc2x3(&pair.ifc)? };
    let known: BTreeSet<String> = semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::classified(&model)
        .into_iter().map(|(id, _)| id).chain(model.spaces.keys().cloned()).chain(model.zones.keys().cloned()).chain(model.storeys.keys().cloned()).chain(model.openings.keys().cloned()).collect();
    if pair.receipt.authored.keys().any(|id| !known.contains(id)) { return Err("paired IFC did not import an authored component".into()); }
    let by_guid: BTreeMap<&str, &str> = pair.receipt.authored.iter().map(|(id, guid)| (guid.as_str(), id.as_str())).collect();
    let resolve = |guid: &str| by_guid.get(guid).map(|id| (*id).to_string());
    let imported = super::bcf::import_bcf(&pair.bcf, &resolve)?;
    if !imported.notes.is_empty() { return Err("paired BCF has unresolved components".into()); }
    for (guid, issue) in &imported.issues {
        let id = pair.receipt.topics.get(guid).ok_or("unmapped issue")?;
        if model.issues.contains_key(id) { return Err("duplicate imported issue".into()); }
        model.issues.cold_insert(id.clone(), issue.clone());
    }
    for (guid, comment) in &imported.comments {
        let id = pair.receipt.comments.get(guid).ok_or("unmapped comment")?;
        let mut comment = comment.clone();
        comment.issue = pair.receipt.topics.get(&comment.issue).ok_or("unmapped comment topic")?.clone();
        if model.issue_comments.contains_key(id) { return Err("duplicate imported comment".into()); }
        model.issue_comments.cold_insert(id.clone(), comment);
    }
    Ok((model, notes))
}

/// 🚪️ Registered decoder for the explicit paired artifact.
pub struct PairIntoModel;

impl semio_os_kernel::io::io_mechanism::Deserializer<semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot> for PairIntoModel {
    const FROM: semio_framework_artifact_reference::Dialect = PAIR_DIALECT;
    const FIDELITY: semio_framework::io_schema::IoFidelity = semio_framework::io_schema::IoFidelity::Lossy;

    async fn sniff(payload: &semio_framework::io_schema::IoPayload) -> semio_framework::io_schema::Confidence {
        let semio_framework::io_schema::IoPayload::Binary(bytes) = payload else { return semio_framework::io_schema::Confidence::None };
        let Ok(archive) = ZipArchive::parse(bytes) else { return semio_framework::io_schema::Confidence::None };
        let names: BTreeSet<&str> = archive.entries().iter().map(|entry| entry.name.as_str()).collect();
        if archive.entries().len() == 3 && names == BTreeSet::from(["model.ifc", "issues.bcfzip", "receipt.json"]) { semio_framework::io_schema::Confidence::High } else { semio_framework::io_schema::Confidence::None }
    }

    async fn deserialize(payload: &semio_framework::io_schema::IoPayload, control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> semio_framework::io_schema::IoResult<semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot> {
        use semio_framework::io_schema::{IoError, IoOutcome, IoPayload};
        use semio_framework_value::{ValueError, ValueRefusalKind};
        let IoPayload::Binary(bytes) = payload else { return Err(IoError::from_value_error(ValueError::literal(ValueRefusalKind::InvalidValue, "paired IFC/BCF is binary"))) };
        control.checkpoint()?;
        let pair = verify_pair(bytes).map_err(|message| IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, message)))?;
        control.checkpoint()?;
        let (model, notes) = import_pair(pair).map_err(|message| IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, message)))?;
        control.checkpoint()?;
        let diagnostics = notes.into_iter().map(|message| semio_framework_diagnostic::Diagnostic {
            code: semio_framework_diagnostic::FaultCode::new("bim.ifc.import.skipped"),
            severity: semio_framework_diagnostic::Severity::Warning,
            span: Default::default(), message, expected: None, scope: Default::default(),
        }).collect();
        Ok(IoOutcome { value: model, diagnostics })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_async::poll::resolve_ready;
    use semio_framework_deflate::zip_archive::ZipWriter;
    use semio_framework_test_original_snapshot_owners::{original_grant, with_decoding};
    use semio_os_kernel::io::io_mechanism::{Deserializer, IoRunControl};
    use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::Schema;
    use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::{model_to_artifact, testkit::house};
    use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{IssuePriority, IssueStatus};
    use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::Issue;

    fn pair() -> Vec<u8> {
        let mut model = house();
        model.issues.cold_insert("issue-1".into(), Issue {
            title: "Issue".into(), description: String::new(), status: IssueStatus::Open,
            priority: IssuePriority::Normal, assignee: String::new(), author: "author".into(),
            created: "2026-01-01".into(), labels: Vec::new(), elements: vec!["w-south".into(), "st-ground".into()],
            clash: None, viewpoint: None,
        });
        let artifact = model_to_artifact(Schema::Ifc4, &model).expect("IFC artifact");
        let bcf = artifact.export_bcf(&model).expect("BCF");
        let json = |value: &str| semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::String(value.to_string()));
        let authored = artifact.authored_guids().iter().map(|(id, guid)| format!("{}:{}", json(id), json(guid))).collect::<Vec<_>>().join(",");
        let topic = super::super::bcf::guid_of("issue-1");
        let receipt = format!("{{\"version\":1,\"dialect\":\"ifc4\",\"sourceRevision\":\"{}\",\"ifc\":{{\"path\":\"model.ifc\",\"sha256\":\"{}\",\"bytes\":{}}},\"bcf\":{{\"path\":\"issues.bcfzip\",\"sha256\":\"{}\",\"bytes\":{}}},\"authored\":{{{}}},\"topics\":{{{}:\"issue-1\"}},\"comments\":{{}}}}", "0".repeat(64), semio_framework_hash::sha256_hex(artifact.bytes()), artifact.bytes().len(), semio_framework_hash::sha256_hex(&bcf), bcf.len(), authored, json(&topic));
        let mut archive = ZipWriter::new();
        archive.add("model.ifc", artifact.bytes()).expect("IFC member");
        archive.add("issues.bcfzip", &bcf).expect("BCF member");
        archive.add("receipt.json", receipt.as_bytes()).expect("receipt");
        archive.finish().expect("pair")
    }

    #[test]
    fn registered_pair_restores_authored_identity_and_rejects_tampering() {
        use semio_framework::io_schema::IoPayload;
        let bytes = pair();
        let payload = IoPayload::Binary(bytes.clone());
        let imported = with_decoding(|owner| resolve_ready(<PairIntoModel as Deserializer<_>>::deserialize(&payload, &mut IoRunControl::decoding(owner.native(), original_grant())))).expect("paired import").value;
        assert_eq!(imported.issues["issue-1"].elements, ["w-south", "st-ground"]);
        let source = ZipArchive::parse(&bytes).expect("source pair");
        let mut ifc = source.read("model.ifc", 128 * 1024 * 1024).expect("IFC");
        ifc[0] ^= 1;
        let mut changed = ZipWriter::new();
        changed.add("model.ifc", &ifc).expect("IFC member");
        changed.add("issues.bcfzip", &source.read("issues.bcfzip", 64 * 1024 * 1024).expect("BCF")).expect("BCF member");
        changed.add("receipt.json", &source.read("receipt.json", 4 * 1024 * 1024).expect("receipt")).expect("receipt member");
        assert!(verify_pair(&changed.finish().expect("tampered pair")).is_err());
    }
}
