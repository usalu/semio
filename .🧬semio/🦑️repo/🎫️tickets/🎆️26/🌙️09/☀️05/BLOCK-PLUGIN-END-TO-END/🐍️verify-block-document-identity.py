from pathlib import Path
import json
import struct
import subprocess
import tempfile

root = Path.cwd()
model = root / "✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs"
fixture = root / "✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/🗜️document-zip.json"
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
cases = json.loads(fixture.read_text())
source = model.read_text()
model_start = source.index("impl Block3dSnapshot {\n    /// 🔬️")
model_end = source.index("impl Default for Block3dSnapshot", model_start)
definitions = """
#[derive(Clone, Default)]
struct Block3dSnapshot {
    schema: String, object_kind: String, representations: Vec<String>, catalog: String,
    vortex_kind_extra: Vec<String>, vortices: Vec<Block3dVortexTemplate>, compatibility: Vec<String>,
    attributes: Vec<String>, authors: Vec<String>, camera3d: Camera, meta: String,
}
#[derive(Clone, Default)]
struct Block3dVortexTemplate {
    id: String, vortex_kind: String, position: [f64; 3], direction: [f64; 3],
    radius: f64, label: Option<String>,
}
#[derive(Clone, Default)]
struct Camera { position: [f64; 3], target: [f64; 3], zoom: f64 }
fn set(snapshot: &mut Block3dSnapshot, field: usize, value: f64) {
    match field {
        0..=2 => snapshot.camera3d.position[field] = value,
        3..=5 => snapshot.camera3d.target[field - 3] = value,
        6 => snapshot.camera3d.zoom = value,
        7..=9 => snapshot.vortices[0].position[field - 7] = value,
        10..=12 => snapshot.vortices[0].direction[field - 10] = value,
        13 => snapshot.vortices[0].radius = value,
        _ => unreachable!(),
    }
}
fn main() {
    let source = Block3dSnapshot { vortices: vec![Block3dVortexTemplate::default()], ..Default::default() };
    let args: Vec<_> = std::env::args().skip(1).map(|w| f64::from_bits(u64::from_str_radix(&w, 16).unwrap())).collect();
    for pair in args.chunks_exact(2) {
        for field in 0..14 {
            let (mut left, mut right) = (source.clone(), source.clone());
            set(&mut left, field, pair[0]);
            set(&mut right, field, pair[1]);
            println!("{}", left.same_document(&right));
        }
    }
    let mut different = source.clone();
    different.vortices[0].label = Some("different".into());
    assert!(!source.same_document(&different));
    different.vortices.clear();
    assert!(!source.same_document(&different));
    different = source.clone();
    different.catalog = "different".into();
    assert!(!source.same_document(&different));
}
"""
with tempfile.TemporaryDirectory(dir=generated) as directory:
    path = Path(directory)
    (path / "identity.rs").write_text(definitions + source[model_start:model_end])
    binary = path / "identity"
    subprocess.run(["rustc", "--edition=2024", str(path / "identity.rs"), "-o", str(binary)], check=True)
    words = [case[key] for case in cases["exactSnapshotCases"] for key in ["word", "other"]]
    result = iter(subprocess.check_output([str(binary), *words], text=True).splitlines())
    for case in cases["exactSnapshotCases"]:
        pairs = [struct.unpack(">d", bytes.fromhex(case[key]))[0] for key in ["word", "other"]]
        expected = struct.pack(">d", pairs[0]) == struct.pack(">d", pairs[1])
        assert expected == case["equal"], case["id"]
        assert [next(result) for _ in range(14)] == [str(expected).lower()] * 14, case["id"]
    assert next(result, None) is None

def unique_members(rows):
    value = {}
    for key, entry in rows:
        if key in value:
            raise ValueError(f"duplicate JSON member: {key}")
        value[key] = entry
    return value

def enforce_depth(document):
    stack = [(document, 0)]
    while stack:
        entry, depth = stack.pop()
        if depth > 128:
            raise ValueError("depth limit")
        if isinstance(entry, dict):
            stack.extend((child, depth + 1) for child in entry.values())
        if isinstance(entry, list):
            stack.extend((child, depth + 1) for child in entry)

for case in cases["jsonDocumentCases"]:
    depth = case["extraDepth"]
    nested = '"unknown":' + '[' * depth + 'null' + ']' * depth + ',' if depth else ''
    text = "{" + case["prefix"] + nested + '"schema":"block.3d"}' + case["suffix"]
    try:
        enforce_depth(json.loads(text, object_pairs_hook=unique_members))
    except ValueError:
        assert not case["accepted"], case["id"]
    else:
        assert case["accepted"], case["id"]
print("Actual Rust document identity matched Python binary64 words in 70 geometry checks. Python verified all four JSON policy fixtures.")

transport = model.parent / "🔢️transport/🦀️.rs"
runtime = """
extern crate self as semio_framework_value;
#[derive(Clone, Debug)]
pub enum Number { UInt(u64), Float(f64) }
#[derive(Clone, Debug)]
pub enum DslValue { Object(Vec<(String, Self)>), Array(Vec<Self>), Number(Number), String(String) }
impl DslValue { pub fn float(value: f64) -> Self { Self::Number(Number::Float(value)) } }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueRefusalKind { InvalidValue, Canceled }
#[derive(Clone, Debug)]
pub struct ValueError { kind: ValueRefusalKind }
impl ValueError { pub fn new(kind: ValueRefusalKind, _: impl Into<String>) -> Self { Self { kind } } }

fn word(bits: &str) -> DslValue { DslValue::Object(vec![("bits".into(), DslValue::String(bits.into()))]) }
fn source(bits: &str) -> DslValue {
    DslValue::Object(vec![
        ("vortices".into(), DslValue::Array(vec![DslValue::Object(vec![("radius".into(), word(bits))])])),
        ("camera3d".into(), DslValue::Object(vec![("zoom".into(), word(bits))])),
    ])
}
fn scalar<'a>(input: &'a DslValue, name: &str) -> &'a DslValue {
    let DslValue::Object(entries) = input else { panic!("object") };
    &entries.iter().find(|(key, _)| key == name).unwrap().1
}
fn radius(input: &DslValue) -> &DslValue {
    let DslValue::Array(vortices) = scalar(input, "vortices") else { panic!("vortex array") };
    scalar(&vortices[0], "radius")
}
fn main() {
    for bits in std::env::args().skip(1) {
        let mut provisional = source(&bits);
        let mut calls = 0;
        let error = geometry::convert_checked(&mut provisional, true, &mut || {
            calls += 1;
            if calls == 3 { Err(ValueError { kind: ValueRefusalKind::Canceled }) } else { Ok(()) }
        }).unwrap_err();
        assert_eq!(error.kind, ValueRefusalKind::Canceled);
        assert!(matches!(radius(&provisional), DslValue::Number(Number::Float(_))));
        assert!(matches!(scalar(scalar(&provisional, "camera3d"), "zoom"), DslValue::Object(_)));
        let mut complete = source(&bits);
        geometry::convert(&mut complete, true).unwrap();
        let DslValue::Number(Number::Float(word)) = radius(&complete) else { panic!("binary64 word") };
        println!("{:016x}", word.to_bits());
    }
}
"""
with tempfile.TemporaryDirectory(dir=generated) as directory:
    path = Path(directory)
    source = f"#[path = {json.dumps(str(transport), ensure_ascii=False)}] mod geometry;\n" + runtime
    (path / "geometry.rs").write_text(source)
    binary = path / "geometry"
    subprocess.run(["rustc", "--edition=2024", str(path / "geometry.rs"), "-o", str(binary)], check=True)
    words = list(dict.fromkeys(words))
    result = subprocess.check_output([str(binary), *words], text=True).splitlines()
    python_words = [struct.pack(">d", struct.unpack(">d", bytes.fromhex(word))[0]).hex() for word in words]
    assert result == python_words
print("Actual Rust binary64 transport preserved independent IEEE words and stopped between geometry scalars on cancellation.")
