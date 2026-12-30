"""🔐 Exercise the actual worksheet-link retained work with a narrow funded runtime."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from urllib.parse import urlsplit

here = Path(__file__).parent
scope = {"__file__": str(here / "open-link-intent-probe.py")}
probe = (here / "open-link-intent-probe.py").read_text().split("fixture = json.loads")[0]
exec(probe, scope)
base = scope["base"]
intent = scope["source"].split("/// 📥 Parses")[0]
model = """
type Area = ((u32, u32), (u32, u32));
mod hyperlink {
    pub fn area(reference: &str) -> Option<super::Area> {
        (reference == "A1").then_some(((1, 0), (1, 0)))
    }
}
"""
policy = Path("🧰️framework/🔨️modules/🖱️ui/🧬️contract/external-link.rs").read_text()
engine = (base / "📌️worksheet-pin/open-link-job.rs").read_text()
work = engine[engine.index("const RAW_BYTES:"):engine.index("/// 🧰️ Owns")]
runtime = r"""
use std::{marker::PhantomData, mem::size_of};
use intent::{OpenLinkIntent, WindowSelection};
const ACTION: &str = "open-link";
const SHEETS_DOMAIN: &str = "worksheets";
use policy::{is_external_link, EXTERNAL_LINK_MAX_BYTES};
#[derive(Clone, Copy, Default)]
struct RetirementDemand { copy_bytes: usize, capacity_bytes: usize, depth: usize }
#[derive(Clone, Copy, Default)]
struct RetainedCloneProgress { copied_items: usize, copied_bytes: usize, retained_capacity_bytes: usize }
enum RetainedCloneStep { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress) }
struct RetainedWorkOutcome { result: Result<RetainedCloneStep, ValueError>, work: usize }
#[derive(Debug)]
struct ValueError(&'static str);
impl ValueError {
    fn invariant(detail: &'static str) -> Self { Self(detail) }
    fn with_retained_progress(self, _: RetainedCloneProgress) -> Self { self }
}
type OriginalTurnFailure = ValueError;
struct StepContext<'a> { grant: usize, current: &'a bool }
struct Credit { reserved: usize, used: usize, actual: Option<usize> }
impl Credit {
    fn remaining_work_units(&self) -> Result<usize, ValueError> { Ok(self.reserved - self.used) }
    fn performed(&mut self, work: usize) -> Result<bool, ValueError> {
        if work > self.reserved - self.used { return Ok(false); }
        self.used += work;
        Ok(true)
    }
    fn actual(&mut self) -> &mut Option<usize> { &mut self.actual }
    fn performed_work(&self) -> usize { self.used }
}
fn run_work(cx: &StepContext<'_>, demand: RetirementDemand, effect: impl FnOnce(&mut Credit) -> RetainedWorkOutcome) -> Result<bool, ValueError> {
    let mut credit = Credit { reserved: cx.grant, used: 0, actual: None };
    let outcome = effect(&mut credit);
    assert_eq!(credit.used, outcome.work);
    assert!(credit.actual.unwrap_or(0) <= demand.capacity_bytes);
    outcome.result.map(|_| credit.used != 0)
}
struct CommittedRead;
impl CommittedRead {
    fn validate_current(&self, _: &XlsxSnapshot, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if *cx.current { Ok(()) } else { Err(ValueError("workbook changed")) }
    }
}
enum ViewerPinCommand { Unrelated, OpenLink(OpenLinkIntent) }
trait ArtifactApp { type Snapshot; type Command; }
struct App;
impl ArtifactApp for App { type Snapshot = XlsxSnapshot; type Command = ViewerPinCommand; }
struct XlsxSnapshot { url: String }
struct WorksheetPinOwner;
struct Pin { relationship_id: Option<String> }
struct Config { pin: Pin, id: String }
impl Config {
    fn get<T>(&self) -> Option<&Pin> { Some(&self.pin) }
    fn window_id(&self) -> &str { &self.id }
}
struct Window { id: String, window_kind_id: String }
struct View { window_id: Option<String>, window_instances: Vec<Window> }
struct ArtifactOwnedToolJobContext<A> { app_instance_id: u32, canonical_base_revision: [u8; 32], view_state: Option<Box<View>>, window_config: Option<Config>, marker: PhantomData<A> }
mod protocol {
    pub struct InteractionState { pub selection: std::collections::BTreeMap<&'static str, DomainSelection> }
    pub struct DomainSelection { pub ids: Vec<String> }
}
struct ArtifactCommandInputs<'a, A: ArtifactApp> {
    command: &'a A::Command, snapshot: &'a A::Snapshot, snapshot_read: CommittedRead,
    context: Option<&'a ArtifactOwnedToolJobContext<A>>, interaction: &'a protocol::InteractionState,
}
enum Effect { OpenExternalUrl { url: String } }
struct Emit(Effect);
impl Emit { fn effect(effect: Effect) -> Self { Self(effect) } }
enum ArtifactCommandWorkStep<A> {
    Pending { stage: &'static str, preview: &'static [u8] },
    Progress { stage: &'static str, preview: &'static [u8] },
    Complete(Emit),
    Unused(PhantomData<A>),
}
trait ArtifactCommandWork<A: ArtifactApp> {
    fn tool_id(&self) -> &'static str;
    fn extent(&self, command: &A::Command, snapshot: &A::Snapshot, interaction: &protocol::InteractionState, context: Option<&ArtifactOwnedToolJobContext<A>>) -> Option<usize>;
    fn work_demands(&self, input: &ArtifactCommandInputs<'_, A>, limit: usize) -> Result<RetirementDemand, ValueError>;
    fn step(&mut self, input: &ArtifactCommandInputs<'_, A>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<A>, OriginalTurnFailure>;
}
#[derive(PartialEq)]
enum OpenLinkSourceStep { Checking, Ready }
struct OpenLinkSourceCursor { remaining: usize }
impl OpenLinkSourceCursor {
    fn new(intent: &OpenLinkIntent, _: WindowSelection) -> Result<Self, &'static str> {
        intent.area().ok_or("invalid area")?;
        Ok(Self { remaining: 3 })
    }
    fn advance(&mut self, _: &XlsxSnapshot, _: &OpenLinkIntent) -> Result<OpenLinkSourceStep, &'static str> {
        self.remaining -= 1;
        Ok(if self.remaining == 0 { OpenLinkSourceStep::Ready } else { OpenLinkSourceStep::Checking })
    }
    fn target<'a>(&self, snapshot: &'a XlsxSnapshot) -> Option<&'a str> {
        (self.remaining == 0).then_some(snapshot.url.as_str())
    }
}
fn run(url: &str, remains_current: bool, owns_window: bool) -> (String, usize) {
    let command = ViewerPinCommand::OpenLink(OpenLinkIntent {
        instance: 1, revision: "a1".repeat(32), window: "w".into(), sheet: "r1".into(), sheet_name: "Sheet".into(), source: "A1".into(),
    });
    let config = Config { pin: Pin { relationship_id: Some("r1".into()) }, id: "w".into() };
    let context = ArtifactOwnedToolJobContext::<App> {
        app_instance_id: if owns_window { 1 } else { 2 }, canonical_base_revision: [0xa1; 32],
        view_state: Some(Box::new(View { window_id: Some("w".into()), window_instances: vec![Window { id: "w".into(), window_kind_id: "framework.window.table".into() }] })),
        window_config: Some(config), marker: PhantomData,
    };
    let snapshot = XlsxSnapshot { url: url.into() };
    let interaction = protocol::InteractionState { selection: Default::default() };
    let input = ArtifactCommandInputs { command: &command, snapshot: &snapshot, snapshot_read: CommittedRead, context: Some(&context), interaction: &interaction };
    let mut job = OpenLinkWork::default();
    let mut paid = 0;
    for turn in 0..5 {
        let current = remains_current || turn < 3;
        let mut cx = StepContext { grant: usize::from(turn != 0), current: &current };
        match job.step(&input, &mut cx) {
            Ok(ArtifactCommandWorkStep::Pending { .. }) => continue,
            Ok(ArtifactCommandWorkStep::Progress { .. }) => paid += 1,
            Ok(ArtifactCommandWorkStep::Complete(Emit(Effect::OpenExternalUrl { url }))) => return (url, paid),
            Err(ValueError("worksheet link target was refused")) => return ("scheme".into(), paid),
            Err(ValueError("workbook changed" | "worksheet link view changed")) => return ("stale".into(), paid),
            result => panic!("unexpected retained result: {}", result.err().map_or("work", |err| err.0)),
        }
    }
    ("missing".into(), paid)
}
"""
fixture = json.loads((here / "open-link-job-fixture.json").read_text())
checks = ["fn main() {"]
for case in fixture:
    url, current, owner = case["url"], case["current"], case["owner"]
    approved = urlsplit(url).scheme in {"http", "https"} and current and owner
    assert approved == (case["expected"] == "open"), case["name"]
    expected = url if approved else case["expected"]
    count = 0 if not owner else 2 if not current else 3
    checks.append(f"assert_eq!(run({json.dumps(url)}, {str(current).lower()}, {str(owner).lower()}), ({json.dumps(expected)}.to_owned(), {count}), {json.dumps(case['name'])});")
checks.append("}")
generated = here / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as directory:
    path = Path(directory)
    unit = path / "click.rs"
    binary = path / ("click.exe" if os.name == "nt" else "click")
    unit.write_text("\n".join((model, "mod policy {", policy, "}", "mod intent { use super::*;", intent, "}", runtime, work, *checks)))
    rustc = shutil.which("rustc") or Path.home() / ".cargo/bin/rustc"
    subprocess.run([rustc, "--edition=2024", "-Awarnings", "-o", binary, unit], check=True)
    subprocess.run([binary], check=True)
print(f"{len(fixture)} actual retained link job scenarios passed with bounded runtime fixtures")
