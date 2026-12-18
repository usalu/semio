//! 🛟️ The native fallback of the Rust compiler custody: a Darwin host that never provisioned the case-sensitive compiler partition runs its Cargo session on the plain machine-state store `.cache/b/r/m` of any other platform (which also carries the offline registry), as the release install builds natively.
//! @see ../../../../../../💻️client/🔌️mcp/🔨️build/📦️release/🛟️native-fallback/🧬️schema/🔣️.json `Protocol.rust`

fn protocol() -> serde_json::Value {
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../../../../../💻️client/🔌️mcp/🔨️build/📦️release/🛟️native-fallback/🧬️schema/🔣️.json")).expect("native fallback schema");
    schema["definitions"]["Protocol"]["const"].clone()
}

/// 🔎️ Whether a refused custody (`GraphReservationError::reason`) is a declared absent-custody or case-capability refusal on a Darwin host, so the session falls back to the native store; cancellation, a busy or changed custody, an invalid record, every other platform and the switched-off fallback stay refusals.
/// @see ../../../../../../💻️client/🔌️mcp/🔨️build/📦️release/🛟️native-fallback/🟦️.ts `nativeFallbackDecisionV1`
pub(super) fn applies(darwin: bool, reason: &str, environment: &dyn Fn(&str) -> Option<String>) -> bool {
    let policy = protocol();
    let listed = |key: &str, test: &dyn Fn(&str) -> bool| policy["rust"][key].as_array().is_some_and(|rows| rows.iter().filter_map(|row| row.as_str()).any(test));
    darwin
        && (listed("absentReasons", &|row| row == reason) || listed("absentPrefixes", &|row| reason.starts_with(row)))
        && environment(policy["environment"].as_str().expect("fallback environment")).as_deref() != policy["disabledValue"].as_str()
}

/// 📣️ The bilingual notice that names the fallback before the session starts.
pub(super) fn notice() -> String {
    let text = &protocol()["rust"]["sessionNotice"];
    format!("{} / {}", text["en"].as_str().unwrap_or_default(), text["de"].as_str().unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows() -> serde_json::Value { serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap() }

    #[test]
    fn the_decision_follows_the_declared_refusals() {
        for row in rows()["decisions"].as_array().unwrap() {
            let environment = |name: &str| row["environment"][name].as_str().map(str::to_owned);
            assert_eq!(applies(row["darwin"].as_bool().unwrap(), row["reason"].as_str().unwrap(), &environment), row["fallback"].as_bool().unwrap(), "{}", row["name"]);
        }
    }

    #[test]
    fn the_notice_is_bilingual() {
        let text = notice();
        assert!(text.contains(" / ") && text.contains("Compiler-Partition"));
    }
}
