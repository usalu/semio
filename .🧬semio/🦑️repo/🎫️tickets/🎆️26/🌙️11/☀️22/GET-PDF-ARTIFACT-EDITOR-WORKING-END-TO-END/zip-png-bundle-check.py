from pathlib import Path
import json
import random
import struct
import subprocess
import sys
import tempfile
import zipfile
import zlib

ticket = Path(__file__).parent
repo = Path(sys.argv[1])
cases = json.loads((ticket / "zip-png-bundle-cases.json").read_text())
raw_zip = Path("🧰️framework/🔨️modules/🗜️deflate/🎒️zip/🦀️.rs").read_text()
zip_source = "\n".join(line for line in raw_zip.splitlines() if not line.startswith("//!"))
raw_bundle = (repo / "✏️editor/📄️document/🚚️downloads/🦀️.rs").read_text()
bundle = raw_bundle[raw_bundle.index("pub struct OutputFile"):raw_bundle.index("/// 🧳️ Copies")]

def png(size, seed):
    rng = random.Random(seed)
    rows = b"".join(b"\0" + rng.randbytes(3 * size) for _ in range(size))
    def chunk(name, body):
        return struct.pack(">I", len(body)) + name + body + struct.pack(">I", zlib.crc32(name + body))
    return (b"\x89PNG\r\n\x1a\n" +
            chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 2, 0, 0, 0)) +
            chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b""))

shim = r'''
use std::cell::{Cell, RefCell};
use std::path::Path;
type Fault = String;
fn fault(message: String) -> Fault { message }
#[derive(Clone, Debug, PartialEq, Eq)]
enum DeflateError { Unused }
thread_local! { static COMPRESSIONS: Cell<usize> = const { Cell::new(0) }; }
fn deflate(data: &[u8]) -> Vec<u8> {
    COMPRESSIONS.with(|counter| counter.set(counter.get() + 1));
    let len = u16::try_from(data.len()).unwrap();
    let mut result = vec![1];
    result.extend_from_slice(&len.to_le_bytes());
    result.extend_from_slice(&(!len).to_le_bytes());
    result.extend_from_slice(data);
    result
}
fn inflate(_: &[u8], _: usize) -> Result<Vec<u8>, DeflateError> { unreachable!() }
struct ArtifactOutputChunks { parts: RefCell<Vec<Vec<u8>>> }
impl ArtifactOutputChunks {
    const CHUNK_BYTES: usize = 4096;
    fn admit_maximum(size: usize) -> Result<usize, Fault> { Ok(size) }
    fn new(_: usize) -> Self { Self { parts: RefCell::new(Vec::new()) } }
    fn push(&self, bytes: Vec<u8>) -> Result<(), Fault> { self.parts.borrow_mut().push(bytes); Ok(()) }
    fn seal(&self) -> Result<(), Fault> { Ok(()) }
}
struct ArtifactDownloadOutput { name: String, mime: String, chunks: ArtifactOutputChunks }
impl ArtifactDownloadOutput {
    fn new(name: String, mime: &str, _: Option<String>, chunks: ArtifactOutputChunks) -> Result<Self, Fault> {
        Ok(Self { name, mime: mime.into(), chunks })
    }
}
mod zip_archive { ZIP_SOURCE }
use zip_archive::ZipWriter;
BUNDLE_SOURCE
fn main() {
    let path = std::env::args_os().nth(1).unwrap();
    let root = Path::new(&path);
    let mut bundle = OutputBundle::default();
    let file = |name: &str, mime_type| OutputFile {
        name: name.into(),
        mime_type,
        bytes: std::fs::read(root.join(name)).unwrap(),
    };
    assert!(OutputBundle::default().download("png.zip").unwrap().is_none());
    let mut one = OutputBundle::default();
    one.push(file("page-1.png", "image/png")).unwrap();
    let one = one.download("png.zip").unwrap().unwrap();
    assert_eq!((one.name.as_str(), one.mime.as_str()), ("page-1.png", "image/png"));
    assert_eq!(one.chunks.parts.into_inner().concat(), std::fs::read(root.join("page-1.png")).unwrap());
    PUSH_FILES
    let all = bundle.download("seiten.zip").unwrap().unwrap();
    assert_eq!((all.name.as_str(), all.mime.as_str()), ("seiten.zip", "application/zip"));
    let parts = all.chunks.parts.into_inner();
    assert!(parts.iter().all(|page| page.len() <= ArtifactOutputChunks::CHUNK_BYTES));
    std::fs::write(root.join("output.zip"), parts.concat()).unwrap();
    assert_eq!(COMPRESSIONS.with(Cell::get), 1);
}
'''
actions = "\n".join("bundle.push(file(" + json.dumps(row["path"], ensure_ascii=False) + ", " + json.dumps(row["kind"]) + ")).unwrap();" for row in cases)
code = shim.replace("ZIP_SOURCE", zip_source).replace("BUNDLE_SOURCE", bundle).replace("PUSH_FILES", actions)
with tempfile.TemporaryDirectory(prefix="zip-png-bundle-", dir=ticket / "🗑️generated") as directory:
    work = Path(directory)
    source = work / "zip_png.rs"
    source.write_text(code)
    for index, row in enumerate(cases):
        file = work / row["path"]
        file.parent.mkdir(parents=True, exist_ok=True)
        data = png(row["size"], index) if row["kind"] == "image/png" else b"A" * row["size"]
        file.write_bytes(data)
    executable = work / ("archive.exe" if sys.platform == "win32" else "archive")
    commands = ["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2021", "-Awarnings", str(source)]
    subprocess.run(commands + ["-o", str(executable)], check=True)
    subprocess.run([executable, str(work)], check=True)
    subprocess.run(commands + ["--target", "wasm32-wasip2", "--crate-type=lib", "--emit=metadata", "-o", str(work / "archive.rmeta")], check=True)
    with zipfile.ZipFile(work / "output.zip") as archive:
        assert archive.testzip() is None
        assert archive.namelist() == [row["path"] for row in cases]
        for row in cases:
            entry = archive.getinfo(row["path"])
            original = (work / row["path"]).read_bytes()
            assert entry.compress_type == row["mode"]
            assert archive.read(entry.filename) == original
            assert entry.CRC == zlib.crc32(original)
            if row["mode"] == 0:
                assert entry.compress_size == entry.file_size
print("Stored PNGs and a deflated text entry retained exact bytes, order, UTF-8 names and CRC in independent zipfile")
