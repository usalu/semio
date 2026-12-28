from pathlib import Path
import os
import subprocess

ticket = Path(__file__).resolve().parent
root = next(parent for parent in ticket.parents if (parent / "🧰️framework").is_dir())
try:
    import pwd
    home = Path(pwd.getpwuid(os.getuid()).pw_dir)
except ImportError:
    home = Path.home()
rustc = next(iter(home.glob(".rustup/toolchains/nightly*/bin/rustc*")))
source = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📂️shell-doc-open/📥️native-byte-staging.rs"
text = source.read_text()
stage = text[text.index("fn stage_with("):text.index("#[cfg(test)]")]
stub = r'''
use std::cell::Cell;
const BYTE_CHUNK_BYTES: usize = 8;
fn address_text(_: &[u8; 32]) -> String { "a".repeat(64) }
#[derive(Default)] struct ByteTreeWriter { size: u64 }
struct Reference { root: [u8; 32], byte_size: u64 }
impl ByteTreeWriter {
    fn push(&mut self, bytes: &[u8], sink: &mut dyn FnMut([u8; 32], Vec<u8>)) -> Result<(), ()> { self.size += bytes.len() as u64; sink([1; 32], bytes.to_vec()); Ok(()) }
    fn finish(self, sink: &mut dyn FnMut([u8; 32], Vec<u8>)) -> Result<Reference, ()> { sink([2; 32], vec![3]); Ok(Reference { root: [2; 32], byte_size: self.size }) }
}
'''
main = r'''
fn main() {
    let bytes = vec![7; 17];
    let mut stored = Vec::new(); let mut progress = Vec::new();
    let result = stage_with(&bytes, 17, &|| false, &mut |done, total| progress.push((done, total)), &mut |_, bytes| { stored.push(bytes.to_vec()); Ok(()) }).unwrap();
    assert_eq!(stored.len(), 4); assert_eq!(progress.last(), Some(&(17, 17))); assert!(result.ends_with(":17b"));
    assert!(stage_with(&bytes, 16, &|| false, &mut |_, _| {}, &mut |_, _| Ok(())).is_err());
    let mut calls = 0;
    assert!(stage_with(&bytes, 17, &|| false, &mut |_, _| {}, &mut |_, _| { calls += 1; Err("failed".into()) }).is_err());
    assert_eq!(calls, 1);
    let checks = Cell::new(0);
    assert!(stage_with(&bytes, 17, &|| { checks.set(checks.get() + 1); checks.get() > 2 }, &mut |_, _| {}, &mut |_, _| Ok(())).is_err());
    println!("live native byte staging checks passed");
}
'''
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
src = generated / "native-byte-staging.rs"
exe = generated / ("native-byte-staging.exe" if os.name == "nt" else "native-byte-staging")
try:
    src.write_text(stub + stage + main)
    subprocess.run([str(rustc), "--edition=2024", "-o", str(exe), str(src)], check=True)
    subprocess.run([str(exe)], check=True)
finally:
    src.unlink(missing_ok=True)
    exe.unlink(missing_ok=True)
    if not any(generated.iterdir()): generated.rmdir()
