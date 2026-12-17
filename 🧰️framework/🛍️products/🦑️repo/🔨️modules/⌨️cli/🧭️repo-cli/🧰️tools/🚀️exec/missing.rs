//! 🛑 Presents a verified local miss for a directly located system tool.

use serde_json::Value;

pub(super) fn direct_system_tool(entry: &Value, operand: &str, platform: &str) -> bool {
    entry["pin"]["state"] == "system"
        && entry["provision"]["kind"] == "system"
        && (entry["id"] == operand || entry["commands"][0] == operand)
        && entry["invocations"].as_array().is_none_or(Vec::is_empty)
        && entry["platforms"].as_array().is_some_and(|platforms| platforms.iter().any(|name| name == platform))
        && entry["locate"].as_array().is_some_and(|locators| {
            locators.iter().any(|locator| locator["kind"] == "path")
                && locators.iter().all(|locator| matches!(locator["kind"].as_str(), Some("environment" | "path")))
        })
}

pub(super) fn diagnostic(registry: &Value, entry: &Value, platform: &str, language: &str, tried: &[String]) -> Option<String> {
    let hint = entry["provision"]["hints"][platform].as_str().or_else(|| entry["provision"]["command"].as_str())?;
    let message = registry["messages"]["toolMissing"][language].as_str()?
        .replace("{tool}", entry["id"].as_str()?)
        .replace("{tried}", &tried.join(", "))
        .replace("{command}", hint);
    let mut hash = semio_framework_hash::Sha256::new();
    hash.update(b"ToolErrorV1\n");
    hash.update(message.as_bytes());
    let reference = semio_framework_hash::hex_lower(&hash.finalize());
    let catalog: Value = serde_json::from_str(include_str!("../../../../../../../🔨️modules/🏃️process/📖️texts/🔣️.json")).ok()?;
    Some(catalog["messages"]["error.internal"][language].as_str()?.replace("{message}", &message).replace("{reference}", &reference[..8]))
}

#[cfg(test)]
#[path = "🧪️tests/system_tool_miss.rs"]
mod tests;
