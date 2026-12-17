"""🧪 Compare the incremental lexical candidate against the actual pinned translator."""
from pathlib import Path
import hashlib
import subprocess

ticket = Path(__file__).parent
generated = ticket / "🗑️generated" / "formula-lexical-law"
generated.mkdir(parents=True, exist_ok=True)
root = Path("/Users/ueli/.lv/o/3f08/st-agent-fe948b/✏️s")
original = next(p for p in root.rglob("🦀️.rs") if "📕️xlsx" in str(p) and "📋️shared-formula" in str(p))
original_bytes = original.read_bytes()
original_copy = generated / "original.rs"
original_copy.write_bytes(original_bytes + b"""
pub fn exposed_reference(chars: &[char], at: usize, row: i64, col: i64) -> Option<(String, usize)> {
    reference_at(chars, at, row, col)
}
""")
candidate = (ticket / "formula-lexical-candidate.rs").resolve()
reference = (ticket / "formula-reference-candidate.rs").resolve()
semantic = (ticket / "formula-reference-semantic.rs").resolve()
harness = generated / "law.rs"
source = r"""
extern crate self as semio_s_artifact_stdio_xlsx_base_vocabulary;
pub const XLSX_MAX_ROW: u32 = 1_048_576;
pub const XLSX_MAX_COLUMN: u32 = 16_383;
pub fn column_index(letters: &str) -> Option<u32> {
    if letters.is_empty() || !letters.chars().all(|c| c.is_ascii_alphabetic()) { return None; }
    let mut idx = 0u32;
    for c in letters.chars() { idx = idx.checked_mul(26)?.checked_add(c.to_ascii_uppercase() as u32 - 'A' as u32 + 1)?; }
    Some(idx - 1)
}
pub fn column_letter(mut index: u32) -> String {
    let mut letters = [0u8; 7]; let mut next = letters.len();
    loop { next -= 1; letters[next] = b'A' + (index % 26) as u8; if index < 26 { break; } index = index / 26 - 1; }
    std::str::from_utf8(&letters[next..]).unwrap().to_owned()
}
#[path = "__ORIGINAL__"] mod original;
#[path = "__CANDIDATE__"] mod candidate;
#[path = "__REFERENCE__"] mod reference;
#[path = "__SEMANTIC__"] mod semantic;
fn candidate_end(source: &str, start: usize) -> Option<usize> {
    let mut cursor = reference::ReferenceCursor::new(start);
    for _ in 0..source.len() * 4 + 16 {
        match cursor.step(source).expect("reference state") {
            reference::RefResult::Pending => {},
            reference::RefResult::Reject => return None,
            reference::RefResult::Match { end } => return Some(end),
            reference::RefResult::QualifierRequired { colon, end } => {
                let mut q = reference::QualifierCursor::new(colon).unwrap();
                for _ in 0..source.len() * 4 + 16 { if let Some(value) = q.step(source).expect("qualifier state") { return if value { None } else { Some(end) }; } }
                panic!("qualifier did not terminate");
            }
        }
    }
    panic!("candidate did not terminate")
}
fn translated_token(source: &str, start: usize, end: usize, row: i64, col: i64) -> String {
    let mut cursor = semantic::ReferenceSemantic::new(start, end, row, col);
    for _ in 0..source.len() * 2 + 64 {
        let before = cursor.progress();
        let result = cursor.step(source);
        let after = cursor.progress();
        assert!(after.0 >= before.0 && after.0 - before.0 <= 1);
        assert!(after.1 >= before.1 && after.1 - before.1 <= 1);
        match result {
            semantic::SemanticStep::Pending => {},
            semantic::SemanticStep::Ready(token) => {
                let mut out = String::new();
                for i in 0..token.len() { out.push(char::from(token.byte(i).unwrap())); }
                assert_eq!(token.byte(token.len()), None);
                return out;
            },
            semantic::SemanticStep::Invalid => panic!("semantic invalid: {}", &source[start..end]),
        }
    }
    panic!("semantic did not terminate")
}
fn incremental(source: &str, row: i64, col: i64) -> String {
    let mut cursor = candidate::FormulaLexCursor::default();
    let mut out = String::new();
    let chars: Vec<char> = source.chars().collect();
    for _ in 0..source.len() * 3 + 16 {
        match cursor.next(source).expect("valid candidate state") {
            candidate::LexEvent::End => return out,
            candidate::LexEvent::Copy { start, end } => out.push_str(&source[start..end]),
            candidate::LexEvent::Candidate { start } => {
                let at = source[..start].chars().count();
                let expected = original::exposed_reference(&chars, at, row, col);
                let actual = candidate_end(source, start);
                assert_eq!(actual, expected.as_ref().map(|(_, end)| chars[..*end].iter().map(|c| c.len_utf8()).sum::<usize>()));
                if let Some(end) = actual {
                    assert!(cursor.accept_candidate(source, end));
                    let text = translated_token(source, start, end, row, col);
                    assert_eq!(text, expected.unwrap().0);
                    out.push_str(&text);
                } else { assert!(cursor.reject_candidate(source)); }
            }
        }
    }
    panic!("candidate failed to advance")
}
#[test]
fn lexical_boundaries_match_original_translator() {
    let expressions = [
      "A1+$B$1", "a1+$B$1", "$A1+A$1+$A$1", "A1:B2+1:5+A:C",
      "SUM(A1, A10)+named_A1", "\"A1\"\"B2\"&A1", "'O''Brien'!A1+Ünicode1",
      "[book.xlsx]Sheet1!A1+Table1[[#This Row],[A1]]", "foo.bar+A1_2",
      "A1+#REF!+$", "A1+\"unterminated", "[a['']b]+A1",
    ];
    assert_eq!(incremental("A1+$B$1", 2, 1), "B3+$B$1");
    for expression in expressions {
      for (row, col) in [(0,0),(2,1),(-1,-1),(1048576,16384)] {
        assert_eq!(incremental(expression,row,col), original::translate_formula(expression,row,col), "{expression:?} {row} {col}");
      }
    }
}
#[test]
fn incremental_reference_spans_match_production_on_common_candidates() {
    let cases = ["A1","$A$1","a1","XFE2","A1048577","1e3","LOG10(","NAME","A:B","$A:$B","1:3","$1:$2","A:B1","A:B$+","A:B$9","A1_foo","A1!","$","99","1:ABC","A$1","A$","A1+","Ü","1:3!","A1:B2","A1:Sheet!","A1:Sheet","A1:[book]Sheet!","A1:[book]Sheet:End!","A1:[book]!","A1:'Sheet'!","A1:'unterminated"];
    for input in cases {
        let chars: Vec<char> = input.chars().collect();
        let actual = original::exposed_reference(&chars, 0, 0, 0).map(|(_, end)| chars[..end].iter().map(|c| c.len_utf8()).sum::<usize>());
        let mut cursor = reference::ReferenceCursor::new(0);
        let mut result = None;
        for _ in 0..input.len() * 4 + 16 {
            match cursor.step(input).expect("reference state") {
                reference::RefResult::Pending => {},
                reference::RefResult::Reject => { result = Some(None); break; },
                reference::RefResult::Match { end } => { result = Some(Some(end)); break; },
                reference::RefResult::QualifierRequired { colon, end } => {
                    let mut q = reference::QualifierCursor::new(colon).unwrap();
                    for _ in 0..input.len() * 4 + 16 { if let Some(value) = q.step(input).expect("qualifier state") { result = Some(if value { None } else { Some(end) }); break; } }
                    break;
                },
            }
        }
        assert_eq!(result.expect("bounded termination"), actual, "{input}");
    }
}
#[test]
fn candidate_spans_match_small_exhaustive_alphabet() {
    let alphabet = ['A','1','$',':','!','_','[',']','\'','+'];
    for n in 0..10_000 {
        let mut x = n; let mut input = String::new();
        for _ in 0..4 { input.push(alphabet[x % 10]); x /= 10; }
        let chars: Vec<char> = input.chars().collect();
        let expected = original::exposed_reference(&chars, 0, 0, 0);
        assert_eq!(candidate_end(&input, 0), expected.as_ref().map(|(_, end)| *end), "{input}");
        if let Some((text, end)) = expected { assert_eq!(translated_token(&input, 0, end, 0, 0), text, "{input}"); }
    }
}
#[test]
fn translated_tokens_match_production_on_reference_cases() {
    let cases = ["A1","$A$1","a1","XFE2","A1048577","A:B","$A:$B","1:3","$1:$2","A$1","$A1","A00001","ZZZZ123","A999999999999999999999999999999999"];
    for input in cases {
        let chars: Vec<char> = input.chars().collect();
        for (row,col) in [(0,0),(2,1),(-1,-1),(i64::MAX,i64::MIN)] {
            let (expected,end) = original::exposed_reference(&chars,0,row,col).unwrap();
            assert_eq!(end,input.len());
            assert_eq!(translated_token(input,0,end,row,col),expected,"{input} {row} {col}");
        }
    }
}
#[test]
fn candidate_cannot_advance_without_a_decision() {
    let mut c = candidate::FormulaLexCursor::default();
    assert_eq!(c.next("A1"), Some(candidate::LexEvent::Candidate { start: 0 }));
    let state = c.state(); assert_eq!(c.next("A1"), None); assert_eq!(c.state(), state);
    assert!(!c.accept_candidate("A1", 0)); assert_eq!(c.state(), state);
}
"""
harness.write_text(source.replace("__ORIGINAL__", str(original_copy.resolve())).replace("__CANDIDATE__", str(candidate)).replace("__REFERENCE__", str(reference)).replace("__SEMANTIC__", str(semantic)))
print("original-sha256", hashlib.sha256(original_bytes).hexdigest(), flush=True)
print("candidate-sha256", hashlib.sha256(candidate.read_bytes()).hexdigest(), flush=True)
binary = generated / "law"
rustc = next((Path.home() / ".rustup/toolchains").glob("nightly-2026-07-20-*")) / "bin" / "rustc"
subprocess.run([str(rustc), "--edition=2021", "--test", str(harness), "-o", str(binary)], check=True)
subprocess.run(["repo", "tools", "exec", "--light", "python3", "--", "-c", "import subprocess,sys;sys.exit(subprocess.run([sys.argv[1]]).returncode)", str(binary)], check=True)
