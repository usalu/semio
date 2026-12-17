"""🎛️ Link the current dashboard IPC and daemon action law to the pinned release dependency archives."""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile
import tomllib

ticket = Path(__file__).resolve().parent
dashboard = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard").resolve(strict=True)
compiler, sdk, lane = (Path(arg).resolve(strict=True) for arg in sys.argv[1:4])
crate_root = {
    "semio_framework_repo_dashboard_wire": dashboard / "🌀️daemon/🧵️wire",
    "semio_framework_repo_dashboard_daemon": dashboard / "🌀️daemon",
    "semio_framework_repo_dashboard_daemon_laws": dashboard / "🌀️daemon/🧪️tests/🏛️laws",
}
search = ["-Ldependency=" + str(path) for path in sorted(lane.glob("*/*/out")) if path.is_dir()]

def archive(crate, fingerprint=None):
    rows = sorted(path for path in lane.glob(f"*/*/out/lib{crate}-*.rlib") if path.stem.endswith("-" + (fingerprint or path.parent.parent.name)))
    assert len(rows) == 1, (crate, fingerprint, rows)
    return rows[0]

def manifest(directory):
    return tomllib.loads((directory / "📦️packages/🦀️rust/Cargo.toml").read_text())

def dependencies(directory, original, overrides, group="dependencies"):
    receipt = json.loads(original.with_suffix(".rmeta.semio-deps").read_text()) if original else {"version": 1, "dependencies": []}
    assert receipt["version"] == 1
    identities = {stem.rpartition("-")[0]: (stem.rpartition("-")[2], svh) for stem, svh in receipt["dependencies"]}
    package = manifest(directory)
    links = []
    for alias, item in package[group].items():
        crate = item.get("package", alias).replace("-", "_") if isinstance(item, dict) else alias.replace("-", "_")
        if crate in overrides:
            library = overrides[crate]
        else:
            identity = identities.get(crate)
            library = archive(crate, identity[0] if identity else None)
            if identity:
                assert json.loads(library.with_suffix(".rmeta.semio-deps").read_text())["svh"] == identity[1]
        links.extend(f"--extern={alias.replace('-', '_')}={file}" for file in (library, library.with_suffix(".rmeta")))
    return links

def run(argv, env):
    result = subprocess.run(argv, env=env)
    if result.returncode:
        raise SystemExit(result.returncode)

wire, daemon, laws = crate_root
with tempfile.TemporaryDirectory(prefix="task-action-", dir=ticket / "🗑️generated") as directory:
    scratch = Path(directory)
    env = {**os.environ, "SDKROOT": str(sdk), "SEMIO_TEST_ARTIFACT_DIR": str(scratch), "TMPDIR": str(scratch)}
    target = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
    linker = ["-Zunstable-options", "-Clinker-flavor=darwin-lld", "-Clinker="+str(target.parent/"bin/rust-lld")]
    options = [compiler, "--edition=2021", "-Cdebuginfo=0", "-Copt-level=0", "-Cmetadata=task-action", *search]
    wire_lib = scratch / f"lib{wire}.rlib"
    wire_root = crate_root[wire]
    run([*options, "--crate-name", wire, "--crate-type=rlib",
         f"--emit=metadata={wire_lib.with_suffix('.rmeta')},link={wire_lib}", wire_root / "🦀️.rs",
         *dependencies(wire_root, archive(wire), {})], env)
    labels = "semio_framework_repo_dashboard_labels"
    labels_root = dashboard / "🖥️terminal/🌐️labels"
    labels_lib = scratch / f"lib{labels}.rlib"
    run([*options, "--crate-name", labels, "--crate-type=rlib",
         f"--emit=metadata={labels_lib.with_suffix('.rmeta')},link={labels_lib}", labels_root / "🦀️.rs",
         "-Ldependency=" + str(scratch), *dependencies(labels_root, archive(labels), {wire: wire_lib})], env)
    daemon_root = crate_root[daemon]
    daemon_dependencies = dependencies(daemon_root, archive(daemon), {wire: wire_lib, labels: labels_lib})
    daemon_lib = scratch / f"lib{daemon}.rlib"
    run([*options, "--crate-name", daemon, "--crate-type=rlib",
         f"--emit=metadata={daemon_lib.with_suffix('.rmeta')},link={daemon_lib}", daemon_root / "🦀️.rs",
         "-Ldependency=" + str(scratch), *daemon_dependencies], env)
    if len(sys.argv) == 4:
        control_executable = scratch / "control-law"
        run([*options, "--crate-name", daemon, "--test", daemon_root / "🦀️.rs", "-o", control_executable,
             "-Ldependency=" + str(scratch), *daemon_dependencies, *linker], env)
        run([control_executable, "cancelled_requests_do_not_queue_control_frames"], env)
        core = "semio_framework_repo_dashboard_core"
        core_root = dashboard / "🧱️invocation-catalog"
        core_lib = scratch / f"lib{core}.rlib"
        run([*options, "--crate-name", core, "--crate-type=rlib", '--cfg=feature="testkit"',
             f"--emit=metadata={core_lib.with_suffix('.rmeta')},link={core_lib}", core_root / "🦀️.rs",
             *dependencies(core_root, archive(core), {})], env)
        law_root = crate_root[laws]
        law_archive = archive(daemon)
        executable = scratch / "daemon-law"
        run([*options, "--crate-name", laws, "--test", law_root / "🦀️.rs", "-o", executable,
             "-Ldependency=" + str(scratch), *dependencies(law_root, law_archive, {wire: wire_lib, daemon: daemon_lib, core: core_lib}, "dev-dependencies"), *linker],
            {**env, "CARGO_MANIFEST_DIR": str(law_root / "📦️packages/🦀️rust")})
        run([executable, "guarded_task_action"], env)
        run([executable, "protocol_vector"], env)
        run([executable, "a_launch_starts_services_first_members_in_order_and_stops_together"], env)
    if len(sys.argv) > 4 and sys.argv[4] == "--clients":
        cli = "semio_framework_repo_dashboard_cli"
        cli_root = dashboard / "🧭️cli"
        cli_lib = scratch / f"lib{cli}.rlib"
        overrides = {wire: wire_lib, labels: labels_lib, daemon: daemon_lib}
        run([*options, "--crate-name", cli, "--crate-type=rlib",
             f"--emit=metadata={cli_lib.with_suffix('.rmeta')},link={cli_lib}", cli_root / "🦀️.rs",
             "-Ldependency=" + str(scratch), *dependencies(cli_root, archive(cli), overrides)], env)
        terminal_core = "semio_framework_repo_dashboard_terminal_core"
        terminal_core_root = dashboard / "🖥️terminal/🧱️core"
        terminal_core_lib = scratch / f"lib{terminal_core}.rlib"
        overrides[cli] = cli_lib
        for relative in ("🖥️terminal/📣️feedback", "🖥️terminal/⚙️settings/⌨️keymap",
                         "🖥️terminal/👁️fleet-view", "🖥️terminal/🚀️launcher", "📂️workspace/🖥️view",
                         "🖥️terminal/⌨️keys", "🖥️terminal/🌐️language-choice"):
            leaf = dashboard / relative
            name = manifest(leaf)["package"]["name"].replace("-", "_")
            lib = scratch / f"lib{name}.rlib"
            run([*options, "--crate-name", name, "--crate-type=rlib",
                 f"--emit=metadata={lib.with_suffix('.rmeta')},link={lib}", leaf / "🦀️.rs",
                 "-Ldependency=" + str(scratch), *dependencies(leaf, archive(name), overrides)], env)
            overrides[name] = lib
        run([*options, "--crate-name", terminal_core, "--crate-type=rlib",
             f"--emit=metadata={terminal_core_lib.with_suffix('.rmeta')},link={terminal_core_lib}", terminal_core_root / "🦀️.rs",
             "-Ldependency=" + str(scratch), *dependencies(terminal_core_root, archive(terminal_core), overrides)], env)
        overrides[terminal_core] = terminal_core_lib
        terminal = "semio_framework_repo_dashboard_terminal"
        terminal_root = dashboard / "🖥️terminal"
        run([*options, "--crate-name", terminal, "--crate-type=rlib", "--emit=metadata", "-o", scratch / "terminal.rmeta",
             terminal_root / "🦀️.rs", "-Ldependency=" + str(scratch),
             *dependencies(terminal_root, archive(terminal), overrides)], env)

