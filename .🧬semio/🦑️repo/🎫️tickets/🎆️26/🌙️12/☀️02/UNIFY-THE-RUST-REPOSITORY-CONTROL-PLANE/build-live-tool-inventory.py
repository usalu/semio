"""🧰 Compile the actual read-only inventory handler and checkout selector."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("rustc", type=Path)
    parser.add_argument("deps", type=Path)
    parser.add_argument("--exec", action="store_true", help="exercise native command preparation and spawn a real Node process")
    parser.add_argument("--unit", action="store_true", help="compile the maintained tool authority unit test")
    options = parser.parse_args()
    if options.unit and not options.exec:
        parser.error("--unit requires --exec")
    ticket = Path(__file__).resolve().parent
    root = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
    output = ticket / "🗑️generated" / ("live-tool-execution" if options.exec else "live-tool-inventory")
    output.mkdir(parents=True, exist_ok=True)
    framework = root / "🧰️framework" / "🔨️modules"
    product = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
    cli = product / "⌨️cli/🧭️repo-cli"

    def module(name, source):
        return f"#[path={quote(source)}] pub mod {name};"

    def quote(path):
        return json.dumps(str(path), ensure_ascii=False)

    def portion(contents, start, end):
        return contents[contents.index(start):contents.index(end)]

    tools = cli / "🧰️tools/🦀️.rs"
    tool_source = tools.read_text(encoding="utf-8")
    exec_mount = portion(tool_source, '#[path = "🚀️exec/🦀️.rs"]', "fn array(")
    tool_source = tool_source.replace(exec_mount, "")
    tool_source = re.sub(r'(include_str!\(|#\[path\s*=\s*)"([^"]+)"',
                         lambda match: match[1] + quote((tools.parent / match[2]).resolve()), tool_source)
    inventory = output / "tools.rs"
    if options.exec:
        execution = (tools.parent / "🚀️exec/🦀️.rs").read_text(encoding="utf-8")
        execution = execution[:execution.index("/// 🧰️ Runs a lightweight registry command")]
        execution = execution.replace("owned_child as process, run_record::Run, ", "").replace("prepare_workspace, ", "")
        exec_source = output / "exec.rs"
        if options.unit:
            tests = tools.parent / "🚀️exec/🧪️tests/🦀️.rs"
            source = tests.read_text(encoding="utf-8")
            test = portion(source, "#[test]\nfn execution_registry_keeps_the_compiled_authority", "#[test]\nfn recognizes_light")
            fixture = quote(tests.with_name("registry-authority.json"))
            test = test.replace('"registry-authority.json"', fixture)
            execution += "\n#[cfg(test)] mod tests { use super::*; " + test + "}\n"
        exec_source.write_text(execution + """
        pub(crate) fn run_fixture(args: &[String]) -> Option<i32> {
            let env = |name: &str| std::env::var(name).ok();
            let parsed = arguments(args, &env)?;
            if !matches!(parsed.tool, "node" | "bun") { return None; }
            let start = version::start_directory(&env).ok()?;
            let root = version::paired_root(&start).ok()??;
            let (mut command, _) = prepare(&parsed, args, root, &env, &mut None)?;
            command.status().ok()?.code()
        }
        """, encoding="utf-8")
        tool_source += "\n" + module("exec", exec_source) + "\n"
    inventory.write_text(tool_source, encoding="utf-8")
    namespace = (cli / "🏃️script-runtime/🏠️namespace/🦀️.rs").read_text(encoding="utf-8")
    namespace_read = portion(namespace, "pub(in super::super) fn allowed_path(", "fn between(")
    entrypoint = (cli / "🚪️entrypoint/🦀️.rs").read_text(encoding="utf-8")
    selector = portion(entrypoint, "static SELECTED_REPOSITORY:", "/// 🧭️ The owned process route")
    main_source = (product / "⌨️cli/🚪️entrypoint/🦀️.rs").read_text(encoding="utf-8")
    setup = portion(main_source, "    let (selected, arguments) = entrypoint::repository_prefix", "    let unicode_root =")
    policy_path = product / "🚀️launcher/📦️workspaces/🧬️schema/🔣️.json"
    maximum_path = json.loads(policy_path.read_bytes())["$defs"]["Protocol"]["const"]["maximumPathLength"]
    runtime = (cli / "🏃️script-runtime/🦀️.rs").read_text(encoding="utf-8")
    runtime_fixture = ""
    script_index = ""
    handler = "repo_cli::tools::show_fast_tools_list(&argv).unwrap_or(2)"
    if options.exec:
        script_index = portion(entrypoint, "const SCRIPT_EXTENSIONS:", "struct NativeHandler")
        runtime_fixture = "\n".join([
            'use std::{ffi::{OsStr, OsString}, path::{Path, PathBuf}};',
            'use super::version;',
            'use serde_json::Value;',
            portion(runtime, "pub(super) fn path_with_runtime(", "#[cfg(test)]\nfn accepts_route"),
            portion(runtime, "pub(super) fn native_registry(", "pub(super) fn runtime_executable("),
            'pub(super) fn runtime_executable(root: &Path, registry: &Value, name: &str, _: &[String], env: version::Environment, _: &mut Option<i32>) -> Option<PathBuf> { version::warm_runtime_location(root, &registry["cache"], name, &registry["runtimes"][name], env) }',
        ])
        handler = 'repo_cli::tools::exec::run_fixture(&argv).unwrap_or(75)'
    source = output / "main.rs"
    source.write_text("\n".join([
        '#![allow(dead_code, deprecated)]',
        '#![cfg_attr(windows, feature(windows_by_handle))]',
        'mod repo_cli {',
        module('language', framework / '⚙️runtime/🗣️language/🦀️.rs'),
        module('machine_state', next(framework.glob('*process/*build/*machine-state/🦀️.rs'))),
        module('version', cli / '🔖️version/🦀️.rs'),
        module('tools', inventory),
        'pub mod entrypoint {', selector, script_index, '}',
        'pub mod script_runtime {', runtime_fixture,
        module('registry', product / '🚀️launcher/🗂️registry/🦀️.rs'),
        'pub mod namespace {',
        'use std::{fs::{self, File, Metadata}, io::Read, path::Path};',
        '#[cfg(windows)] use std::path::PathBuf;',
        f'const MAX_PATH: usize = {maximum_path};', namespace_read,
        portion(namespace, '#[cfg(windows)]\npub(in super::super) fn windows_spelling(', 'fn same_path('),
        '}', '}', '}',
        'fn refusal(message: &str) -> ! { eprintln!("{message}"); std::process::exit(2) }',
        'fn main() {', '    use repo_cli::entrypoint;',
        '    let original: Vec<_> = std::env::args_os().skip(1).collect();', setup,
        f'    std::process::exit({handler});', '}',
    ]), encoding="utf-8")
    name = "authority-tests" if options.unit else "repo"
    binary = output / (name + ".exe" if os.name == "nt" else name)
    deps = options.deps.resolve()
    command = [options.rustc, "--edition=2021", "--crate-name", "live_tool_inventory", source, "-L", "dependency=" + str(deps), "-o", binary]
    if options.unit:
        command.append("--test")

    def latest(name):
        return max(deps.glob(f"lib{name}-*.rlib"), key=lambda path: path.stat().st_mtime_ns)

    unit_exec = "semio_framework_repo_library_build_unit_exec"
    unit = latest(unit_exec)
    stamps = deps.parent / ".fingerprint"
    build_id = unit.stem.rsplit("-", 1)[1]
    fingerprint = stamps / (unit_exec.replace("_", "-") + "-" + build_id) / f"lib-{unit_exec}.json"
    linked_json = next(row[3] for row in json.loads(fingerprint.read_bytes())["deps"] if row[1] == "serde_json")
    stamp = linked_json.to_bytes(8, "little").hex()
    json_library = next(path for path in deps.glob("libserde_json-*.rlib")
                        if (stamps / path.stem[3:] / "lib-serde_json").read_text().strip() == stamp)
    libraries = {"serde_json": json_library, unit_exec: unit}
    for name in ("semio_framework_schema_validator", "semio_framework_hash", "semio_framework_repo_workspace", "semio_framework_filesystem_workspace"):
        libraries[name] = latest(name)
    for name, library in libraries.items():
        command.extend(("--extern", f"{name}={library}"))
    env = dict(os.environ, CARGO_MANIFEST_DIR=str(product / "⌨️cli/📦️packages/🦀️rust")) if options.unit else None
    subprocess.run(command, cwd=root, env=env, check=True)
    print(binary)


if __name__ == "__main__":
    main()
