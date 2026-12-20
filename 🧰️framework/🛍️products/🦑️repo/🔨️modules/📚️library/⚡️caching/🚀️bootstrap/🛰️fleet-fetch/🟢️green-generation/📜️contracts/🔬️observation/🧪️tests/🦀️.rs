use super::*;
use semio_framework_io_base64::base64_standard_encode;
use serde_json::json;
use std::{fs, path::Path, time::{SystemTime, UNIX_EPOCH}};

const VECTORS: &str = include_str!("../../../../../../../../💻️client/🔌️mcp/🔨️build/🟢️green/🧪️tests/🔣️.json");
const ROSTER: &str = include_str!("../../../🧬️schema/🔣️.json");

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn scratch() -> Scratch {
    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, PathBuf::from);
    let salt = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let path = base.join(format!("green-{}-{salt}", std::process::id()));
    fs::create_dir_all(&path).unwrap();
    Scratch(path)
}

fn digest(bytes: &[u8]) -> String {
    let mut sha = Sha256::new();
    sha.update(bytes);
    hex_lower(&sha.finalize())
}

#[test]
fn shared_green_contract_vectors() {
    let vectors: Value = serde_json::from_str(VECTORS).unwrap();
    let roster: Value = serde_json::from_str(ROSTER).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors()
        .find(|path| path.join(".🧬semio").is_dir()).unwrap();
    let authored: Vec<_> = roster["definitions"]["Contracts"]["const"].as_array().unwrap().iter()
        .map(|row| fs::read(root.join(row["path"].as_str().unwrap())).unwrap()).collect();
    let encoded: Vec<_> = authored.iter().map(base64_standard_encode).collect();
    let scratch = scratch();
    let mut schema = CONTRACT.clone();
    schema["$ref"] = json!("#/definitions/Reply");
    let reply_contract = OwnedJsonSchemaValidator::compile(&schema.to_string()).unwrap();
    for row in vectors["cases"].as_array().unwrap() {
        let mut bytes = vec![0; vectors["prefixBytes"].as_u64().unwrap() as usize];
        for (index, witness) in authored.iter().enumerate() {
            if row["omitDocument"].as_u64() == Some(index as u64) {
                continue;
            }
            if row["mutateDocument"].as_u64() == Some(index as u64) {
                let offset = witness.iter().position(|byte| !byte.is_ascii_whitespace()).unwrap() + 1;
                bytes.extend_from_slice(&witness[..offset]);
                bytes.push(b' ');
                bytes.extend_from_slice(&witness[offset..]);
            } else {
                bytes.extend_from_slice(witness);
            }
        }
        fs::write(scratch.0.join("repo"), &bytes).unwrap();
        let wrong_digest = row["differentDigest"].as_bool().unwrap_or_default();
        let wrong_size = row["differentSize"].as_bool().unwrap_or_default();
        let cancelled = row["cancelled"].as_bool().unwrap_or_default();
        let size = bytes.len() + usize::from(wrong_size);
        let sha256 = if wrong_digest { "0".repeat(64) } else { digest(&bytes) };
        let mut input = json!({"version":1,"frontend":"repo","expected":{"sha256":sha256,"byteLength":size},"witnesses":encoded});
        let (qualified, witnesses) = request(&input.to_string(), &|| false).unwrap();
        let receipt = observe(scratch.0.clone(), qualified, witnesses, &|| cancelled);
        assert_eq!(receipt.is_some(), !wrong_digest && !wrong_size && !cancelled, "{}", row["name"]);
        if let Some(reply) = &receipt {
            reply_contract.validate_json(&serde_json::to_string(reply).unwrap()).unwrap();
            let oracle: Vec<_> = authored.iter().map(|witness| bytes.windows(witness.len()).any(|window| window == witness.as_slice())).collect();
            assert_eq!(reply.matches, oracle);
        }
        assert_eq!(receipt.is_some_and(|reply| reply.matches.into_iter().all(|found| found)), row["expected"].as_bool().unwrap(), "{}", row["name"]);
        input["frontend"] = json!("../repo");
        assert!(request(&input.to_string(), &|| false).is_none());
    }
}

#[test]
fn streaming_match_recovers_partial_prefix_across_chunks() {
    let mut witness = Witness::new(b"ababac".to_vec());
    for chunk in [b"ababa".as_slice(), b"ba", b"c"] {
        witness.observe(chunk);
    }
    assert!(witness.found());
}
