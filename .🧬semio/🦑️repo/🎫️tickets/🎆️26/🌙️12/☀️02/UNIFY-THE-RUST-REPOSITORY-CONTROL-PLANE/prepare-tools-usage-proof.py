"""🧪 Exercise the current tool grammar and relink its public frontend."""
import json
import runpy
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ticket = Path(__file__).resolve().parent
proof = runpy.run_path(str(ticket / "prepare-cargo-phase-proof.py"))
base = proof["base"]
out = ticket / "🗑️generated/tools-usage"
out.mkdir(exist_ok=True)
proof["build"].__globals__["output"] = out
cli = proof["cli"]
cli_package = proof["cli_package"]
package = "semio-framework-repo-library-build-unit-exec"
unit_name = package.replace("-", "_")
unit_dir = cli.parent / "📚️library/🏗️build/🧩️units/🏃️exec"
cli_unit = base["load_unit"](cli_package, base["entry"], "lib-semio_framework_repo_cli")
unit = proof["dependency"](cli_unit, package)
build = proof["build"]
manifest = unit_dir / "📦️packages/🦀️rust"
paths = unit_dir.parent.parent / "🧰️tool-registry/⌨️command"

if "--binary-only" in sys.argv:
    generated = ticket / "🗑️generated"
    binary = base["load_unit"](cli_package, base["binary"], "bin-repo")
    replacements = {artifact.stem.removeprefix("lib"): artifact for artifact in out.glob("lib*.rlib")}
    replacements["semio_framework_tool_registry"] = generated / "registry-usage-proof/libsemio_framework_tool_registry.rlib"
    replacements["semio_framework_repo_tool_report"] = generated / "chromium/libsemio_framework_repo_tool_report.rlib"
    build(cli_package, binary, cli / "🚪️entrypoint/🦀️.rs", cli / "📦️packages/🦀️rust", replacements, "bin")
elif "--link" not in sys.argv and "--engine-only" not in sys.argv:
    source = out / "grammar.rs"
    source.write_text("pub const CANCELLED: i32 = 130;\n" + "\n".join(
        f'#[path = {json.dumps(str(paths / folder / "🦀️.rs"), ensure_ascii=False)}]\npub mod {module};'
        for folder, module in [("📥️capture", "tool_capture"), ("🚦️admission", "tool_admission")]
    ))
    actor = build(package, unit, source, manifest, {}, "test")
    subprocess.run([actor, "tool_admission::tests", "--test-threads=1"], check=True)
else:
    engine = out / f"lib{unit_name}.rlib"
    if "--reuse-engine" not in sys.argv:
        engine = build(package, unit, unit_dir / "🦀️.rs", manifest, {})
    if "--engine-only" in sys.argv:
        sys.exit(0)
    generated = ticket / "🗑️generated"
    runner_package, planner_package, child_package = (proof[key] for key in ("runner_package", "planner_package", "child_package"))
    runner, planner, child = (proof[key] for key in ("runner", "planner", "child"))
    runner_unit = proof["dependency"](cli_unit, runner_package)
    child_lib = build(child_package, proof["dependency"](cli_unit, child_package),
                      child / "🦀️.rs", child / "📦️packages/🦀️rust", {})
    planner_lib = build(planner_package, proof["dependency"](runner_unit, planner_package),
                        planner / "⌨️command/🦀️.rs", planner / "📦️packages/🦀️rust", {})
    runner_lib = build(runner_package, runner_unit, runner / "🦀️.rs", runner / "📦️packages/🦀️rust",
                       {"semio_framework_repo_test_file_plan": planner_lib})
    print_package = "semio-framework-print-tectonic-custody"
    print_dir = proof["root"] / "🧰️framework/🛍️products/📓️print/🔨️modules/🖨️tectonic-template-compilation/🔧️toolchain"
    print_deps = {"semio_framework_hash", "semio_framework_process_owned_child", "serde_json"}
    print_unit = {"deps": [row for row in cli_unit["deps"] if row[1] in print_deps]}
    child_override = {"semio_framework_process_owned_child": child_lib}
    print_lib = build(print_package, print_unit, print_dir / "custody.rs",
                      print_dir / "📦️packages/🦀️rust", child_override)
    replacements = {
        unit_name: engine,
        "semio_framework_tool_registry": generated / "registry-usage-proof/libsemio_framework_tool_registry.rlib",
        "semio_framework_repo_tool_report": generated / "chromium/libsemio_framework_repo_tool_report.rlib",
        "semio_framework_repo_test_file_plan": planner_lib,
        "semio_framework_repo_test_runner": runner_lib,
        **child_override,
    }
    cli_manifest = cli / "📦️packages/🦀️rust"
    cli_unit["deps"].append([0, print_package.replace("-", "_"), False, 0])
    replacements[print_package.replace("-", "_")] = print_lib
    frontend = build(cli_package, cli_unit, cli / "🦀️.rs", cli_manifest, replacements)
    binary = base["load_unit"](cli_package, base["binary"], "bin-repo")
    build(cli_package, binary, cli / "🚪️entrypoint/🦀️.rs", cli_manifest,
          {**replacements, "semio_framework_repo_cli": frontend}, "bin")
