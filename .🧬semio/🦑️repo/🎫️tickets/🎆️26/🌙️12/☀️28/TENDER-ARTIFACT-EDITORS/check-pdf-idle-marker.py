from pathlib import Path
import os, shutil, subprocess, sys
try:
    import resource
except ImportError:
    resource = None
here = Path(__file__).resolve().parent
root = here.parents[6]
out = here / "🗑️generated"
source = (root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/🔗️xref/📥️retained-graph/🦀️.rs").read_text()
def take(start, end, offset=0):
    at = source.index(start, offset)
    return source[at:source.index(end, at)]
phase = take("enum Phase {", "\n\nstruct RawStream")
byte = take("enum BytePhase {", "\n\n/// 🧩️ Composes")
prepare = take("enum PreparePhase {", "\n\n#[derive(Clone, Copy, Debug, Eq, PartialEq)]")
marker = take("#[derive(Clone, Copy, Debug, Eq, PartialEq)]\npub(super) struct PdfAttachmentProgressMarker", "\n\n#[cfg(test)]")
byte_trace = take("    pub fn trace(&self) -> String {", "\n\n    pub fn advance(", source.index("impl PdfByteGraphCursor"))
stage = take("    pub fn stage_name(&self) -> &'static str {", "\n\n    /// 🧭️ Captures attachment", source.index("impl PdfFilePreparationCursor"))
mark = take("    pub(super) fn attachment_progress_marker(&self) -> PdfAttachmentProgressMarker {", "\n\n    /// 🧭 Names the preparation", source.index("impl PdfFilePreparationCursor"))
prep_trace = take("    pub fn trace(&self) -> String {", "\n\n    pub fn advance(", source.index("impl PdfFilePreparationCursor"))
stub = r'''
#![allow(dead_code)]
mod retained_graph {
    enum Phase_PLACEHOLDER {}
    BYTE_PLACEHOLDER
    PREPARE_PLACEHOLDER
    MARKER_PLACEHOLDER
    struct Current { num: u32 }
    struct Normal { stage: &'static str }
    impl Normal { fn trace(&self) -> &'static str { self.stage } }
    struct Projection { phase: Phase, current: Current, normal: Option<Normal> }
    struct PdfByteGraphCursor { phase: BytePhase, projection: Option<Box<Projection>> }
    impl PdfByteGraphCursor { BYTE_TRACE_PLACEHOLDER }
    struct Interpret;
    impl Interpret { fn trace(&self) -> &'static str { "interpret" } }
    struct PdfFilePreparationCursor { phase: PreparePhase, bytes: Option<Box<PdfByteGraphCursor>>, interpret: Option<Interpret> }
    impl PdfFilePreparationCursor { STAGE_PLACEHOLDER MARK_PLACEHOLDER PREP_TRACE_PLACEHOLDER }
    #[cfg(test)] mod tests {
        use super::*;
        #[test]
        fn actual_marker_agrees_with_actual_trace_on_frontiers() {
            assert!(!std::mem::needs_drop::<PdfAttachmentProgressMarker>());
            let mut cursor = PdfFilePreparationCursor { phase: PreparePhase::Allocate, bytes: None, interpret: None };
            let mut prior = cursor.attachment_progress_marker(); let mut trace = cursor.trace();
            assert_eq!(prior == cursor.attachment_progress_marker(), trace == cursor.trace());
            cursor.phase = PreparePhase::Bytes;
            assert_eq!(prior == cursor.attachment_progress_marker(), trace == cursor.trace());
            cursor.bytes = Some(Box::new(PdfByteGraphCursor { phase: BytePhase::Structure, projection: None }));
            prior = cursor.attachment_progress_marker(); trace = cursor.trace();
            cursor.bytes.as_mut().unwrap().phase = BytePhase::Project;
            assert_eq!(prior == cursor.attachment_progress_marker(), trace == cursor.trace());
            cursor.bytes.as_mut().unwrap().projection = Some(Box::new(Projection { phase: Phase::Normal, current: Current { num: 3 }, normal: Some(Normal { stage: "frame" }) }));
            prior = cursor.attachment_progress_marker(); trace = cursor.trace();
            cursor.bytes.as_mut().unwrap().projection.as_mut().unwrap().normal.as_mut().unwrap().stage = "decode";
            assert_eq!(prior == cursor.attachment_progress_marker(), trace == cursor.trace());
            prior = cursor.attachment_progress_marker(); trace = cursor.trace();
            cursor.bytes.as_mut().unwrap().projection.as_mut().unwrap().current.num = 4;
            assert_eq!(prior == cursor.attachment_progress_marker(), trace == cursor.trace());
            prior = cursor.attachment_progress_marker(); trace = cursor.trace();
            cursor.bytes.as_mut().unwrap().projection.as_mut().unwrap().phase = Phase::RawStream;
            assert_eq!(prior == cursor.attachment_progress_marker(), trace == cursor.trace());
            prior = cursor.attachment_progress_marker(); trace = cursor.trace();
            cursor.bytes.as_mut().unwrap().phase = BytePhase::CloseIndex;
            assert_eq!(prior == cursor.attachment_progress_marker(), trace == cursor.trace());
            prior = cursor.attachment_progress_marker(); trace = cursor.trace();
            cursor.bytes.as_mut().unwrap().projection.as_mut().unwrap().current.num = 9;
            assert_eq!(prior == cursor.attachment_progress_marker(), trace == cursor.trace());
            prior = cursor.attachment_progress_marker(); trace = cursor.trace();
            cursor.bytes.as_mut().unwrap().phase = BytePhase::Project;
            cursor.bytes.as_mut().unwrap().projection.as_mut().unwrap().phase = Phase::Normal;
            cursor.bytes.as_mut().unwrap().projection.as_mut().unwrap().normal = None;
            assert_eq!(prior == cursor.attachment_progress_marker(), trace == cursor.trace());
            prior = cursor.attachment_progress_marker(); trace = cursor.trace();
            cursor.phase = PreparePhase::Interpret;
            cursor.interpret = Some(Interpret);
            assert_eq!(prior == cursor.attachment_progress_marker(), trace == cursor.trace());
            prior = cursor.attachment_progress_marker(); trace = cursor.trace();
            cursor.bytes.as_mut().unwrap().phase = BytePhase::CloseIndex;
            assert_eq!(prior == cursor.attachment_progress_marker(), trace == cursor.trace());
        }
    }
}
'''
for key,value in (("enum Phase_PLACEHOLDER {}",phase),("BYTE_PLACEHOLDER",byte),("PREPARE_PLACEHOLDER",prepare),("MARKER_PLACEHOLDER",marker),("BYTE_TRACE_PLACEHOLDER",byte_trace),("STAGE_PLACEHOLDER",stage),("MARK_PLACEHOLDER",mark),("PREP_TRACE_PLACEHOLDER",prep_trace)): stub=stub.replace(key,value)
path=out / "pdf-idle-marker.rs"; path.write_text(stub)
rustc=os.environ.get("RUSTC") or shutil.which("rustc")
if not rustc:
    paths=sorted((Path.home()/".rustup/toolchains").glob("nightly-2026-07-20-*/bin/rustc*")); rustc=str(paths[0]) if paths else None
if not rustc: raise SystemExit("pinned Rust compiler unavailable")
binary=out/("pdf-idle-marker-test.exe" if os.name=="nt" else "pdf-idle-marker-test")
r=subprocess.run([rustc,"--edition=2021","--test","--crate-name","pdf_idle_marker",str(path),"-o",str(binary)],capture_output=True,text=True)
(out/"pdf-idle-marker-compile.log").write_text(r.stdout+r.stderr)
if not r.returncode:
    r=subprocess.run([str(binary)],capture_output=True,text=True); (out/"pdf-idle-marker-test.log").write_text(r.stdout+r.stderr); print(r.stdout,end="")
else: print("marker compile failed; diagnostics in ticket log")
print("marker exit=",r.returncode,"maxrss=",resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss if resource else "unavailable")
sys.exit(r.returncode)
