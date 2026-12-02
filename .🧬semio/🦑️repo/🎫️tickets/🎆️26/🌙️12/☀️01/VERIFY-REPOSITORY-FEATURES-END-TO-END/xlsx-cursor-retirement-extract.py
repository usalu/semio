"""🧪 Compile the real cursor retirement methods with instrumented storage shims."""
from pathlib import Path
import os
import subprocess

root = Path(__file__).resolve().parents[7]
source = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/🦀️.rs"
text = source.read_text(encoding="utf-8")
start = text.index("    pub fn release_storage(&mut self, granted_bytes: usize)")
end = text.index("    /// ⏭️ Advances by at most the granted work", start)
methods = text[start:end]
shim = r'''
#![allow(dead_code)]
#[derive(Default)] struct Output { buffer: Vec<u8> }
impl Output {
    fn next_release_bytes(&self) -> usize { self.buffer.capacity() }
    fn release_next(&mut self) -> usize { let n = self.buffer.capacity(); self.buffer = Vec::new(); n }
}
fn storage_bytes<T>(v: &Vec<T>) -> usize { v.capacity() * std::mem::size_of::<T>() }
#[derive(Default)] struct WorksheetAddressCursor {
    workbook: Vec<u8>, worksheet: Vec<u8>, shared_strings: Vec<u8>, frames: Vec<u16>, output: Output, closing: bool,
}
impl WorksheetAddressCursor {
'''
test = r'''
}
#[test] fn exact_release_order_and_denied_grants() {
    let mut c = WorksheetAddressCursor { workbook: Vec::with_capacity(2), worksheet: Vec::with_capacity(3), shared_strings: Vec::with_capacity(4), frames: Vec::with_capacity(5), output: Output { buffer: Vec::with_capacity(6) }, closing: false };
    for expected in [2, 3, 4, 10, 6] {
        assert_eq!(c.next_release_bytes(), expected);
        assert_eq!(c.release_storage(expected - 1), 0);
        assert!(c.closing);
        assert_eq!(c.next_release_bytes(), expected);
        assert_eq!(c.release_storage(expected), expected);
    }
    assert_eq!(c.next_release_bytes(), 0);
    assert_eq!(c.release_storage(100), 0);
}
'''
generated = Path(__file__).resolve().parent / "🗑️generated"
generated.mkdir(exist_ok=True)
rust = generated / "xlsx-cursor-retirement.rs"
binary = generated / ("xlsx-cursor-retirement.exe" if os.name == "nt" else "xlsx-cursor-retirement")
rust.write_text(shim + methods + test, encoding="utf-8")
subprocess.run(["rustc", "--edition=2021", "--test", str(rust), "-o", str(binary)], check=True)
subprocess.run([str(binary)], check=True)
