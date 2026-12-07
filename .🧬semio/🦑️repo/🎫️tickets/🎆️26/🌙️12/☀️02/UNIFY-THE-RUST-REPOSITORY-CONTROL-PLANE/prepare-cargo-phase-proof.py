"""🧪 Relinks the changed Cargo test-file owners against their retained fingerprints."""
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys

sys.dont_write_bytecode = True
ticket = Path(__file__).resolve().parent
base = runpy.run_path(str(ticket / "prepare-native-version-proof-frontend.py"))
root, target, fingerprints, cli = (base[key] for key in ("root", "target", "fingerprints", "cli"))
output = ticket / "🗑️generated/cargo-phase"
output.mkdir(exist_ok=True)
modules = cli.parent
runner = modules / "🏃️test-runner"
planner = modules / "📚️library/🏗️build/🔬️test-file"
child = root / "🧰️framework/🔨️modules/🏃️process/🪓️termination"
cli_package = "semio-framework-repo-cli"
runner_package = "semio-framework-repo-test-runner"
planner_package = "semio-framework-repo-test-file-plan"
child_package = "semio-framework-process-owned-child"


def dependency(owner, package):
    name = package.replace("-", "_")
    _, _, _, fingerprint = next(row for row in owner["deps"] if row[1] == name)
    marker = f"lib-{name}"
    token = fingerprint.to_bytes(8, "little").hex()
    folder, = (folder for folder in fingerprints.glob(package + "-*")
               if (folder / marker).is_file() and (folder / marker).read_text() == token)
    return json.loads((folder / f"{marker}.json").read_bytes())


def build(package, unit, source, manifest, replacements, mode="rlib"):
    name = "repo" if mode == "bin" else package.replace("-", "_")
    file = output / (name if mode == "bin" else f"{name}-laws" if mode == "test" else f"lib{name}.rlib")
    arguments, extra = base["link_options"](unit, replacements, package)
    configure = ["--test"] if mode == "test" else ["--crate-type", mode]
    search = sum((["-L", f"dependency={path}"] for path in sorted({Path(value).parent for value in replacements.values()} - {output})), [])
    subprocess.run(["repo", "--lang=en", "tools", "exec", "--light", "rustc", "--",
                    "--edition=2021", "--crate-name", name, *configure, "-C", "debuginfo=0", "-C", "metadata=cargo-phase",
                    "-L", f"dependency={target / 'deps'}", "-L", f"dependency={output}", *search, *arguments, source, "-o", file],
                   cwd=root, env={**os.environ, **extra, "CARGO_PKG_VERSION":"0.1.0", "CARGO_MANIFEST_DIR":str(manifest)}, check=True)
    return file


if __name__ == "__main__":
    if "--relay-laws" in sys.argv:
        law = "test-lib-semio_framework_process_owned_child"
        unit = base["load_unit"](child_package, "4d193eebc2168bf6", law)
        actor = build(child_package, unit, child / "🦀️.rs", child / "📦️packages/🦀️rust", {}, "test")
        subprocess.run([actor, "relay_observed_tests", "--test-threads=1"], cwd=root, check=True, timeout=30)
        sys.exit(0)
    cli_unit = base["load_unit"](cli_package, base["entry"], "lib-semio_framework_repo_cli")
    runner_unit = dependency(cli_unit, runner_package)
    planner_unit = dependency(runner_unit, planner_package)
    planner_lib = output / "libsemio_framework_repo_test_file_plan.rlib"
    if "--reuse-plan" not in sys.argv or not planner_lib.exists():
        planner_lib = build(planner_package, planner_unit, planner / "⌨️command/🦀️.rs", planner / "📦️packages/🦀️rust", {})
    planner_override = {"semio_framework_repo_test_file_plan": planner_lib}
    if "--laws-only" in sys.argv:
        core = planner / "🏃️run/🦀️cargo-phases/🦀️.rs"
        harness = output / "laws.rs"
        harness.write_text('extern crate semio_framework_repo_test_file_plan as direct_test_file;\n'
                           f'#[path = {json.dumps(str(core), ensure_ascii=False)}]\nmod cargo_execution;\n')
        build(runner_package, runner_unit, harness, runner / "📦️packages/🦀️rust", planner_override, "test")
    else:
        runner_lib = build(runner_package, runner_unit, runner / "🦀️.rs", runner / "📦️packages/🦀️rust", planner_override)
        child_lib = build(child_package, dependency(cli_unit, child_package), child / "🦀️.rs", child / "📦️packages/🦀️rust", {})
        changes = {"semio_framework_repo_test_runner": runner_lib, "semio_framework_process_owned_child": child_lib,
                   "semio_framework_repo_tool_report": ticket / "🗑️generated/chromium/libsemio_framework_repo_tool_report.rlib"}
        cli_lib = build(cli_package, cli_unit, cli / "🦀️.rs", cli / "📦️packages/🦀️rust", changes)
        binary = base["load_unit"](cli_package, base["binary"], "bin-repo")
        build(cli_package, binary, cli / "🚪️entrypoint/🦀️.rs", cli / "📦️packages/🦀️rust",
              {**changes, "semio_framework_repo_cli": cli_lib}, "bin")
