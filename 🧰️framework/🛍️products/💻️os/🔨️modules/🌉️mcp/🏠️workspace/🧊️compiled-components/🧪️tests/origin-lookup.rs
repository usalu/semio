//! 🔑️ The poll-hot origin lookup answers exactly like a fresh resolve and still sees every change.

use super::*;
use serde_json::Value;
use semio_plugin_host::GuestRuntime as _;

fn key(hex: &str) -> [u8; 32] {
    assert_eq!(hex.len(), 64);
    std::array::from_fn(|at| u8::from_str_radix(&hex[at * 2..at * 2 + 2], 16).unwrap())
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
    let origin = native_instance_origin(&shared, &published, &scope).unwrap();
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

#[test]
fn native_origin_refuses_foreign_runtime_and_same_hash_foreign_compiled_parent() {
    let rows: Value = serde_json::from_str(include_str!("🧫️fixtures/origin-identity.json")).unwrap();
    let mut bytes = publication_tests::prepared_component();
    bytes.extend_from_slice(b"\0\x05\x04efgh");
    let shared = shared_plugin_runtime().unwrap();
    let scope = ActivationScope::detached();
    let hash = scoped_component_hash(&bytes, &scope).unwrap();
    let published = scoped_compiled_component(shared.as_ref(), "origin-identity-fixture", ComponentBytes::Held(&bytes), &scope).unwrap();
    let package = semio_plugin_host::PackageRef { package: semio_plugin_host::PackageId("origin-identity-fixture".into()), hash: semio_plugin_host::PackageHash(hash) };
    let foreign_compiled = semio_framework_async::block_on(shared.compile(&package, &bytes)).unwrap();
    assert_eq!(foreign_compiled.package_hash, published.package_hash);
    assert!(!foreign_compiled.same_origin(&published));
    let foreign_runtime = Arc::new(GuestRuntimes::Owned(OwnedRuntime::new(semio_framework_job::default_now_us)));
    for row in rows.as_array().unwrap() {
        let runtime = if row["sameRuntime"].as_bool().unwrap() { &shared } else { &foreign_runtime };
        let compiled = if row["sameCompiled"].as_bool().unwrap() { &published } else { &foreign_compiled };
        let token = semio_framework_async::CancelToken::root_now();
        if row["cancelled"].as_bool().unwrap() { token.cancel_now(); }
        let request_scope = ActivationScope::new(token, |_, _| {});
        assert_eq!(native_instance_origin(runtime, compiled, &request_scope).is_ok(), row["accepted"].as_bool().unwrap(), "{}", row["id"]);
    }
}
