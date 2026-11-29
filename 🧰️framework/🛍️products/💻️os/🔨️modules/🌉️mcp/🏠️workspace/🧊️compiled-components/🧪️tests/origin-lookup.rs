//! 🔑️ The poll-hot origin lookup answers exactly like a fresh resolve and still sees every change.

use super::*;
use serde_json::Value;

fn key(hex: &str) -> [u8; 32] {
    let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|index| u8::from_str_radix(&hex[index..index + 2], 16).unwrap()).collect();
    std::array::from_fn(|at| bytes[at % bytes.len()])
}

#[test]
fn folded_package_hash_map_matches_a_standard_map_for_every_fixture_step() {
    let law: Value = serde_json::from_str(include_str!("🧫️fixtures/origin-lookup.json")).unwrap();
    let mut folded: PackageHashMap<u64> = Default::default();
    let mut standard: HashMap<[u8; 32], u64> = HashMap::new();
    for row in law["steps"].as_array().unwrap() {
        let hash = key(row["hash"].as_str().unwrap());
        match row["op"].as_str().unwrap() {
            "insert" => {
                let value = row["value"].as_u64().unwrap();
                assert_eq!(folded.insert(hash, value), standard.insert(hash, value));
            }
            "remove" => assert_eq!(folded.remove(&hash), standard.remove(&hash)),
            "get" => {
                assert_eq!(folded.get(&hash).copied(), row["expect"].as_u64());
                assert_eq!(folded.get(&hash), standard.get(&hash));
            }
            op => panic!("unknown fixture op {op}"),
        }
    }
}

#[test]
fn repeated_origin_resolution_equals_a_fresh_resolve_and_unknown_origins_refuse() {
    let mut bytes = publication_tests::prepared_component();
    bytes.extend_from_slice(b"\0\x05\x04abcd");
    let shared = shared_plugin_runtime().unwrap();
    let scope = ActivationScope::detached();
    let hash = scoped_component_hash(&bytes, &scope).unwrap();
    let published = scoped_compiled_component(shared.as_ref(), "origin-lookup-fixture", ComponentBytes::Held(&bytes), &scope).unwrap();
    let origin = native_instance_origin(hash).unwrap();
    let fresh = cached_component(hash, &scope).unwrap().unwrap();
    assert!(fresh.same_origin(&published));
    compiled_components().lock().unwrap().get_mut(&hash).unwrap().homes = 1;
    for _ in 0..3 {
        let mut seen = false;
        let available = (origin.resolve)(origin.cache_identity, hash, &mut |_, compiled| {
            seen = compiled.same_origin(&fresh);
            Ok(())
        })
        .unwrap();
        assert!(available && seen);
    }
    compiled_components().lock().unwrap().get_mut(&hash).unwrap().homes = 0;
    let mut other = hash;
    other[0] ^= 1;
    assert!((origin.resolve)(origin.cache_identity, other, &mut |_, _| Ok(())).is_err());
    assert!((origin.resolve)(origin.cache_identity + 1, hash, &mut |_, _| Ok(())).is_err());
}
