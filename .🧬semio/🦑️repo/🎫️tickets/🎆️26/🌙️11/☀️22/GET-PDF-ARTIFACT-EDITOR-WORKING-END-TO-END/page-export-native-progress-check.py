from pathlib import Path
import json
import re
import struct
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent
root = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command")
contract = (root / "🔖️checkpoint-and-work-contract/🦀️.rs").read_text()
job = (root / "🧵️retained-command-job/🦀️.rs").read_text()
pdf = (Path(sys.argv[1]) / "📤️export/🦀️.rs").read_text()
types = contract[contract.index("/// 📊️ A semantic stage"):contract.index("pub enum ArtifactCommandWorkStep")]
method = re.search(r"^    pub\(super\) fn work_preview\([\s\S]+?\n    \}", job, re.M)[0].replace("pub(super) fn", "fn", 1)
producer = re.search(r"^    fn page_progress\([\s\S]+?\n    \}", pdf, re.M)[0]
publisher = re.search(r"^            Some\(ArtifactCommandPublication::PageProgress\) => \{([\s\S]+?)\n            \}", job, re.M)[1]
assert job.index("let page_progress = work.page_progress()") > job.index("let step = work.step(&input, cx)?;")
assert "self.work_preview(preview, page_progress, cx)?;" in job
assert "fn supports_checkpoint(&self) -> bool { false }" in pdf

cases = json.loads((ticket / "page-export-progress-cases.json").read_text())
phase_names = ["Prepare", "Render", "Encode", "Package", "Extract"]
wire_rows = []
for case in cases:
    for row in case["records"]:
        if not isinstance(row, list) or row[0] > 4:
            continue
        phase, completed, total = row
        valid = total > 0 and ((phase == 0 and completed == 0) or (phase in [1, 2, 4] and completed < total) or (phase == 3 and completed == total))
        if valid:
            data = list(struct.pack("<4sB3sII", b"SPG1", phase, bytes(3), completed, total))
            expected = "Some([" + ", ".join(map(str, data)) + "])"
        else:
            expected = "None"
        wire_rows.append(f"assert_eq!(ArtifactPageProgress {{ phase: ArtifactPageProgressPhase::{phase_names[phase]}, completed_pages: {completed}, total_pages: {total} }}.to_wire(), {expected});")

shim = r'''
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct RetainedCloneProgress { copied_items: usize, copied_bytes: usize }
#[derive(Clone, Copy)]
struct Grant { maximum_items: usize, maximum_copy_bytes: usize, maximum_depth: usize }
type ValueError = ();
struct StepContext<'a> {
    grant: Grant, fuel: u64, cancelled: bool, refuse: bool, settled: RetainedCloneProgress,
    life: std::marker::PhantomData<&'a ()>,
}
impl StepContext<'_> {
    fn retained_grant(&self) -> Grant { self.grant }
    fn fuel_remaining(&self) -> u64 { self.fuel }
    fn is_cancelled(&self) -> bool { self.cancelled }
    fn consume_retained(&mut self, value: RetainedCloneProgress) -> Result<(), ValueError> {
        if self.refuse { return Err(()); }
        self.settled.copied_items += value.copied_items;
        self.settled.copied_bytes += value.copied_bytes;
        Ok(())
    }
    fn consume_fuel(&mut self, value: u64) { self.fuel -= value; }
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum ArtifactCommandPublication { PageProgress, Static }
enum JobPublicationKind { Preview }
#[derive(Default)]
struct Publication { pointer: Option<usize>, snapshot: Option<[u8;16]> }
impl Publication {
    fn advance_from_source(&mut self, _: JobPublicationKind, bytes: &[u8], _: &mut StepContext<'_>) -> Result<Option<[u8;16]>, ValueError> {
        let pointer = bytes.as_ptr() as usize;
        let result = if let Some(first) = self.pointer.take() {
            assert_eq!(pointer, first);
            Some(bytes.try_into().unwrap())
        } else {
            self.pointer = Some(pointer);
            None
        };
        self.snapshot = Some(bytes.try_into().unwrap());
        Ok(result)
    }
}
struct Job {
    progress_steps: u32,
    progress_interval: u32,
    reporting: bool,
    publication_delivered: bool,
    pending_publication: Option<ArtifactCommandPublication>,
    page_preview: Option<[u8; ArtifactPageProgress::WIDTH]>,
    publication: Publication,
}
impl Job {
    fn reports_progress(&self) -> bool { self.reporting }
    fn preview(&mut self, _: &'static [u8]) { self.pending_publication = Some(ArtifactCommandPublication::Static); }
    fn unadmitted_input() -> ValueError { () }
    WORK_METHOD
    fn finish_preview(&mut self, cx: &mut StepContext<'_>) -> Result<Option<[u8;16]>, ValueError> {
        PUBLISH_BODY
    }
}
struct PageRasterFinish(bool);
impl PageRasterFinish { fn is_complete(&self) -> bool { self.0 } }
struct Pictures { completed: usize, total: usize, color: Option<PageRasterFinish> }
impl Pictures { fn progress(&self) -> (usize, usize) { (self.completed, self.total) } }
struct Svg { completed: usize, total: usize }
impl Svg { fn progress(&self) -> (usize, usize) { (self.completed, self.total) } }
struct Print { source: Svg }
struct Text { completed: usize, total: usize }
impl Text { fn progress(&self) -> (usize, usize) { (self.completed, self.total) } }
struct ExportWork { text: Option<Text>, pictures: Option<Pictures>, svg: Option<(Svg, ())>, print: Option<Print> }
impl ExportWork { PRODUCER_METHOD }

fn main() {
    WIRE_ROWS
    let mut job = Job { progress_steps: 0, progress_interval: 2, reporting: true, publication_delivered: false, pending_publication: None, page_preview: None, publication: Publication::default() };
    let mut cx = StepContext { grant: Grant { maximum_items: 1, maximum_copy_bytes: 16, maximum_depth: 1 }, fuel: 20, cancelled: false, refuse: false, settled: Default::default(), life: Default::default() };
    let frame = ArtifactPageProgress { phase: ArtifactPageProgressPhase::Render, completed_pages: 0, total_pages: 2 };
    job.work_preview(b"", Some(frame), &mut cx).unwrap();
    assert!(job.pending_publication.is_none());
    job.work_preview(b"", Some(frame), &mut cx).unwrap();
    assert!(job.pending_publication.is_none());
    assert_eq!(cx.settled, Default::default());
    cx.grant.maximum_copy_bytes = 17;
    cx.refuse = true;
    assert!(job.work_preview(b"", Some(frame), &mut cx).is_err());
    assert!(job.pending_publication.is_none());
    assert_eq!(cx.fuel, 20);
    cx.refuse = false;
    job.work_preview(b"", Some(frame), &mut cx).unwrap();
    assert_eq!(cx.settled, RetainedCloneProgress { copied_items: 1, copied_bytes: 17 });
    assert_eq!(cx.fuel, 19);
    assert_eq!(job.pending_publication, Some(ArtifactCommandPublication::PageProgress));
    assert!(job.finish_preview(&mut cx).unwrap().is_none());
    assert!(!job.publication_delivered);
    assert_eq!(job.finish_preview(&mut cx).unwrap(), frame.to_wire());
    assert!(job.publication_delivered);
    job.pending_publication = None;
    for _ in 0..4 { job.work_preview(b"", Some(frame), &mut cx).unwrap(); }
    assert!(job.pending_publication.is_none());
    assert_eq!(cx.settled.copied_items, 1);
    cx.cancelled = true;
    let next = ArtifactPageProgress { completed_pages: 1, ..frame };
    for _ in 0..2 { job.work_preview(b"", Some(next), &mut cx).unwrap(); }
    assert_eq!(job.page_preview, frame.to_wire());
    assert!(job.pending_publication.is_none());

    let work = ExportWork { text: None, pictures: None, svg: None, print: None };
    assert!(work.page_progress().is_none());
    for (count, color, phase) in [
        (0, Some(PageRasterFinish(false)), ArtifactPageProgressPhase::Render),
        (0, Some(PageRasterFinish(true)), ArtifactPageProgressPhase::Encode),
        (1, None, ArtifactPageProgressPhase::Render),
        (2, None, ArtifactPageProgressPhase::Package),
    ] {
        let work = ExportWork { text: None, pictures: Some(Pictures { completed: count, total: 2, color }), svg: None, print: None };
        let observed = work.page_progress().unwrap();
        assert!(observed.phase == phase);
        assert_eq!((observed.completed_pages, observed.total_pages), (count as u32, 2));
    }
    for (count, phase) in [(0, ArtifactPageProgressPhase::Render), (1, ArtifactPageProgressPhase::Render), (2, ArtifactPageProgressPhase::Package)] {
        let work = ExportWork { text: None, pictures: None, svg: Some((Svg { completed: count, total: 2 }, ())), print: None };
        let observed = work.page_progress().expect("stacked SVG progress");
        assert!(observed.phase == phase);
        assert_eq!((observed.completed_pages, observed.total_pages), (count as u32, 2));
    }
    for count in 0..=2 {
        let work = ExportWork { text: None, pictures: None, svg: None, print: Some(Print { source: Svg { completed: count, total: 2 } }) };
        let expected = (count < 2).then(|| ArtifactPageProgress { phase: ArtifactPageProgressPhase::Render, completed_pages: count as u32, total_pages: 2 });
        assert_eq!(work.page_progress().and_then(ArtifactPageProgress::to_wire), expected.and_then(ArtifactPageProgress::to_wire));
    }
}
'''
for key, value in [("WORK_METHOD", method), ("PUBLISH_BODY", publisher), ("PRODUCER_METHOD", producer), ("WIRE_ROWS", "\n".join(wire_rows))]:
    shim = shim.replace(key, value)
with tempfile.TemporaryDirectory(prefix="native-page-preview-", dir=ticket / "🗑️generated") as directory:
    work = Path(directory)
    source = work / "native.rs"
    source.write_text(types + shim)
    out = work / ("preview.exe" if sys.platform == "win32" else "preview")
    command = ["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2021", "-Awarnings", str(source)]
    subprocess.run(command + ["-o", str(out)], check=True)
    subprocess.run([str(out)], check=True)
    subprocess.run(command + ["--target", "wasm32-wasip2", "--crate-type=lib", "--emit=metadata", "-o", str(work / "native.rmeta")], check=True)

print(f"{len(wire_rows)} mounted producer records matched independent Python framing; original publication slot, grant and PNG, SVG and Print phase controls passed")
