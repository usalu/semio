"""🖼️ Exercise the real Fleet selection reconciliation in a standalone Rust test."""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile

lane = Path(sys.argv[1]).resolve(strict=True)
root = Path.cwd()
frozen = "--frozen" in sys.argv
folder = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal"
live = root / folder
if frozen:
    root = Path(json.loads((lane.parents[1] / "semio-snapshot-root.json").read_text())["root"])
panes = (root / folder / "📋️panes/🦀️.rs").read_text()
fixture = live / "🧪️tests/🔬️unit/📊️fleet/worker-selection.json"
compiler = Path(os.environ["SEMIO_SCOPED_INPUTS_RUSTC"]).resolve(strict=True)

def between(first, boundary):
    start = panes.index(first)
    return panes[start:panes.index(boundary, start + len(first))]

rows = between("#[derive(Clone, Debug, PartialEq, Eq)]", "/// 🪧️").replace("dashboard_keymap_editor::Action", "()")
state = between("#[derive(Default)]\npub struct Pane", "pub struct SessionSearch")
filters = between("#[derive(Default)]\npub struct Filter", "enum TaskTerm")
methods = between("impl Pane {", "pub struct PreferenceJob")
refresh = between("        let window = &mut self.windows[index];\n        if let Some(rows) = rows", "        let (offset, selected)")
refresh = refresh[refresh.index("        if let Some(rows) = rows"):]
pointer = "window.pane.selected = position;" if frozen else "window.pane.select_row(position);"
filter_change = "window.pane.filter.set(term.into());" if frozen else "window.pane.set_filter(term.into());"
harness = f"""
#![allow(dead_code)]
use serde_json::Value;
mod fleet {{ pub struct FleetProjection; }}
mod plane {{ pub struct PlaneProjection; }}
mod panes {{
    use super::*;
    {rows}
    {state}
    struct TasksProjection;
    struct SessionSearch;
    {filters}
    {methods}
    #[derive(Default)]
    struct FleetView {{back_to: Option<String>, drill: Option<String>}}
    enum Body {{ Fleet(FleetView) }}
    struct Window {{ pane: Pane, body: Body }}
    struct Link {{ receiving_sessions: bool }}
    struct View {{ link: Link }}
    impl View {{
        fn refresh(&self, window: &mut Window, origins: &[String]) {{
            let rows = Some(std::iter::once(("header".into(), RowAction::None)).chain(
                origins.iter().filter(|origin| window.pane.filter.matches(&[origin])).map(|origin| (origin.clone(), RowAction::FleetOrigin(origin.clone())))
            ).collect());
            let age = None::<(usize, String)>;
            let fleet_projection = Some(fleet::FleetProjection);
            let plane_projection = None;
            let tasks_projection = None;
            let page = 12;
            {refresh}
        }}
    }}
    fn current(window: &Window) -> Option<&str> {{
        match window.pane.current() {{ Some(RowAction::FleetOrigin(worker)) => Some(worker), _ => None }}
    }}
    #[test]
    fn fleet_updates_never_retarget_a_missing_worker() {{
        fn ids(rows: &Value) -> Vec<String> {{
            rows.as_array().unwrap().iter().map(|row| row.as_str().unwrap().into()).collect()
        }}
        let data: Value = serde_json::from_str(include_str!(env!("SEMIO_FLEET_SELECTION_FIXTURE"))).unwrap();
        let view = View {{ link: Link {{ receiving_sessions: false }} }};
        for case in data["cases"].as_array().unwrap() {{
            let mut origins = ids(&data["initial"]["origins"]);
            let mut window = Window {{ pane: Pane::default(), body: Body::Fleet(FleetView::default()) }};
            view.refresh(&mut window, &origins);
            window.pane.selected = origins.iter().position(|origin| Some(origin.as_str()) == data["initial"]["selected"].as_str()).unwrap() + 1;
            for step in case["steps"].as_array().unwrap() {{
                if step["origins"].is_array() {{
                    origins = ids(&step["origins"]);
                    view.refresh(&mut window, &origins);
                }}
                if step["sort"] == true {{
                    origins.reverse();
                    view.refresh(&mut window, &origins);
                }}
                if step["down"].is_string() {{ window.pane.select(1); }}
                if let Some(worker) = step["click"].as_str() {{
                    let position = window.pane.rows.iter().position(|(_, action)| matches!(action, RowAction::FleetOrigin(origin) if origin == worker)).unwrap();
                    {pointer}
                }}
                if let Some(term) = step["filter"].as_str() {{
                    {filter_change}
                    view.refresh(&mut window, &origins);
                }}
                assert_eq!(current(&window), step["expected"].as_str(), "{{}} {{step}}", case["name"]);
            }}
        }}
    }}
}}
"""

removed_fixture = live / "🧪️tests/🔬️unit/🖼️window-focus-and-sessions/removed-task-selection.json"
if "--removed-task" in sys.argv:
    members = harness[harness.index("mod panes {"):harness.index("    impl View {")]
    members = members.replace("mod panes {", "mod removed_panes {").replace("enum Body { Fleet(FleetView) }", "enum Body { Fleet(FleetView), Overview }")
    marker = next(line.strip() for line in panes.splitlines() if "pane.removed_task { rows.insert(0," in line)
    marker = marker.replace("self.windows[index].pane", "window.pane").replace("text.stop_expired.as_str()", '"removed"')
    harness += members + f"""
    impl View {{
        fn refresh(&self, window: &mut Window, sessions: &[(&str, bool)]) {{
            let mut rows = Vec::new();
            if !window.pane.filter.active() {{ rows.push(("launcher".into(), RowAction::NewTask)); }}
            for (id, ready) in sessions {{
                rows.push((id.to_string(), RowAction::Session(id.to_string())));
                if *ready {{ rows.push((id.to_string(), RowAction::OpenReady(id.to_string()))); }}
            }}
            {marker}
            let rows = Some(rows);
            let age = None::<(usize, String)>;
            let fleet_projection = None;
            let plane_projection = None;
            let tasks_projection = None;
            let page = 12;
            {refresh}
        }}
    }}

    fn target(window: &Window) -> Option<&str> {{
        match window.pane.current() {{
            Some(RowAction::Session(id) | RowAction::OpenReady(id)) => Some(id),
            _ => None,
        }}
    }}

    #[test]
    fn overview_waits_for_explicit_selection_after_the_selected_task_is_removed() {{
        let data: Value = serde_json::from_str(include_str!(env!("SEMIO_REMOVED_SELECTION_FIXTURE"))).unwrap();
        let view = View {{ link: Link {{ receiving_sessions: false }} }};
        for case in data["cases"].as_array().unwrap() {{
            let mut window = Window {{ pane: Pane::default(), body: Body::Overview }};
            let mut sessions = vec![("api", case["selected"][0] == "open_ready"), ("worker", false)];
            if let Some(query) = case["filter"].as_str() {{ window.pane.set_filter(query.into()); }}
            view.refresh(&mut window, &sessions);
            let selected_id = case["selected"][1].as_str().unwrap();
            let action = if sessions[0].1 {{ RowAction::OpenReady(selected_id.into()) }} else {{ RowAction::Session(selected_id.into()) }};
            window.pane.selected = window.pane.rows.iter().position(|(_, candidate)| *candidate == action).unwrap();
            let removed = case["removed"].as_str().unwrap();
            window.pane.hold_removed_task(removed);
            sessions.retain(|(session, _)| *session != removed);
            view.refresh(&mut window, &sessions);
            assert_eq!(target(&window), case["expected"].as_str(), "{{}}", case["name"]);
            if case["expected"].is_null() {{
                view.refresh(&mut window, &sessions);
                assert_eq!(window.pane.current(), Some(&RowAction::None));
                window.pane.select_row(0);
                assert!(target(&window).is_none());
            }}
            match case["navigate"].as_str() {{
                Some("down") => window.pane.select(1),
                Some("filter") => window.pane.set_filter("bun".into()),
                Some("click") => {{
                    let row = window.pane.rows.iter().position(|(_, candidate)| *candidate == RowAction::Session("worker".into())).unwrap();
                    window.pane.select_row(row);
                }}
                _ => continue,
            }}
            view.refresh(&mut window, &sessions);
            assert_eq!(target(&window), case["expectedAfterNavigation"].as_str(), "{{}}", case["name"]);
            assert!(!window.pane.removed_task);
        }}
    }}
}}
"""

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
try:
    with tempfile.TemporaryDirectory(prefix="fleet-select-", dir=generated) as work:
        scratch = Path(work).resolve()
        source = scratch / "unit.rs"
        exe = scratch / ("probe.exe" if os.name == "nt" else "probe")
        source.write_text(harness, encoding="utf-8")
        env = {**os.environ, "SEMIO_FLEET_SELECTION_FIXTURE": str(fixture), "SEMIO_REMOVED_SELECTION_FIXTURE": str(removed_fixture),
               "TMPDIR": str(scratch), "TMP": str(scratch), "TEMP": str(scratch)}
        serde = next(path for path in sorted(lane.glob("*/**/out/libserde_json-*.rlib")) if path.stem.endswith("-" + path.parent.parent.name))
        flags = ["--test", "--edition=2021", str(source), "-o", str(exe)]
        flags += [f"--extern=serde_json={item}" for item in (serde, serde.with_suffix(".rmeta"))]
        flags += ["-Ldependency=" + str(folder) for folder in sorted(lane.glob("*/*/out")) if folder.is_dir()]
        sdk = os.environ.get("SEMIO_SCOPED_INPUTS_MACOS_SDK")
        if sdk:
            env["SDKROOT"] = str(Path(sdk).resolve(strict=True))
            location = subprocess.run([compiler, "--print", "target-libdir"], capture_output=True, text=True, check=True)
            link = Path(location.stdout.splitlines()[-1]).parent / "bin/rust-lld"
            flags += ["-Zunstable-options", "-Clinker-flavor=darwin-lld", "-Clinker=" + str(link)]
        args = scratch / "args"
        args.write_text("\n".join(flags) + "\n", encoding="utf-8")
        subprocess.run([compiler, "@" + str(args)], check=True, env=env)
        status = subprocess.run([exe, "--nocapture"], check=False, env=env).returncode
        raise SystemExit(status)
finally:
    try:
        generated.rmdir()
    except OSError:
        pass
