"""Add the web, tui and cli verbs to the staged dashboard library, and nothing else of the other refactor."""
import json, os
stage = os.path.expanduser("~/.local/share/semio/g1m03-web-tui-stage")
D = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard"
p = stage + "/tree/" + D + "/🦀️.rs"; s = open(p).read()
def put(old, new):
    global s
    assert s.count(old) == 1, old
    s = s.replace(old, new)
put('use dashboard_core::args::{parse, ParsedArgs};\n\n', 'use dashboard_core::args::{parse, ParsedArgs};\n\n#[path = "🎛️console/🦀️.rs"]\nmod console;\n\n')
put('&["dashboard", "preferences",', '&["dashboard", "web", "tui", "cli", "preferences",')
put('/// 🚦️ Runs one `semio` invocation', '/// 🗣️ The voice of the dashboard\'s chosen language; both while none is chosen.\nfn chosen_voice(root: &std::path::Path, parsed: &dashboard_core::args::ParsedArgs) -> semio_framework_repo_outcome::Voice {\n    dashboard_preferences::cli_locale(root, parsed).map_or(semio_framework_repo_outcome::Voice::Both, |locale| semio_framework_repo_outcome::Voice::of_code(locale.as_str()))\n}\n\n/// 🚦️ Runs one `semio` invocation')
put('    if argv.first().is_some_and(|first| matches!(first.as_str(), "--help"', '    let argv = if argv.first().is_some_and(|v| v == "dashboard") && argv.get(1).is_some_and(|v| matches!(v.as_str(), "web" | "tui" | "cli")) { &argv[1..] } else { argv };\n    if argv.first().is_some_and(|first| matches!(first.as_str(), "--help"')
put('        "preferences" => ', '        "web" | "tui" | "cli" => console::run(&root, argv, chosen_voice(&root, &parsed)),\n        "preferences" => ')
open(p, "w").write(s)
manifest = json.load(open(stage + "/stage.json")); gone = D + "/📖️texts/🔣️.json"
if gone in manifest["bases"]:
    del manifest["bases"][gone]; os.remove(stage + "/tree/" + gone)
manifest["bases"].pop("🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🚥️outcome/🧪️tests/🐍️.py", None)
json.dump(manifest, open(stage + "/stage.json", "w"), ensure_ascii=False, indent=1)
print("files", len(manifest["bases"]))
