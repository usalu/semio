from pathlib import Path
import json
import subprocess
import tempfile

root = Path.cwd()
folder = root / "🧰️framework/🔨️modules/🎒️pack/🔤️json/🧮️parser-and-grammar-cursor/🎟️work"
fixture = json.loads((folder / "🧵️string-runs.json").read_text())["turnSlice"]
source = (folder.parent / "🦀️.rs").read_text()
start = source.index("    fn bulk_run<")
end = source.index("\n    }", start) + len("\n    }")
function = source[start:end]
assert "maximum_bulk_bytes" in function
shim = """
extern crate self as semio_framework_value;
pub mod retained_clone { pub const RETAINED_CLONE_BULK_PAGE_BYTES: usize = 65536; }
const KEY_SEARCH: usize = 3;
#[derive(Clone, Copy)]
struct RetainedCloneGrant { maximum_items: usize, maximum_depth: usize, maximum_copy_bytes: usize }
trait JsonReadSource { fn byte_len(&self) -> usize; fn byte_at(&self, at: usize) -> Option<u8>; }
impl JsonReadSource for [u8] {
    fn byte_len(&self) -> usize { self.len() }
    fn byte_at(&self, at: usize) -> Option<u8> { self.get(at).copied() }
}
fn ordinary_string_byte(byte: u8) -> bool { (32..127).contains(&byte) && byte != b'"' && byte != b'\\\\' }
struct StringCursor { writing: bool, admitted: bool, pending_index: usize, pending_width: usize,
    pending_scalar: u32, position: usize, bytes: usize, output: Vec<u8> }
#[derive(Clone, Copy)]
struct Number { position: usize }
impl Number {
    fn step<S: JsonReadSource + ?Sized>(&mut self, _: &S) -> Result<Option<()>, ()> { unreachable!() }
}
enum JsonLexeme { String(StringCursor), #[allow(dead_code)] Number(Number) }
struct Frame { state: usize }
struct Parser { frames: Vec<Frame>, complete: bool, obsolete: Option<()>, pending: Option<()>,
    result: Option<()>, validated_position: usize, position: usize, maximum_bulk_bytes: usize, lexeme: Option<JsonLexeme> }
"""
tests = """
fn main() {
    let source = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let budget: usize = std::env::args().nth(2).unwrap().parse().unwrap();
    let mut parser = Parser { frames: Vec::new(), complete: false, obsolete: None, pending: None,
        result: None, validated_position: 0, position: 0, maximum_bulk_bytes: budget, lexeme: None };
    let grant = RetainedCloneGrant { maximum_items: 1024, maximum_depth: 64, maximum_copy_bytes: 4096 };
    let mut validated_turns = 0;
    while parser.validated_position < source.len() {
        let start = parser.validated_position;
        let (current, copied, work) = parser.bulk_run(source.as_slice(), 1024, grant);
        assert!(current > 0 && current <= budget);
        assert_eq!(copied, 0);
        assert_eq!(work, 1);
        assert_eq!(parser.validated_position - start, current);
        validated_turns += 1;
    }
    parser.position = 1;
    parser.lexeme = Some(JsonLexeme::String(StringCursor { writing: false, admitted: false, pending_index: 0, pending_width: 0,
        pending_scalar: 0, position: 1, bytes: 0, output: Vec::new() }));
    let mut measured_turns = 0;
    while parser.position < source.len() - 1 {
        let (current, copied, _) = parser.bulk_run(source.as_slice(), 1024, grant);
        assert!(current > 0 && current <= budget);
        assert_eq!(copied, 0);
        measured_turns += 1;
    }
    let Some(JsonLexeme::String(string)) = parser.lexeme.as_mut() else { unreachable!() };
    string.writing = true;
    string.admitted = true;
    let mut copied_turns = 0;
    loop {
        let Some(JsonLexeme::String(string)) = parser.lexeme.as_ref() else { unreachable!() };
        if string.output.len() == string.bytes { break; }
        let (current, copied, _) = parser.bulk_run(source.as_slice(), 1024, grant);
        assert!(current > 0 && current <= budget);
        assert_eq!(current, copied);
        copied_turns += 1;
    }
    let Some(JsonLexeme::String(string)) = parser.lexeme else { unreachable!() };
    println!("{validated_turns},{measured_turns},{copied_turns}");
    println!("{}", String::from_utf8(string.output).unwrap());
}
"""
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as directory:
    path = Path(directory)
    (path / "budget.rs").write_text(shim + "impl Parser {\n" + function + "\n}\n" + tests)
    text = json.dumps(fixture["sample"] * fixture["repeat"], ensure_ascii=False)
    (path / "fixture.json").write_text(text)
    binary = path / "budget"
    subprocess.run(["rustc", "--edition=2024", str(path / "budget.rs"), "-o", str(binary)], check=True)
    stats, value = subprocess.check_output([str(binary), str(path / "fixture.json"), str(fixture["maximumBytes"])], text=True).splitlines()
    assert value == json.loads(text)
    assert all(int(turns) > 1 for turns in stats.split(","))
    print(f"Actual Rust JSON bulk runs matched Python across validated, measured and copied turns ({stats}).")
