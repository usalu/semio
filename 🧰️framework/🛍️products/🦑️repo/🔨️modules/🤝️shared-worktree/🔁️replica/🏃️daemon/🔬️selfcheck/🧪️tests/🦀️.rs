//! 🧪️ The self-check accepts the catalogues of this binary, proves a boot on scratch directories and reports the first problem.

use super::*;

#[test]
fn the_catalogues_and_schemas_of_this_binary_pass_and_a_broken_one_is_named() {
    for (name, text) in CATALOGUES { assert_eq!(catalogue(name, text), Ok(1), "{name}"); }
    for (name, text) in SCHEMAS { assert_eq!(schema(name, text), Ok(1), "{name}"); }
    assert!(catalogue("x", "{\"version\":1,\"messages\":{}}").unwrap_err().contains("languages must be a non-empty list"));
    assert!(catalogue("x", "{\"languages\":[\"en\",\"de\"],\"messages\":{\"k\":{\"en\":\"a\"}}}").unwrap_err().contains("k has no de text"));
    assert!(schema("x", "{\"definitions\":{}}").is_err());
}

#[test]
fn two_scratch_daemons_boot_and_carry_a_file() {
    let _serial = crate::tests::serial();
    let report = check(Duration::from_secs(60), &|| false);
    assert_eq!(report.error, None);
    assert!(report.ok && report.texts == 3 && report.schemas == 1);
    assert_eq!(report.to_value()["version"], 1);
}
