#![allow(dead_code)]
mod tool_capture { pub fn valid_probe(_: &str) -> bool { true } }
#[path = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-registry/⌨️command/🚦️admission/🦀️.rs"]
mod admission;

fn main() {
    let registry: serde_json::Value = serde_json::from_slice(&std::fs::read("🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json").unwrap()).unwrap();
    let fixture: serde_json::Value = serde_json::from_slice(&std::fs::read("🧰️framework/🔨️modules/🏃️process/🧰️tools/🧪️tests/🧫️fixtures/🎟️capacity.json").unwrap()).unwrap();
    let mut count = 0;
    for row in fixture["cases"].as_array().unwrap().iter().filter(|row| row["command"] == "rustc") {
        let command = row["command"].as_str().unwrap();
        let args: Vec<String> = row["arguments"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect();
        let entry = admission::owner(&registry, command, false).unwrap();
        let request = admission::declared_request(&registry, entry, command, &args, true).unwrap();
        let expected = (row["operation"].as_str().unwrap(), row["kind"].as_str().unwrap());
        let actual = admission::admitted_here(&registry, entry, command, &args, "darwin", true);
        assert_eq!(request, expected, "{args:?}");
        assert_eq!(actual, row["lightExempt"].as_bool().unwrap_or(false), "{args:?}");
        count += 1;
    }
    assert!(count >= 8);
    println!("{count} rustc fixture cases passed");
}
