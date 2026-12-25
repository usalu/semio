//! 🧪️ The Rust twin of the external link rule over the language-neutral fixture.

use super::*;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔗️external-link/🔣️.json")).unwrap()
}

#[test]
fn addresses_are_accepted_and_refused_as_the_fixture_says() {
    let fixture = fixture();
    assert_eq!(fixture["maximumBytes"], EXTERNAL_LINK_MAX_BYTES);
    for row in fixture["addresses"].as_array().unwrap() {
        assert_eq!(is_external_link(row["address"].as_str().unwrap()), row["accepted"].as_bool().unwrap(), "{}", row["id"]);
    }
}

#[test]
fn the_length_limit_counts_bytes() {
    let prefix = "https://example.com/";
    let fitting = format!("{prefix}{}", "a".repeat(EXTERNAL_LINK_MAX_BYTES - prefix.len()));
    assert!(is_external_link(&fitting));
    assert!(!is_external_link(&format!("{fitting}a")));
    assert!(!is_external_link(&format!("{prefix}{}", "ö".repeat(EXTERNAL_LINK_MAX_BYTES / 2))));
}

#[test]
fn notices_match_the_fixture() {
    let fixture = fixture();
    for (key, (en, de)) in [("refused", EXTERNAL_LINK_REFUSED_NOTICE), ("failed", EXTERNAL_LINK_FAILED_NOTICE)] {
        assert_eq!(fixture["notices"][key]["en"], en);
        assert_eq!(fixture["notices"][key]["de"], de);
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_native_opener_takes_the_address_as_one_argument_without_a_shell() {
    let address = "https://example.com/?a=1&b=$(id);c|d";
    let command = external_link_command(address).unwrap();
    assert_eq!(command.get_args().last().unwrap(), address);
    let program = std::path::Path::new(command.get_program()).file_stem().unwrap().to_string_lossy().to_ascii_lowercase();
    assert!(!["sh", "bash", "zsh", "cmd", "powershell"].contains(&program.as_str()));
    assert!(external_link_command("file:///etc/passwd").is_none());
}
