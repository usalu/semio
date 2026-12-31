use semio_os_channel_archive_ingress::{folder_archive_load::*, DocumentArchiveIngressSeal, FolderDocumentIdentity};

#[test]
fn folder_document_identity_matches_neutral_vectors_and_sqlite_blob_equality() {
    use std::{io::Write, process::{Command, Stdio}};
    let input = include_str!("../🧫️fixtures/📬️folder-load-wire/🪪️identity.json");
    let rows: Vec<serde_json::Value> = serde_json::from_str(input).unwrap();
    for row in &rows {
        let witness = (row["witness"][0].as_u64().unwrap(), row["witness"][1].as_u64().unwrap());
        let current = (row["currentWitness"][0].as_u64().unwrap(), row["currentWitness"][1].as_u64().unwrap());
        let identity = FolderDocumentIdentity::from_label(row["document"].as_str().unwrap(), witness).unwrap();
        assert_eq!(identity.matches_witness(Some(current)), row["witnessMatch"].as_bool().unwrap());
        assert!(!identity.matches_witness(None));
        assert_eq!(identity.matches(row["history"].as_str().unwrap()), row["match"].as_bool().unwrap());
    }
    assert!(FolderDocumentIdentity::from_label("", (7, 9)).is_none());
    assert!(FolderDocumentIdentity::from_label("a\n", (7, 9)).is_none());
    assert!(FolderDocumentIdentity::from_label(&"a".repeat(513), (7, 9)).is_none());
    assert!(FolderDocumentIdentity::from_label(&"😀".repeat(512), (7, 9)).is_some());
    let script = r#"import{Database}from'bun:sqlite';const rows=JSON.parse(await Bun.stdin.text());const db=new Database(':memory:');const q=db.query('SELECT CAST(? AS BLOB)=CAST(? AS BLOB) AS same, ?=? AND ?=? AS witness');await Bun.write(Bun.stdout,JSON.stringify(rows.map(r=>{const x=q.get(r.document,r.history,r.witness[0],r.currentWitness[0],r.witness[1],r.currentWitness[1]);return [Boolean(x.same),Boolean(x.witness)]})));db.close()"#;
    let mut child = Command::new("bun").args(["-e", script]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let actual: Vec<(bool, bool)> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(actual, rows.iter().map(|row| (row["match"].as_bool().unwrap(), row["witnessMatch"].as_bool().unwrap())).collect::<Vec<_>>());
}

fn hex(text: &str) -> Vec<u8> {
    (0..text.len() / 2).map(|at| u8::from_str_radix(&text[2 * at..2 * at + 2], 16).unwrap()).collect()
}

fn key(row: &serde_json::Value) -> FolderArchiveLoadKey {
    let field = |name: &str| row["key"][name].as_u64().unwrap();
    FolderArchiveLoadKey { instance: field("instance") as u32, activation: field("activation"), lifetime: field("lifetime"), sequence: field("sequence") }
}

#[test]
fn folder_archive_load_wire_matches_the_language_neutral_law() {
    let operations: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📬️folder-load-wire/🔢️operation.json")).unwrap();
    for row in operations.as_array().unwrap() {
        let sequence = row["sequence"].as_str().unwrap().parse::<u64>().unwrap();
        let expected = row["operation"].as_str().map(|value| value.parse::<u64>().unwrap());
        assert_eq!(FolderArchiveLoadKey { instance: 1, activation: 0, lifetime: 0, sequence }.operation(), expected);
    }
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📬️folder-load-wire/🔣️.json")).unwrap();
    for row in law["requests"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let wire = hex(row["wireHex"].as_str().unwrap());
        let bytes = row.get("bytes").map(|value| hex(value.as_str().unwrap())).unwrap_or_default();
        let (document, schema) = (row["document"].as_str().unwrap_or(""), row["schema"].as_str().unwrap_or(""));
        let action = match row["action"].as_str().unwrap() {
            "begin" => FolderArchiveLoadAction::Begin { seal: DocumentArchiveIngressSeal { bytes: row["extent"].as_u64().unwrap() as usize, sha256: hex(row["sha256"].as_str().unwrap()).try_into().unwrap() }, document, schema },
            "begin-copy" => FolderArchiveLoadAction::BeginCopy { seal: DocumentArchiveIngressSeal { bytes: row["extent"].as_u64().unwrap() as usize, sha256: hex(row["sha256"].as_str().unwrap()).try_into().unwrap() }, document, schema },
            "page" => FolderArchiveLoadAction::Page { offset: row["offset"].as_u64().unwrap() as u32, bytes: &bytes },
            "finish" => FolderArchiveLoadAction::Finish,
            "publish" => FolderArchiveLoadAction::Publish,
            _ => FolderArchiveLoadAction::Cancel,
        };
        let request = FolderArchiveLoadRequest { key: key(row), action };
        assert!(FolderArchiveLoadRequest::is_wire(&wire), "{name}");
        assert_eq!(request.encode().expect(name), wire, "{name}");
        assert_eq!(FolderArchiveLoadRequest::decode(&wire).expect(name), request, "{name}");
        let mut truncated = wire.clone();
        truncated.truncate(wire.len() - 1);
        assert!(FolderArchiveLoadRequest::decode(&truncated).is_none() || matches!(action, FolderArchiveLoadAction::Page { .. } | FolderArchiveLoadAction::Begin { .. } | FolderArchiveLoadAction::BeginCopy { .. }), "{name}");
    }
    for row in law["replies"].as_array().unwrap() {
        let name = row["reply"].as_str().unwrap();
        let wire = hex(row["wireHex"].as_str().unwrap());
        let padding = vec![0u8; row["length"].as_u64().unwrap() as usize];
        let action = match row["action"].as_str().unwrap() {
            "begin" => FolderArchiveLoadAction::Begin { seal: DocumentArchiveIngressSeal { bytes: 6, sha256: [0; 32] }, document: "d", schema: "s" },
            "begin-copy" => FolderArchiveLoadAction::BeginCopy { seal: DocumentArchiveIngressSeal { bytes: 6, sha256: [0; 32] }, document: "d", schema: "s" },
            "page" => FolderArchiveLoadAction::Page { offset: row["offset"].as_u64().unwrap() as u32, bytes: &padding },
            "finish" => FolderArchiveLoadAction::Finish,
            "publish" => FolderArchiveLoadAction::Publish,
            _ => FolderArchiveLoadAction::Cancel,
        };
        let request = FolderArchiveLoadRequest { key: key(row), action };
        let reply = match name {
            "pending" => FolderArchiveLoadReply::Pending,
            "admitted" => FolderArchiveLoadReply::Admitted { activation: row["activation"].as_u64().unwrap(), lifetime: row["lifetime"].as_u64().unwrap() },
            "received" => FolderArchiveLoadReply::Received { through: row["through"].as_u64().unwrap() as u32 },
            "verified" => FolderArchiveLoadReply::Verified,
            "submitted" => FolderArchiveLoadReply::Submitted,
            "closed" => FolderArchiveLoadReply::Closed,
            _ => FolderArchiveLoadReply::Refused,
        };
        assert!(FolderArchiveLoadReply::is_wire(&wire), "{name}");
        let mut encoded = Vec::with_capacity(FolderArchiveLoadReply::MAXIMUM_BYTES);
        assert!(reply.encode_into(request, &mut encoded), "{name}");
        assert_eq!(encoded, wire, "{name}");
        assert_eq!(FolderArchiveLoadReply::decode(request, &wire), Some(reply), "{name}");
    }
}

#[test]
fn request_encoder_refuses_unscoped_keys_from_the_shared_corpus() {
 let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("../🧫️fixtures/📬️folder-load-wire/🗝️key.json")).unwrap();
 for row in rows {
  let number = |name: &str| row[name].as_str().unwrap().parse::<u64>().unwrap();
  let key = FolderArchiveLoadKey { instance: number("instance") as u32, activation: number("activation"), lifetime: number("lifetime"), sequence: number("sequence") };
  let seal = DocumentArchiveIngressSeal { bytes: 6, sha256: [0; 32] };
  let action = match row["action"].as_str().unwrap() { "begin" => FolderArchiveLoadAction::Begin { seal, document: "d", schema: "s" }, "begin-copy" => FolderArchiveLoadAction::BeginCopy { seal, document: "d", schema: "s" }, "page" => FolderArchiveLoadAction::Page { offset: 0, bytes: &[1] }, "finish" => FolderArchiveLoadAction::Finish, "publish" => FolderArchiveLoadAction::Publish, _ => FolderArchiveLoadAction::Cancel };
  let request = FolderArchiveLoadRequest { key, action };
  let encoded = request.encode();
  assert_eq!(encoded.is_some(), row["valid"].as_bool().unwrap(), "{row}");
  if let Some(bytes) = encoded { assert_eq!(FolderArchiveLoadRequest::decode(&bytes), Some(request)); }
 }
}
