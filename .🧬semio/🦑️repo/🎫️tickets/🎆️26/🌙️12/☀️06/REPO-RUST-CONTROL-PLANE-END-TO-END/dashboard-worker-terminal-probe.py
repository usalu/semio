"""⌨️ Compile and run scoped laws against the terminal event path in memory."""
from pathlib import Path
import json
import os
import re
import subprocess
import sys
import tempfile
import tomllib

lane = Path(sys.argv[1]).resolve(strict=True)
dashboard = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard").resolve(strict=True)
terminal = dashboard / "🖥️terminal"
core = terminal / "🧱️core"
unit = terminal / "🧪️tests/🔬️unit"
law_source = unit / "📊️fleet/🦀️.rs"
compiler = Path(os.environ["SEMIO_SCOPED_INPUTS_RUSTC"]).resolve(strict=True)
sdk = os.environ.get("SEMIO_SCOPED_INPUTS_MACOS_SDK")
search = ["-Ldependency=" + str(folder) for folder in sorted(lane.glob("*/*/out")) if folder.is_dir()]

def archive(crate, suffix=None):
    rows = sorted(path for path in lane.glob(f"*/*/out/lib{crate}-*.rlib") if path.stem.endswith("-" + (suffix or path.parent.parent.name)))
    assert len(rows) == 1, (crate, suffix, rows)
    return rows[0]

def dependencies(path):
    result = subprocess.run([compiler, "-Zls=root", path.with_suffix(".rmeta")], capture_output=True, text=True, check=True)
    return dict(re.findall(r"^\d+ (\w+)-([a-f0-9]+) hash ", result.stdout + "\n" + result.stderr, re.MULTILINE))

def external(alias, path):
    return [f"--extern={alias}={item}" for item in (path, path.with_suffix(".rmeta"))]

def manifest_of(path):
    file = path / "📦️packages/🦀️rust/Cargo.toml"
    return file, tomllib.loads(file.read_text())

def name(value):
    return value.replace("-", "_")

def manifest_dependencies(data, held, rebuilt):
    return {name(alias): rebuilt.get(crate) or archive(crate, held.get(crate))
            for alias, item in data["dependencies"].items()
            for crate in [name(item.get("package", alias) if isinstance(item, dict) else alias)]}

def between(text, first, after):
    start = text.index(first)
    return text[start:text.index(after, start + len(first))]

def test(text, method):
    start = re.search(rf"(?m)^( *)fn {method}\(", text)
    closing = "\n" + start.group(1) + "}"
    return "#[test]\n" + text[start.start():text.index(closing, start.end()) + len(closing)]

helpers = (unit / "🦀️.rs").read_text()
laws = law_source.read_text()
fixture = law_source.with_name("worker-selection.json")
launcher = dashboard / "🧪️tests/🧫️fixtures/🔎️launcher/🔣️.json"
goldens = dashboard / "📊️fleet/🧪️tests/🧫️fixtures/🏅️golden"
harness = (
    between(helpers, "use dashboard_terminal::testing", "fn fixture()")
    + f'fn fixture() -> serde_json::Value {{ serde_json::from_str(include_str!("{launcher}")).unwrap() }}\n'
    + f'fn golden(file: &str) -> Snapshot {{ serde_json::from_str(&std::fs::read_to_string(std::path::Path::new("{goldens}").join(file)).unwrap()).unwrap() }}\n'
    + 'use dashboard_fleet::Snapshot;\nuse dashboard_terminal::testing::RowAction;\n'
    + between(helpers, "fn workspace_root()", "fn small_view(")
    + between(helpers, "fn key(", "fn tree_of")
    + between(laws, "    fn open(", "    fn watches(")
    + "\n".join(test(laws, method) for method in (
        "fleet_updates_never_retarget_a_missing_worker",
        "a_fleet_filter_keeps_total_and_restores_the_selected_origin",
        "pending_worker_test_preserves_selection_and_cancellation",
    )).replace('include_str!("worker-selection.json")', f'include_str!("{fixture}")')
)

queued = any(flag in sys.argv for flag in ("--queued-cancellation", "--task-actions"))
ready = any(flag in sys.argv for flag in ("--ready-selection", "--task-actions"))
removed = any(flag in sys.argv for flag in ("--removed-task", "--task-actions"))
reconnect = any(flag in sys.argv for flag in ("--reconnect", "--task-actions"))
service_readiness = any(flag in sys.argv for flag in ("--service-readiness", "--task-actions"))
ready_dispatch = any(flag in sys.argv for flag in ("--ready-dispatch", "--task-actions"))
if queued or ready or removed or reconnect or service_readiness or ready_dispatch:
    harness = (
        between(helpers, "use dashboard_terminal::testing", "fn fixture()")
        + f'fn fixture() -> serde_json::Value {{ serde_json::from_str(include_str!("{launcher}")).unwrap() }}\n'
        + between(helpers, "fn workspace_root()", "fn small_view(")
        + between(helpers, "fn view()", "fn tree_of")
    )
    if queued:
        path = unit / "🖼️window-focus-and-sessions/🦀️.rs"
        cancellation = path.read_text()
        launcher_events = (unit / "🎹️keymap-and-launcher/🦀️.rs").read_text()
        queued_fixture = path.with_name("queued-cancellation.json")
        harness += (
            between(helpers, "fn type_text(", "fn tabs(")
            + between(helpers, "fn spawned(", '#[path')
            + between(launcher_events, "fn start_through_the_launcher(", "#[test]")
            + "\n".join(test(cancellation, method) for method in (
                "cancelling_a_queued_start_settles_once_without_sending_stop_or_kill",
                "selection_before_connection_retains_an_owned_cancellable_start",
            )).replace('include_str!("queued-cancellation.json")', f'include_str!("{queued_fixture}")')
        )
    if reconnect:
        path = unit / "🖼️window-focus-and-sessions/🦀️.rs"
        reconnect_fixture = path.with_name("reconnect-session-authority.json")
        if not queued:
            launcher_events = (unit / "🎹️keymap-and-launcher/🦀️.rs").read_text()
            harness += between(helpers, "fn type_text(", "fn tabs(")
            harness += between(launcher_events, "fn start_through_the_launcher(", "#[test]")
        harness += ("\n" + test(path.read_text(), "reconnect_reconciles_only_a_complete_daemon_inventory_and_releases_start")
            .replace('include_str!("reconnect-session-authority.json")', f'include_str!("{reconnect_fixture}")'))

    if ready or removed or service_readiness or ready_dispatch:
        harness += "\n" + between(helpers, "fn session(", "fn spawned(")
    if ready:
        path = unit / "🔗️open-ready/🦀️.rs"
        ready_fixture = path.with_name("ready-selection.json")
        harness += ("\n" + test(path.read_text(), "overview_keeps_the_same_task_when_its_ready_child_disappears")
                .replace('include_str!("ready-selection.json")', f'include_str!("{ready_fixture}")'))

    if removed:
        path = unit / "🖼️window-focus-and-sessions/🦀️.rs"
        removed_fixture = path.with_name("removed-task-selection.json")
        harness += ("\n" + test(path.read_text(), "overview_waits_for_explicit_selection_after_the_selected_task_is_removed")
            .replace('include_str!("removed-task-selection.json")', f'include_str!("{removed_fixture}")'))

    if service_readiness:
        path = unit / "🎹️keymap-and-launcher/🦀️.rs"
        launcher_events = path.read_text()
        service_fixture = launcher.with_name("service-readiness.json")
        if not (queued or reconnect):
            harness += between(helpers, "fn type_text(", "fn tabs(")
            harness += between(launcher_events, "fn start_through_the_launcher(", "#[test]")
        harness += (
            "\n" + test(launcher_events, "the_launcher_preserves_required_services_for_daemon_readiness")
            .replace(
                'semio_framework_test_fixtures::fixture_text!("../../../../../🧪️tests/🧫️fixtures/🔎️launcher/service-readiness.json")',
                f'include_str!("{service_fixture}")',
            )
        )

    if ready_dispatch:
        path = unit / "🔗️open-ready/🦀️.rs"
        dispatch_fixture = path.with_name("ready-dispatch.json")
        open_fixture = dashboard / "🧫️fixtures/🌐️open/🔣️.json"
        harness += "\n" + "\n".join(test(path.read_text(), method) for method in (
            "queued_ready_open_checks_the_same_session_and_address_after_daemon_updates",
            "open_ready_routes_keyboard_overview_and_context_menu_using_shared_vectors",
            "open_ready_customization_is_localized_deduplicated_and_cancellable",
        )).replace('include_str!("ready-dispatch.json")', f'include_str!("{dispatch_fixture}")').replace(
            'semio_framework_test_fixtures::fixture_text!("../../../../../🧫️fixtures/🌐️open/🔣️.json")',
            f'include_str!("{open_fixture}")',
        )

if "--frozen" in sys.argv:
    relative = terminal.relative_to(Path.cwd())
    frozen_root = Path(json.loads((lane.parents[1] / "semio-snapshot-root.json").read_text())["root"])
    terminal = frozen_root / relative
    core = terminal / "🧱️core"

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
try:
    with tempfile.TemporaryDirectory(prefix="fleet-terminal-", dir=generated) as work:
        scratch = Path(work).resolve()
        args = scratch / "rustc-args"
        exe = scratch / ("probe.exe" if os.name == "nt" else "probe")
        env = {**os.environ, "SEMIO_TEST_ARTIFACT_DIR": str(scratch),
               "TMPDIR": str(scratch), "TMP": str(scratch), "TEMP": str(scratch)}
        link = []
        if sdk:
            env["SDKROOT"] = str(Path(sdk).resolve(strict=True))
            location = subprocess.run([compiler, "--print", "target-libdir"], capture_output=True, text=True, check=True)
            linker = Path(location.stdout.splitlines()[-1]).parent / "bin/rust-lld"
            link = ["-Zunstable-options", "-Clinker-flavor=darwin-lld", "-Clinker=" + str(linker)]
        search.append("-Ldependency=" + str(scratch))
        rebuilt = {}
        for component in (core, terminal):
            manifest, data = manifest_of(component)
            crate = name(data["package"]["name"])
            cached = [path for path in lane.glob(f"*/*/out/lib{crate}-*.rlib") if path.stem.endswith("-" + path.parent.parent.name)]
            if cached:
                held = dependencies(archive(crate))
            else:
                held = {**dependencies(archive("semio_framework_repo_dashboard_daemon")), **held}
            direct = manifest_dependencies(data, held, rebuilt)
            source = (manifest.parent / data["lib"]["path"]).resolve()
            opts = ["--crate-type=rlib", "--emit=link,metadata", "--crate-name=" + crate, "--edition=2021", "--cfg", 'feature="testkit"', "--out-dir", str(scratch), str(source)]
            opts += [part for alias, path in direct.items() for part in external(alias, path)]
            args.write_text("\n".join([*opts, *search]) + "\n", encoding="utf-8")
            env.update(CARGO_MANIFEST_DIR=str(manifest.parent), CARGO_PKG_VERSION=data["package"]["version"])
            subprocess.run([compiler, "@" + str(args)], check=True, env=env)
            rebuilt[crate] = scratch / f"lib{crate}.rlib"
        source = scratch / "law.rs"
        source.write_text(harness, encoding="utf-8")
        direct["dashboard_terminal"] = rebuilt[crate]
        direct = {alias: direct[alias] for alias in (
            "dashboard_terminal", "dashboard_terminal_keys", "dashboard_launch", "dashboard_preferences", "dashboard_registry",
            "dashboard_wire", "dashboard_fleet", "serde_json", "ui_styling", "semio_ui_tui_frame", "semio_ui_tui_widgets",
            "semio_ui_tui_engine", "semio_ui_tui_core",
        )}
        opts = ["--test", "--edition=2021", str(source), "-o", str(exe), *link]
        opts += [part for alias, path in direct.items() for part in external(alias, path)]
        args.write_text("\n".join([*opts, *search]) + "\n", encoding="utf-8")
        subprocess.run([compiler, "@" + str(args)], check=True, env=env)
        raise SystemExit(subprocess.run([exe, "--nocapture"], check=False, env=env).returncode)
finally:
    try:
        generated.rmdir()
    except OSError:
        pass
