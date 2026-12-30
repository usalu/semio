from pathlib import Path
import subprocess
root = Path.cwd()
source = root / '✏️s/🔌️plugins/📑️tender/🗿️artifacts/tendering/pdf_source.rs'
output = Path(__file__).parent / '🗑️generated/tender-hex-probe'
wrapper = r'''#![allow(dead_code)]
#[derive(Debug, PartialEq)] pub struct Tender;
impl Tender { pub fn decode(_: &[u8]) -> Result<Self, &'static str> { Ok(Self) } }
mod layout { pub fn read_layout_revision_checked(_: &[u8], _: &crate::Tender, _: &mut dyn FnMut() -> Result<(), String>) -> Result<Option<crate::Tender>, String> { Ok(None) } }
#[path = "PATH"] mod pdf_source;
fn main() {
    use pdf_source::{PdfOriginalHexError as Error, PdfOriginalHexState as State};
    let source = String::from("002541bcff");
    let mut state = State::new(&source).unwrap();
    for _ in 0..source.len()-1 { let turn = state.advance(&source, 1); assert_eq!(turn.work, 1); assert_eq!(turn.result, Ok(false)); }
    let turn = state.advance(&source, 1); assert_eq!(turn.work, 1); assert_eq!(turn.result, Ok(true));
    let changed = String::from("002541bcff"); assert_eq!(state.advance(&changed, 0).result, Err(Error::SourceChanged));
    let invalid = "00zz"; let mut state = State::new(invalid).unwrap(); let turn = state.advance(invalid, 10); assert_eq!(turn.work, 3); assert_eq!(turn.result, Err(Error::Invalid));
    assert!(matches!(State::new("a"), Err(Error::Invalid)));
    let mut cancelled = State::new(&source).unwrap(); cancelled.cancel(); assert_eq!(cancelled.advance(&source, 1).result, Err(Error::Cancelled));
}
'''.replace('PATH', str(source))
subprocess.run(['rustc','--edition=2021','--crate-name','tender_hex_probe','-o',str(output),'-'], input=wrapper, text=True, check=True)
try: subprocess.run([str(output)],check=True)
finally: output.unlink(missing_ok=True)
