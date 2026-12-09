use super::*;
use semio_framework_repo_fleet_identity::primitives::{ed25519, hex};
use sha2::{Digest, Sha256};

fn unhex(text: &str) -> Vec<u8> { (0..text.len() / 2).map(|index| u8::from_str_radix(&text[2 * index..2 * index + 2], 16).unwrap()).collect() }
fn unhex32(text: &str) -> [u8; 32] { unhex(text).try_into().unwrap() }

fn headers_of(value: &serde_json::Value) -> Vec<(String, String)> { value.as_object().unwrap().iter().map(|(name, text)| (name.clone(), text.as_str().unwrap().to_owned())).collect() }

#[test]
fn x25519_matches_rfc_7748() {
    let scalar = unhex32("a546e36bf0527c9d3b16154b82465edd62144c0ac1fc5a18506a2244ba449ac4");
    let point = unhex32("e6db6867583030db3594c1a424b15f7c726624ec26b3353b10a903a6d0ab1c4c");
    assert_eq!(hex(&x25519::scalar_mult(&scalar, &point)), "c3da55379de9c6908e94ea4df28d084f32eccf03491c71f754b4075577a28552");
    let alice = unhex32("77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a");
    let bob = unhex32("5dab087e624a8a4b79e17f8b83800ee66f3bb1292618b6fd1c2f8b27ff88e0eb");
    assert_eq!(hex(&x25519::public_key(&alice)), "8520f0098930a754748b7ddcb43ef75a0dbf3a0d26381af4eba4a98eaa9b4e6a");
    assert_eq!(hex(&x25519::public_key(&bob)), "de9edb7d7b7dc1b4d35b61c2ece435373f8343c85b78674dadfc7e146f882b4f");
    let shared = x25519::scalar_mult(&alice, &x25519::public_key(&bob));
    assert_eq!(shared, x25519::scalar_mult(&bob, &x25519::public_key(&alice)));
    assert_eq!(hex(&shared), "4a5d9d5ba4ce2de1728e3bf480350f25e07e21c947d19e3376f09b3c1e161742");
}

#[test]
fn hkdf_matches_rfc_5869_and_hmac_matches_sha2() {
    let okm = kdf::hkdf_sha256(&[0x0b; 22], &unhex("000102030405060708090a0b0c"), &unhex("f0f1f2f3f4f5f6f7f8f9"), 42);
    assert_eq!(hex(&okm), "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865");
    for key_length in [0usize, 5, 64, 65, 200] {
        let key: Vec<u8> = (0..key_length).map(|index| index as u8).collect();
        let message = b"hmac cross-check against the sha2 crate";
        let mut block = [0u8; 64];
        if key.len() > 64 { block[..32].copy_from_slice(&Sha256::digest(&key)); } else { block[..key.len()].copy_from_slice(&key); }
        let inner = Sha256::new().chain_update(block.map(|byte| byte ^ 0x36)).chain_update(message).finalize();
        let outer = Sha256::new().chain_update(block.map(|byte| byte ^ 0x5c)).chain_update(inner).finalize();
        assert_eq!(kdf::hmac_sha256(&key, message).to_vec(), outer.to_vec());
    }
}

#[test]
fn aes_gcm_matches_nist_test_cases() {
    let sealed = gcm::seal(&[0; 32], &[0; 12], &[], &[0; 16]);
    assert_eq!(hex(&sealed), "cea7403d4d606b6e074ec5d3baf39d18d0d1c8a799996bf0265b98b5d48ab919");
    let key = unhex32("feffe9928665731c6d6a8f9467308308feffe9928665731c6d6a8f9467308308");
    let iv: [u8; 12] = unhex("cafebabefacedbaddecaf888").try_into().unwrap();
    let aad = unhex("feedfacedeadbeeffeedfacedeadbeefabaddad2");
    let plain = unhex("d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39");
    let sealed = gcm::seal(&key, &iv, &aad, &plain);
    assert_eq!(hex(&sealed), "522dc1f099567d07f47f37a32a84427d643a8cdcbfe5c0c97598a2bd2555d1aa8cb08e48590dbb3da7b08b1056828838c5f61e6393ba7a0abcc9f66276fc6ece0f4e1768cddf8853bb2d551b");
    assert_eq!(gcm::open(&key, &iv, &aad, &sealed), Some(plain));
    let mut broken = sealed.clone();
    broken[3] ^= 1;
    assert_eq!(gcm::open(&key, &iv, &aad, &broken), None);
    assert_eq!(gcm::open(&key, &iv, b"other", &sealed), None);
    assert_eq!(gcm::open(&key, &iv, &aad, &sealed[..10]), None);
}

#[test]
fn the_vectors_of_node_crypto_are_reproduced_in_both_directions() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for vector in fixture["vectors"].as_array().unwrap() {
        let text = |name: &str| vector[name].as_str().unwrap();
        let group = text("group");
        let origin = unhex32(text("originSeed"));
        let server_public = x25519::from_ed25519_public(&ed25519::public_key(&origin)).unwrap();
        assert_eq!(hex(&server_public), text("serverX25519"));
        let head = &vector["request"]["head"];
        let request = Request { method: head["method"].as_str().unwrap().to_owned(), target: head["target"].as_str().unwrap().to_owned(), headers: headers_of(&head["headers"]), body: unhex(vector["request"]["bodyHex"].as_str().unwrap()) };
        let now = vector["timestamp"].as_u64().unwrap();
        let nonce: [u8; 16] = unbase64url(text("nonce")).unwrap().try_into().unwrap();
        let outgoing = seal_request(&server_public, group, &request, now, Some((unhex32(text("askerSeed")), nonce))).unwrap();
        assert_eq!(outgoing.header, text("requestHeader"), "{}", text("name"));
        assert_eq!(hex(&outgoing.body), text("requestCiphertext"), "{}", text("name"));
        let private = x25519::from_ed25519_seed(&origin);
        let incoming = open_request(&private, group, Some(&outgoing.header), &outgoing.body, now, SKEW_MILLISECONDS).unwrap();
        assert_eq!(incoming.request, request);
        let reply_head = &vector["reply"]["head"];
        let reply = Reply { status: reply_head["status"].as_u64().unwrap() as u16, headers: headers_of(&reply_head["headers"]), body: unhex(vector["reply"]["bodyHex"].as_str().unwrap()) };
        let (header, body) = incoming.seal(&reply, Some(unhex32(text("serverSeed")))).unwrap();
        assert_eq!(header, text("replyHeader"), "{}", text("name"));
        assert_eq!(hex(&body), text("replyCiphertext"), "{}", text("name"));
        assert_eq!(outgoing.open(Some(&header), &unhex(text("replyCiphertext"))).unwrap(), reply);
    }
}

fn pair() -> ([u8; 32], [u8; 32], Request) {
    let private = x25519::from_ed25519_seed(&[7; 32]);
    let request = Request { method: "POST".into(), target: "/semio/claim/ü?\"a\\b".into(), headers: vec![("x-note".into(), "tab\t line\n \u{1}é😀".into())], body: vec![1, 2, 3] };
    (private, x25519::public_key(&private), request)
}

#[test]
fn a_random_exchange_round_trips_and_every_change_is_refused() {
    let (private, public, request) = pair();
    let outgoing = seal_request(&public, "g1", &request, 1_000_000, None).unwrap();
    let incoming = open_request(&private, "g1", Some(&outgoing.header), &outgoing.body, 1_000_500, SKEW_MILLISECONDS).unwrap();
    assert_eq!(incoming.request, request);
    let reply = Reply { status: 404, headers: vec![("x-semio-time".into(), "1".into())], body: Vec::new() };
    let (header, body) = incoming.seal(&reply, None).unwrap();
    assert_eq!(outgoing.open(Some(&header), &body).unwrap(), reply);
    assert_eq!(outgoing.open(None, &body).unwrap_err(), Refusal::Malformed);
    let mut changed = body;
    changed[0] ^= 1;
    assert_eq!(outgoing.open(Some(&header), &changed).unwrap_err(), Refusal::Decrypt);
    assert_eq!(open_request(&private, "g1", Some(&outgoing.header), &outgoing.body, 1_000_000 + SKEW_MILLISECONDS + 1, SKEW_MILLISECONDS).unwrap_err(), Refusal::Clock);
    assert_eq!(open_request(&private, "g2", Some(&outgoing.header), &outgoing.body, 1_000_000, SKEW_MILLISECONDS).unwrap_err(), Refusal::Decrypt);
    assert_eq!(open_request(&x25519::from_ed25519_seed(&[8; 32]), "g1", Some(&outgoing.header), &outgoing.body, 1_000_000, SKEW_MILLISECONDS).unwrap_err(), Refusal::Decrypt);
    for bad in [None, Some("2.a.1.b"), Some("1.short.1.b"), Some("1.x.1")] {
        assert_eq!(open_request(&private, "g1", bad, &outgoing.body, 1_000_000, SKEW_MILLISECONDS).unwrap_err(), Refusal::Malformed);
    }
}

#[test]
fn the_exchange_keys_of_an_origin_come_from_its_spki_and_pkcs8() {
    let seed = [9u8; 32];
    let spki = base64url(&[&[0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00][..], &ed25519::public_key(&seed)].concat());
    let pkcs8 = base64url(&[&[0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20][..], &seed].concat());
    assert_eq!(x25519::public_key(&exchange_private(&pkcs8).unwrap()), exchange_public(&spki).unwrap());
    assert_eq!(exchange_public("AAAA").unwrap_err(), Refusal::Malformed);
    assert_eq!(exchange_private("AAAA").unwrap_err(), Refusal::Malformed);
}
