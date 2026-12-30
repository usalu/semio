"""Writes wiring-2-fleet.json: the dispatch and dependency rows of every native fleet port listed here."""
import json, pathlib



base = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/⌨️command/"
modules = [("hostname", "🏷️hostname"), ("call", "🕸️call")]
declared = "".join(f'#[path = "{folder}/🦀️.rs"]\nmod {name};\n' for name, folder in modules)
dispatched = "".join(f"    if let Some(code) = {name}::try_run(argv) {{ return Some(code); }}\n" for name, _ in modules)
head = "pub fn try_run(argv: &[String]) -> Option<i32> {\n"
spec = [
    {"file": base + "🦀️.rs", "replace": [
        ['#[path = "../🩺️why-not-ready/🦀️.rs"]\nmod readiness;\n', '#[path = "../🩺️why-not-ready/🦀️.rs"]\nmod readiness;\n' + declared],
        [head, head + dispatched]]},
    {"file": base + "📦️packages/🦀️rust/Cargo.toml", "replace": [
        ["semio-framework-schema-validator = { workspace = true }\n", "semio-framework-schema-validator = { workspace = true }\n" 'semio-framework-repo-outcome = { path = "../../../../../../⌨️cli/🚥️outcome/📦️packages/🦀️rust" }\nsemio-framework-replica-sidecars = { path = "../../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/📦️packages/🦀️rust" }\n']]},
]
change = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️rust-change/⌨️command/"
up = "../../../../../../../../../🔨️modules/"
spec += [
    {"file": change + "🦀️.rs", "replace": [
        ["fn arguments(args: &[String]) -> Option<bool> {\n", '#[path = "🔭️dependents/🦀️.rs"]\nmod dependents;\n\nfn arguments(args: &[String]) -> Option<bool> {\n'],
        ["    let json = arguments(args)?;\n", "    if let Some(code) = dependents::try_run(args) { return Some(code); }\n    let json = arguments(args)?;\n"]]},
    {"file": change + "📦️packages/🦀️rust/Cargo.toml", "replace": [
        ["serde_json = { workspace = true }\n", "serde_json = { workspace = true }\n"
         'semio-framework-repo-outcome = { path = "../../../../../../⌨️cli/🚥️outcome/📦️packages/🦀️rust" }\n'
         f'semio-framework-hash = {{ path = "{up}🔏️hash/📦️packages/🦀️rust" }}\n'
         f'semio-framework-io-ordered-json = {{ path = "{up}🚪️io/📐️ordered-json/📦️packages/🦀️rust" }}\n'
         'semio-framework-repo-rust-change-graph = { path = "../../../📦️packages/🦀️rust" }\n']]},
]
spec.append({"file": "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust/Cargo.toml", "replace": [
    ['semio-framework-repo-cli-fleet-command = { path = "../../../📚️library/🏗️build/🚢️fleet-status/⌨️command/📦️packages/🦀️rust" }\n',
     'semio-framework-repo-cli-fleet-command = { path = "../../../📚️library/🏗️build/🚢️fleet-status/⌨️command/📦️packages/🦀️rust" }\nsemio-framework-replica-sidecars = { path = "../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/📦️packages/🦀️rust" }\n']]})
member = '    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️rust-change/⌨️command/📦️packages/🦀️rust",\n'
spec.append({"file": "Cargo.toml", "replace": [[member, member + member.replace("⌨️command/", "")]]})
json.dump(spec, open(pathlib.Path(__file__).with_name("wiring-2-fleet.json"), "w"), ensure_ascii=False, indent=1)
