from pathlib import Path
import shutil
import subprocess
import sys
import tarfile


def main():
    """🧪️ Compares the current resumed TSV parser to the previous parser over every short input."""
    clipboard, generated = map(Path, sys.argv[1:])
    with tarfile.open(generated / "xlsx-coordinator-second-wave.tar.gz") as archive:
        old = archive.extractfile(str(clipboard)).read().decode()
    live = clipboard.read_text()
    old = old[old.index("pub fn parse_tab_separated("):old.index("\nfn project_clipboard_selection")].replace("pub fn parse_tab_separated(", "fn tracked_parse(")
    live = live[live.index("#[derive(Clone, Copy, PartialEq, Eq"):live.index("\nfn project_clipboard_selection")]
    live = live.replace(", semio_framework_value::RetireOwned", "").replace("#[derive(semio_framework_value::RetireOwned)]\n", "")
    harness = r'''
const MAX_CELLS: usize = 16_384;
type ClipboardError = String;
fn invalid(message: impl std::fmt::Display) -> ClipboardError { message.to_string() }
''' + old + live + r'''
fn compare(s: &str) {
    let expected = tracked_parse(s);
    assert_eq!(parse_tab_separated(s), expected, "{s:?}");
    for grant in 1..=4 {
        let mut cursor = TabSeparatedCursor::new(s);
        let got = loop {
            let at = cursor.position();
            let step = cursor.step(grant);
            assert!(cursor.position() - at <= grant);
            match step {
                Ok(true) => break Ok(cursor.into_rows().unwrap()),
                Ok(false) => assert!(cursor.position() > at),
                Err(error) => break Err(error),
            }
        };
        assert_eq!(got, expected, "{s:?} with grant {grant}");
    }
}
fn visit(s: &mut String, remaining: usize, count: &mut usize) {
    compare(s);
    *count += 1;
    if remaining == 0 { return; }
    for ch in ['A', '"', '\t', '\r', '\n', 'é', '四'] {
        let at = s.len();
        s.push(ch);
        visit(s, remaining - 1, count);
        s.truncate(at);
    }
}
fn main() {
    let original = String::from("a\tb");
    let other = original.clone();
    let mut cursor = TabSeparatedState::new(&original);
    assert!(!cursor.step(&original, 1).unwrap());
    assert!(cursor.step(&other, 2).is_err());
    assert!(cursor.step(&original, 2).unwrap());
    assert_eq!(cursor.into_rows().unwrap(), vec![vec!["a", "b"]]);
    let mut count = 0;
    visit(&mut String::new(), 6, &mut count);
    compare(&"x\t".repeat(16_383));
    compare(&"x\t".repeat(16_384));
    println!("{count} parser inputs match on every 1–4 byte step size");
}
'''
    rust = generated / "clipboard-cursor-parity.rs"
    binary = generated / "clipboard-cursor-parity"
    rust.write_text(harness)
    subprocess.run([shutil.which("rustc"), "--edition=2021", "-O", str(rust), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)


if __name__ == "__main__":
    main()
