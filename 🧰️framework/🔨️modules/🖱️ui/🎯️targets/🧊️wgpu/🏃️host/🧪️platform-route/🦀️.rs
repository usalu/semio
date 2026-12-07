//! 🧪️ Neutral platform registration and resident-recipient routing.
#[test]
fn platform_read_requires_supported_owner_and_retains_resident() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows {
        let platform = row["platform"].as_str().unwrap();
        let supported = matches!(platform, "macos" | "windows");
        assert_eq!(super::native_clipboard_read_route(supported, row["registered"].as_bool().unwrap(), row["resident"].as_bool().unwrap()), row["read"].as_bool().unwrap(), "{platform}");
    }
}
