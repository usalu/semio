"""🧪 Exercise actual report routing and localized description without rebuilding the guest."""
import json
from pathlib import Path
import re
import subprocess
import sys

editor, scratch = map(Path, sys.argv[1:3])
scratch.mkdir(parents=True, exist_ok=True)
retained = editor / "📤️export-tool-job/🧵️retained"
fixture = json.loads((retained / "report-publications.json").read_text())
transient = editor / "🎭️modes/✏️edit/🪟️windows/📐️blueprint/🫧️transient/🦀️.rs"
report = transient.read_text().split("semio_framework_value::artifact_retire_struct!", 1)[0].split("/// 📦️", 1)[1]
report = re.sub(r"(?m)^#\[value\([^\n]*\)\]\n", "", "/// 📦️" + report)
report = re.sub(r"(?m)^    #\[value\(default\)\]\n", "", report)
report = report.replace(", ToValue, FromValue", "")
work = (retained / "🦀️.rs").read_text()
routing = "fn report_to_windows(" + work.split("fn report_to_windows(", 1)[1].split("type WorkInput", 1)[0]
prefix = r"""
const LAYOUT_PLAY_WINDOW_BLUEPRINT: &str = "layout-blueprint";
const LAYOUT_PLAY_WINDOW_PREVIEW: &str = "layout-preview";

mod semio_ui_contract {
    pub struct UiText(String);
    impl UiText {
        pub fn clipped(value: &str) -> Self { Self(value.to_owned()) }
        pub fn as_str(&self) -> &str { &self.0 }
    }
}

mod semio_plugin {
    use super::*;
    #[derive(Copy, Clone)] pub enum Locale { En, De }
    pub struct ViewModel { pub window_id: Option<String>, pub window_instances: Vec<Window> }
    pub struct Window { pub id: String, pub window_kind_id: String }
    pub struct WindowTransientSnapshot(pub crate::blueprint::transient::State);
    pub struct WindowTransientMutation { pub id: String, pub kind: &'static str, pub mutation: blueprint::transient::LayoutWindowTransientMutation }
    pub trait Owner { const KIND: &'static str; }
    impl WindowTransientMutation {
        pub fn of<O: Owner>(id: &str, mutation: blueprint::transient::LayoutWindowTransientMutation) -> Self {
            Self { id: id.into(), kind: O::KIND, mutation }
        }
    }
}

mod blueprint {
    pub mod transient {
        use super::super::*;
        pub struct LayoutBlueprintWindowTransientOwner;
        pub struct LayoutPreviewWindowTransientOwner;
        impl semio_plugin::Owner for LayoutBlueprintWindowTransientOwner { const KIND: &'static str = LAYOUT_PLAY_WINDOW_BLUEPRINT; }
        impl semio_plugin::Owner for LayoutPreviewWindowTransientOwner { const KIND: &'static str = LAYOUT_PLAY_WINDOW_PREVIEW; }
        #[derive(Default, Clone)] pub struct State { pub export_report: Option<Box<LayoutExportReport>>, pub local: bool }
        pub enum LayoutWindowTransientMutation { Snapshot { transient: State } }
        pub fn from_snapshot(source: Option<&semio_plugin::WindowTransientSnapshot>) -> State {
            source.map(|owner| owner.0.clone()).unwrap_or_default()
        }
    }
}
"""


def rust_string(value):
    return json.dumps(value, ensure_ascii=False)


windows = ", ".join(
    f"semio_plugin::Window {{ id: {rust_string(row['id'])}.into(), window_kind_id: {rust_string(row['kind'])}.into() }}"
    for row in fixture["windows"]
)
rows = ", ".join(f"({rust_string(row['id'])}, {rust_string(row['kind'])})" for row in fixture["expected"])
texts = ", ".join(
    f"(semio_plugin::Locale::{key.capitalize()}, [{', '.join(map(rust_string, value))}])"
    for key, value in fixture["report"].items()
)
main = r"""
fn main() {
    use blueprint::transient::{LayoutWindowTransientMutation, State};
    let view = semio_plugin::ViewModel { window_id: Some(TARGET.into()), window_instances: vec![WINDOWS] };
    let snapshot = semio_plugin::WindowTransientSnapshot(State { local: true, export_report: None });
    let report = LayoutExportReport::of([(CODE.into(), SUBJECT.into())]).unwrap();
    let expected = [ROWS];
    for supplied in [Some(report), None] {
        let issued = report_to_windows(&view, Some(&snapshot), supplied.clone());
        assert_eq!(issued.len(), expected.len());
        for (row, (id, kind)) in issued.into_iter().zip(expected) {
            assert_eq!(row.id, id);
            assert_eq!(row.kind, kind);
            let LayoutWindowTransientMutation::Snapshot { transient } = row.mutation;
            assert_eq!(transient.local, id == TARGET);
            assert_eq!(transient.export_report.as_deref(), supplied.as_ref());
            for (locale, lines) in [TEXTS] {
                let observed = transient.export_report.as_deref().map(|report| report.lines(locale)).unwrap_or_default();
                if supplied.is_some() {
                    assert_eq!(observed, lines);
                    assert_eq!(LayoutExportReport::description(&observed).unwrap().as_str(), lines.join(" "));
                } else {
                    assert!(observed.is_empty());
                    assert!(LayoutExportReport::description(&observed).is_none());
                }
            }
        }
    }
}
"""
params = {"WINDOWS": windows, "ROWS": rows, "TEXTS": texts, "TARGET": rust_string(fixture["target"]),
          "CODE": rust_string(fixture["loss"]["code"]), "SUBJECT": rust_string(fixture["loss"]["subject"])}
main = re.sub(r"\b(" + "|".join(params) + r")\b", lambda match: params[match.group()], main)
exe = scratch / ("report.exe" if sys.platform == "win32" else "report")
subprocess.run(
    ["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2024", "-Awarnings", "-o", str(exe), "-"],
    text=True, input="\n".join([prefix, report, routing, main]), check=True,
)
subprocess.run([str(exe.resolve())], check=True)
print("Actual Layout report routing and localization passed for Blueprint, Preview, unrelated windows and clean export.")
