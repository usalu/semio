from itertools import product
import math
from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

root = Path.cwd()
editor = next(root.glob("✏️s/*plugins/*nest/*artifacts/*3d/*standards/*1/*subsets/*any/*editor"))
dispatch = next(editor.glob("*dispatch/*.rs")).read_text()
cases = json.loads(next(editor.glob("*modes/*edit/*tools/*nest/*tests/*fixtures/*displayed.json")).read_text())["cases"]
view = next(editor.glob("*modes/*edit/*tools/*nest/*view/*.rs")).read_text()
camera_cases = json.loads(next(editor.glob("*tests/*fixtures/camera-preview-demand.json")).read_text())
controller = next(editor.glob("*command-enum/*.rs")).read_text()
retained = controller.split("impl ArtifactCommandWork<EditorApp<Nest3dEditor>>", 1)[1]
assert retained.index("input.snapshot_read.validate_current(input.snapshot, cx)?") < retained.index("dispatch_commands::preview_for_action")
route = dispatch[dispatch.index("pub(crate) fn adopts_solver_pin"):dispatch.index("/// ✏️ Runs one command.")]
route += dispatch[dispatch.index("fn orbit_is_positioned("):dispatch.index("/// 🎞️ The camera pose defaults")]
start_preview = view.index("    pub fn placement_preview(")
placement = view[start_preview:view.index("\n    }", start_preview)+6] + "\n}"
start = r"""
#![allow(dead_code)]
struct Nest3dSnapshot;
struct Nest3dConfig { orbit_distance: f64 }
type Placement3d = u32;
#[derive(Clone, Copy)] struct Locale;
type Fault = &'static str;
fn refusal(code: &'static str, _: &str) -> Fault { code }
#[derive(Clone, Copy)]
struct Run { active: bool, payload: Option<u32>, source: [u8; 32] }
mod semio_plugin {
    pub type OriginalToolRunView<'a> = super::Run;
    pub(crate) fn surface_name(_: super::Locale, en: &'static str, _: &'static str) -> &'static str { en }
}
struct Nest3dRunView { live: Vec<Placement3d>, best: Vec<Placement3d>, phase: String }
impl Nest3dRunView {
PLACEMENTS
mod tools { pub mod nest {
    pub(crate) use super::super::Nest3dRunView;
    #[derive(Clone, Copy, PartialEq, Eq)] pub enum RunKind { Search, Fill }
    pub(crate) fn active_kind(run: Option<&super::super::Run>) -> Option<RunKind> { run.filter(|r| r.active).map(|_| RunKind::Search) }
} }
enum Nest3dEditorCommand {
    FillRemaining, PlaceWaiting {}, MovePlacements {}, TranslateSelection {}, RotateSelection {}, Nudge {},
    RotatePlacements {}, RotateQuarter {}, Pin {}, PinAll, Unpin {}, MeasureSelection,
    Orbit { step: String }, Duplicate {}, SetWaitingPage {}, Other
}
fn preview_for_document(_: &Nest3dSnapshot, run: Option<Run>, revision: Option<[u8; 32]>) -> Option<Nest3dRunView> {
    let run = run?;
    (run.active && run.payload == Some(1) && revision.is_none_or(|value| run.source == value))
        .then_some(Nest3dRunView { live: vec![1], best: vec![1], phase: "constructing".into() })
}
ROUTE
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args[0] == "placements" {
        let view = Nest3dRunView {
            phase: args[1].clone(), live: vec![0; args[2].parse().unwrap()], best: vec![0; args[3].parse().unwrap()],
        };
        print!("{}", view.placement_preview().is_none());
        return;
    }
    use Nest3dEditorCommand as C;
    if args[0] == "camera" {
        let config = Nest3dConfig { orbit_distance: args[2].parse().unwrap() };
        let command = C::Orbit { step: args[1].clone() };
        let run = Some(Run { active: true, payload: Some(1), source: [7; 32] });
        print!("{}", preview_for_action(&Nest3dSnapshot, &command, &config, run, Some([7; 32]), Some(Locale)).unwrap().is_some());
        return;
    }
    let command = match args[0].as_str() {
        "pin" => C::Pin {}, "pin-all" => C::PinAll, "unpin" => C::Unpin {}, _ => C::Other,
    };
    let active = args[1] == "1";
    let payload = if args[2] == "1" { Some(u32::from(args[3] == "1")) } else { None };
    let revision = (args[4] != "missing").then_some([7; 32]);
    let source = if args[4] == "mismatch" { [8; 32] } else { [7; 32] };
    let result = preview_for_action(&Nest3dSnapshot, &command, &Nest3dConfig { orbit_distance: 0.0 }, Some(Run { active, payload, source }), revision, Some(Locale));
    print!("{}", match result { Err("nest3d.pin.preview-stale") => "refused", Ok(Some(_)) => "preview", Ok(None) => "authored", _ => "invalid" });
}
"""
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch, sqlite3.connect(":memory:") as db:
    source = Path(scratch) / "check.rs"
    binary = Path(scratch) / "check"
    source.write_text(start.replace("PLACEMENTS", placement).replace("ROUTE", route))
    subprocess.run(["rustup", "run", "stable", "rustc", "--edition", "2021", str(source), "-o", str(binary)], check=True)
    for command, active, payload, decoded, revision in product(
        ("pin", "pin-all", "unpin", "stock"), (0, 1), (0, 1), (0, 1), ("current", "missing", "mismatch")
    ):
        (expected,) = db.execute("""
            select case
                when ?2 = 0 or ?3 = 0 or ?1 not in ('pin', 'pin-all') then 'authored'
                when ?4 = 1 and ?5 = 'current' then 'preview'
                else 'refused'
            end
        """, (command, active, payload, decoded, revision)).fetchone()
        actual = subprocess.check_output([str(binary), command, str(active), str(payload), str(decoded), revision], text=True)
        assert actual == expected, (command, active, payload, decoded, revision, actual, expected)
    for case in camera_cases:
        distance = float(case["distance"])
        (reads,) = db.execute("select ?='frame' or not (? and ? > 0)", (
            case["step"], math.isfinite(distance), distance if math.isfinite(distance) else 0
        )).fetchone()
        actual = subprocess.check_output([str(binary), "camera", case["step"], case["distance"]], text=True)
        assert actual == json.dumps(case["reads"]) == json.dumps(bool(reads)), case
    for case in cases:
        phase, live, best = case.get("phase", ""), len(case["live"]), len(case["best"])
        (use_authored,) = db.execute("select ?='preparing' and ?=0 and ?=0", (phase, live, best)).fetchone()
        actual = subprocess.check_output([str(binary), "placements", phase, str(live), str(best)], text=True)
        assert actual == json.dumps(case.get("authored", False)) == json.dumps(bool(use_authored)), case
print(f"96 spatial pin source cases and {len(cases)} preview layout cases and {len(camera_cases)} camera preview-demand cases match SQLite")
