//! 🧪️ The sizing laws against the TypeScript oracle of the elastic module.

use semio_framework_io_ordered_json::Json;
use semio_framework_repo_cache_elastic::*;

fn rule() -> Json { Json::parse(include_str!("../../🔣️policy.json")).unwrap().get("elastic").unwrap().get("products").unwrap().clone() }

#[test]
fn caps_follow_the_platform_limits_of_the_shard_schema() {
    assert_eq!(image_cap_bytes("darwin"), Some(34359738368.0));
    assert_eq!(image_cap_bytes("win32"), Some(68719476736.0));
    assert_eq!(image_cap_bytes("freebsd"), None);
}

#[test]
fn the_oracle_cases_of_the_typescript_module_hold() {
    let cases = Json::parse(include_str!("📄️oracle.json")).expect("oracle");
    for case in cases.get("growth").unwrap().as_array() {
        let n = |key: &str| case.get(key).unwrap().as_f64().unwrap();
        assert_eq!(growth(&rule(), "darwin", n("capacity"), n("hostFree"), n("allocated")), n("expected"), "{}", case.get("name").unwrap().display().unwrap());
    }
    for case in cases.get("share").unwrap().as_array() {
        let n = |key: &str| case.get(key).unwrap().as_f64().unwrap();
        assert_eq!(host_share_capacity(n("declared"), n("percent"), n("hostFree"), n("need")), n("expected"));
    }
    for case in cases.get("fit").unwrap().as_array() {
        let n = |key: &str| case.get(key).unwrap().as_f64().unwrap();
        assert_eq!(host_fit_capacity(n("capacity"), n("hostFree"), n("initial")), n("expected"));
    }
}
