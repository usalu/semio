use super::*;

#[test]
fn recognized_system_misses_match_the_portable_registry_vectors() {
    let registry = semio_framework_tool_registry::authored();
    let cases: Value = serde_json::from_str(include_str!("system-tool-miss.json")).unwrap();
    let entry = |id: &Value| registry["tools"].as_array().unwrap().iter().find(|row| row["id"] == *id).unwrap();
    let root = std::path::Path::new(".");
    let partition = |_: &std::path::Path, _: &str, _: &dyn Fn(&str) -> Option<String>| -> std::path::PathBuf { unreachable!() };
    for row in cases["routes"].as_array().unwrap() {
        assert_eq!(
            direct_system_tool(entry(&row["tool"]), row["operand"].as_str().unwrap(), row["platform"].as_str().unwrap()),
            row["eligible"] == true, "{row}",
        );
    }
    for row in cases["diagnostics"].as_array().unwrap() {
        let known = entry(&row["tool"]);
        let platform = row["platform"].as_str().unwrap();
        let language = row["language"].as_str().unwrap();
        let host = semio_framework_tool_registry::resolve::Host { platform, architecture: "arm64", runtime: None, variable: &|_| None };
        let resolver = semio_framework_tool_registry::resolve::Resolver::new(root, registry, host, partition);
        let mut local = known.clone();
        for locator in local["locate"].as_array_mut().unwrap() {
            if locator["kind"] == "path" { locator["directories"] = serde_json::json!([]); }
        }
        let (resolved, tried) = resolver.inspect(&local, None);
        assert!(resolved.command.is_none(), "{row}");
        assert_eq!(serde_json::json!(tried), row["tried"], "{row}");
        let line = diagnostic(registry, known, platform, language, &tried).unwrap();
        assert_eq!(line, row["output"].as_str().unwrap(), "{row}");
    }
}
