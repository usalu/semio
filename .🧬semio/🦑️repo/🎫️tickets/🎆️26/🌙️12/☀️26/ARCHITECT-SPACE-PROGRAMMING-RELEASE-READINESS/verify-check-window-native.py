"""🧪 Exercise the actual Rust window implementation with the language-neutral manifest vectors."""
import json
import subprocess
from os import name
from pathlib import Path


owner = Path(__file__).parent
repo = next(path for path in owner.parents if (path / "✏️s").is_dir())
source = next((repo / "✏️s" / "🔌️plugins" / "🏛️architect").glob("**/📚️check-results/🦀️.rs"))
fixture = source.parent.parent / "🧪️tests" / "🔬️tests-check-results" / "manifest.json"
cases = json.loads(fixture.read_text())
body = source.read_text().split("/// 🔎️ One borrowed segment intersection", 1)[1]
actual = "/// 🔎️ One borrowed segment intersection" + body.split("fn object", 1)[0]
support = """
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckResultSegment { ordinal: u64, source_ordinal: u64, start: u64, count: u64, source_offset: u64 }
pub struct CheckResultManifest { total: u64, segments: Vec<CheckResultSegment> }
fn answer(manifest: CheckResultManifest, start: u64, limit: u32) -> Vec<(u64, u64, u64, u64, u32)> {
    manifest.slices(start, limit).map(|slice| (slice.segment.ordinal, slice.segment.source_ordinal, slice.start, slice.source_offset, slice.count)).collect()
}
"""
reader_file = source.parent / "🩺️diagnostics" / "🦀️.rs"
reader_text = reader_file.read_text()
reader_start = "/// 📥️ Incrementally reads and checks a source"
reader = reader_start + reader_text.split(reader_start, 1)[1]
helper_start = "/// 📏️ Bounds each chunk"
helpers = helper_start + reader_text.split(helper_start, 1)[1].split("fn severity_byte", 1)[0]
diagnostics = json.loads((fixture.parent / "diagnostics.json").read_text())
reader_support = """
#[derive(PartialEq)]
struct Owner { artifact_id: String, result_id: String }
#[derive(PartialEq)]
enum CheckResultSourceKind { Literal }
enum CheckResultTarget { Diagnostic, Other }
mod semio_ui_locale { #[derive(Clone, Copy)] pub enum Locale { En, De } }
struct Root { size: u64 }
struct Source { ordinal: u64, owner: Owner, kind: CheckResultSourceKind, input_count: u64, extent: u64, blobs: Vec<Root> }
pub struct CheckResultManifest { owner: Owner, locale: semio_ui_locale::Locale, target: CheckResultTarget, sources: Vec<Source> }
pub enum DiagnosticSeverity { Info, Warning, Error }
pub struct EntityId(String);
pub struct ProgramDiagnostic { severity: DiagnosticSeverity, code: String, message: String, entity_id: Option<EntityId>, register: Option<String> }
fn manifest(bytes: &[u8]) -> CheckResultManifest {
    let owner = || Owner { artifact_id: "program-1".into(), result_id: "result-1".into() };
    CheckResultManifest { owner: owner(), locale: semio_ui_locale::Locale::De, target: CheckResultTarget::Diagnostic, sources: vec![
        Source { ordinal: 0, owner: owner(), kind: CheckResultSourceKind::Literal, input_count: 3, extent: 3, blobs: vec![Root { size: bytes.len() as u64 }] }
    ] }
}
fn run(bytes: &[u8], start: u64, count: u32, chunk: usize, prefix: usize, codes: &[&str]) {
    let source = manifest(bytes);
    let limits = DiagnosticSourceLimits { maximum_chunk_bytes: chunk, maximum_field_bytes: 3 << 20, maximum_source_bytes: 4 << 20, maximum_blobs: 1 };
    let mut reader = DiagnosticSourceReader::for_window(&source, 0, start, count, limits).unwrap();
    let mut at = 0;
    let mut got = Vec::new();
    while !reader.window_complete() {
        let (used, record) = reader.feed(&bytes[at..(at + chunk).min(bytes.len())]).unwrap();
        assert!(used != 0 || record.is_some());
        assert!(reader.text.capacity() <= 128);
        at += used;
        if let Some(record) = record { got.push(record.code); }
    }
    assert_eq!(at, prefix);
    assert_eq!(got, codes);
    assert_eq!(reader.finish().is_ok(), at == bytes.len());
}
"""
raw = bytes.fromhex(diagnostics["hex"])
literal_tests = ["pub fn verify() {", f"let bytes = [{','.join(map(str, raw))}];"]
for vector in diagnostics["windows"]:
    codes = ",".join(json.dumps(code) for code in vector["codes"])
    for chunk in diagnostics["chunkSizes"]:
        literal_tests.append(f'run(&bytes,{vector["start"]},{vector["count"]},{chunk},{vector["prefixBytes"]},&[{codes}]);')
header_owner_total = sum(len(diagnostics["model"]["owner"][key].encode()) for key in ["artifactId", "resultId"])
code_length = len(diagnostics["model"]["records"][0]["code"].encode())
message_size_at = 21 + 16 + header_owner_total + 1 + 8 + code_length
original_message_bytes = len(diagnostics["model"]["records"][0]["message"].encode())
selected_prefix = diagnostics["windows"][1]["prefixBytes"]
malformed = next(case for case in diagnostics["malformed"] if case["id"] == "invalid-utf8")
literal_tests.append(f"""
let large = 2usize << 20;
let mut widened = bytes[..{message_size_at}].to_vec();
widened.extend_from_slice(&(large as u64).to_le_bytes());
widened.extend(std::iter::repeat_n(b'x', large));
widened.extend_from_slice(&bytes[{message_size_at + 8 + original_message_bytes}..]);
run(&widened, 1, 1, 4096, {selected_prefix - original_message_bytes} + large, &["meta.empty_title"]);
let mut malformed = bytes;
malformed[{malformed["offset"]}] = {malformed["byte"]};
let source = manifest(&malformed);
let limits = DiagnosticSourceLimits {{ maximum_chunk_bytes: 256, maximum_field_bytes: 1024, maximum_source_bytes: 1024, maximum_blobs: 1 }};
let mut reader = DiagnosticSourceReader::for_window(&source, 0, 1, 1, limits).unwrap();
assert!(reader.feed(&malformed).is_err());
assert!(DiagnosticSourceReader::for_window(&source, 0, 3, 1, limits).is_err());
println!("Native literal windows passed 15 chunk/ordinal vectors, malformed skipped UTF-8 and a 2 MiB skipped field");
}}
""")
literal = "\nmod literal {\n" + reader_support + helpers + reader + "\n".join(literal_tests) + "\n}\n"
tests = ["fn main() {", "literal::verify();"]
fields = {"ordinal": "ordinal", "sourceOrdinal": "source_ordinal", "start": "start", "count": "count", "sourceOffset": "source_offset"}
for case in cases["windows"]:
    manifest = json.loads(json.dumps(cases["bases"][case["base"]]))
    for patch in case["patch"]:
        _, *keys = patch["path"].split("/")
        current = manifest
        for key in keys[:-1]:
            current = current[int(key)] if isinstance(current, list) else current[key]
        current[keys[-1]] = patch["value"]
    rows = ["CheckResultSegment{" + ",".join(f"{rust}:{seg[key]}" for key, rust in fields.items()) + "}" for seg in manifest["segments"]]
    request = case["request"]
    expected = ["(" + ",".join(map(str, values)) + ")" for values in case["slices"]]
    tests.append(f'assert_eq!(answer(CheckResultManifest{{total:{manifest["total"]},segments:vec![{",".join(rows)}]}},{request["start"]},{request["limit"]}),vec![{",".join(expected)}]);')
tests.append("""
let total = 50_000;
let segments = (0..total).map(|n| CheckResultSegment { ordinal: n, source_ordinal: 0, start: n, count: 1, source_offset: n }).collect();
assert_eq!(answer(CheckResultManifest { total, segments }, total - 2, 1), vec![(total - 2, 0, total - 2, total - 2, 1)]);
println!("Native seek passed {} window vectors and the 50,000-segment tail", """ + str(len(cases["windows"])) + """);
}
""")
run = owner / "🗑️generated" / "check-window-native"
run.mkdir(parents=True, exist_ok=True)
binary = run / ("verify.exe" if name == "nt" else "verify")
try:
    subprocess.run(["rustc", "--edition=2021", "-o", str(binary), "-"], input=support + actual + literal + "\n".join(tests), text=True, check=True)
    subprocess.run([str(binary)], check=True)
finally:
    binary.unlink(missing_ok=True)
    run.rmdir()
