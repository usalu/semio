//! 🧪️ The hashes, the curve and the signer against the vectors the TypeScript signer produced with `node:crypto`.

use crate::primitives::{base64url, ed25519, hex, sha256, sha512, unbase64url};
use crate::registration;
use crate::signer::{content_hash, seed_of, target_of, Audience, Signer};
use serde_json::Value;

fn vectors() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("vectors") }

fn bytes(text: &str) -> Vec<u8> { (0..text.len() / 2).map(|at| u8::from_str_radix(&text[at * 2..at * 2 + 2], 16).expect("hex")).collect() }

#[test]
fn the_hashes_and_base64url_equal_node_crypto() {
    for row in vectors()["hashes"].as_array().expect("hashes") {
        let text = row["text"].as_str().expect("text").as_bytes();
        assert_eq!(hex(&sha256(text)), row["sha256"].as_str().expect("sha256"));
        assert_eq!(hex(&sha512(text)), row["sha512"].as_str().expect("sha512"));
        assert_eq!(base64url(text), row["base64url"].as_str().expect("base64url"));
        assert_eq!(unbase64url(row["base64url"].as_str().expect("base64url")).expect("decoded"), text);
    }
}

#[test]
fn the_signatures_equal_node_crypto() {
    for key in vectors()["keys"].as_array().expect("keys") {
        let seed: [u8; 32] = bytes(key["seed"].as_str().expect("seed")).try_into().expect("seed length");
        assert_eq!(hex(&ed25519::public_key(&seed)), key["publicKey"].as_str().expect("public key"));
        assert_eq!(seed_of(key["pkcs8"].as_str().expect("pkcs8")), Some(seed));
        for row in key["signatures"].as_array().expect("signatures") {
            assert_eq!(hex(&ed25519::sign(&seed, row["message"].as_str().expect("message").as_bytes())), row["signature"].as_str().expect("signature"));
        }
    }
}

#[test]
fn the_signed_headers_equal_the_typescript_signer() {
    let vectors = vectors();
    let identity = &vectors["identity"];
    let seed: [u8; 32] = bytes(identity["seed"].as_str().expect("seed")).try_into().expect("seed length");
    let signer = Signer::from_seed(identity["originId"].as_str().expect("origin"), identity["role"].as_str().expect("role"), seed);
    for row in vectors["requests"].as_array().expect("requests") {
        let input = &row["input"];
        let audience = if input["audience"] == "cache" { Audience::Cache } else { Audience::Execution };
        let [authorization, content] = signer.sign(audience, input["method"].as_str().expect("method"), input["target"].as_str().expect("target"), input["content"].as_str(), input["now"].as_i64().expect("now"), input["nonce"].as_str().expect("nonce"));
        assert_eq!(authorization.1, row["headers"]["authorization"].as_str().expect("authorization"));
        assert_eq!(content.1, row["headers"]["x-semio-content-sha256"].as_str().expect("content"));
    }
    assert_eq!(content_hash(b"body"), hex(&sha256(b"body")));
}

#[test]
fn the_signed_target_is_the_path_and_query() {
    for row in vectors()["targets"].as_array().expect("targets") {
        assert_eq!(target_of(row[0].as_str().expect("url")), row[1].as_str().expect("target"));
    }
}

#[test]
fn nonces_do_not_repeat() {
    let all: std::collections::BTreeSet<String> = (0..64).map(|_| crate::signer::nonce()).collect();
    assert_eq!(all.len(), 64);
}

#[test]
fn signatures_verify_under_their_public_key_and_nothing_else() {
    for key in vectors()["keys"].as_array().expect("keys") {
        let public: [u8; 32] = bytes(key["publicKey"].as_str().expect("public key")).try_into().expect("public length");
        for row in key["signatures"].as_array().expect("signatures") {
            let message = row["message"].as_str().expect("message");
            let signature: [u8; 64] = bytes(row["signature"].as_str().expect("signature")).try_into().expect("signature length");
            assert!(ed25519::verify(&public, message.as_bytes(), &signature));
            assert!(!ed25519::verify(&public, format!("{message}!").as_bytes(), &signature));
            let mut bent = signature;
            bent[40] ^= 1;
            assert!(!ed25519::verify(&public, message.as_bytes(), &bent));
        }
    }
}

#[test]
fn a_registration_of_the_typescript_signer_yields_its_origin_key() {
    let text = include_str!("🧫️fixtures/📇️registration.json");
    let key = registration::origin_key_of(text.as_bytes(), "g1-m01").expect("origin key");
    assert_eq!(key, serde_json::from_str::<serde_json::Value>(text).expect("json")["origin"].as_str().expect("origin"));
    assert_eq!(registration::origin_key_of(text.as_bytes(), "g1-m02"), None);
    assert_eq!(registration::origin_key_of(text.replace("\"sequence\":1", "\"sequence\":2").as_bytes(), "g1-m01"), None);
    assert_eq!(registration::origin_key_of(text.replace("g1-m01", "g1-m02").as_bytes(), "g1-m02"), None);
}

#[test]
fn the_origin_key_is_read_from_the_first_store_that_registers_it() {
    let directory = std::env::temp_dir().join(format!("semio-registration-{}", std::process::id()));
    let target = registration::path(&directory, "g1-m01");
    std::fs::create_dir_all(target.parent().expect("parent")).expect("directory");
    std::fs::write(&target, include_str!("🧫️fixtures/📇️registration.json")).expect("write");
    let missing = directory.join("none");
    assert!(registration::read_origin_key(&[&missing, &directory], "g1-m01").is_some());
    assert_eq!(registration::read_origin_key(&[&missing], "g1-m01"), None);
    assert_eq!(registration::read_origin_key(&[&directory], "../g1-m01"), None);
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_registration_is_read_from_the_store_every_time_never_from_a_cached_view() {
    let directory = std::env::temp_dir().join(format!("semio-registration-fresh-{}", std::process::id()));
    let target = registration::path(&directory, "g1-m01");
    assert_eq!(registration::read_origin_key(&[&directory], "g1-m01"), None);
    std::fs::create_dir_all(target.parent().expect("parent")).expect("directory");
    std::fs::write(&target, "{").expect("torn write");
    assert_eq!(registration::read_origin_key(&[&directory], "g1-m01"), None);
    std::fs::write(&target, include_str!("🧫️fixtures/📇️registration.json")).expect("write");
    assert!(registration::read_origin_key(&[&directory], "g1-m01").is_some(), "a registration that appears after a failed read is seen at once");
    std::fs::write(&target, include_str!("🧫️fixtures/📇️registration.json").replace("\"sequence\":1", "\"sequence\":2")).expect("tamper");
    assert_eq!(registration::read_origin_key(&[&directory], "g1-m01"), None, "a replaced registration is never answered from an earlier read");
    let _ = std::fs::remove_dir_all(&directory);
}
