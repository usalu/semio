from pathlib import Path
import json
import subprocess
import zipfile
from tempfile import TemporaryDirectory

root = Path.cwd()
ticket = Path(__file__).parent
fixture = json.loads((ticket / "🧫️stored-zip.json").read_text())
zip_root = root / "🧰️framework/🔨️modules/🗜️deflate/🎒️zip"
source = (zip_root / "🦀️.rs").read_text()
constants = source[source.index("const LOCAL_HEADER"):source.index("/// 🚨️ Why an archive")]
constants += source[source.index("/// 🧮️ The 256-entry"):source.index("fn get_u16")]
program = r'''
#[path = STREAM] mod stream;
#[path = BUNDLE] mod bundle;
use std::io::Write;
fn main() {
 let mut output = std::fs::File::create(std::env::args_os().nth(1).unwrap()).unwrap();
 let mut zip = stream::StoredZipStream::default();
 for (name, data) in [("manifest.json", b"{}".to_vec()), ("models/part.glb", (0..SIZE).map(|i| ((i + SEED) % 251) as u8).collect()), ("empty.txt", Vec::new())] {
  output.write_all(&zip.begin_entry(name).unwrap()).unwrap();
  for chunk in data.chunks(stream::StoredZipStream::MAXIMUM_CHUNK_BYTES) { output.write_all(&zip.write_chunk(chunk).unwrap()).unwrap(); }
  output.write_all(&zip.end_entry().unwrap()).unwrap();
 }
 assert!(zip.begin_entry("../bad").is_err());
 assert!(zip.begin_entry("manifest.json").is_err());
 while let Some(chunk) = zip.finish_one().unwrap() { assert!(chunk.len() <= 302); output.write_all(&chunk).unwrap(); }
 assert!(zip.finish_one().unwrap().is_none());
 let mut bundled = bundle::BundleWriter::new(); let mut bytes = Vec::new();
 let mut budget = bundle::BundleBudget::default();
 assert_eq!(budget.admit(1, usize::MAX, usize::MAX), Err(bundle::BundleRefusal::Size));
 assert_eq!(budget.archive_bytes(), 22);
 for (name, data) in [("manifest.json", b"{}".to_vec()), ("models/part.glb", (0..SIZE).map(|i| ((i + SEED) % 251) as u8).collect()), ("empty.txt", Vec::new())] {
  budget.admit(name.len(), data.len(), 3 * 1024 * 1024).unwrap();
  while !bundled.entry(name, data.len(), |at| &data[at..], &mut bytes, 8192).unwrap() {}
 }
 while !bundled.finish(&mut bytes, 8192).unwrap() {}
 assert_eq!(budget.archive_bytes(), bytes.len());
 assert_eq!(bytes, std::fs::read(std::env::args_os().nth(1).unwrap()).unwrap());
}
'''
program = program.replace("STREAM", json.dumps(str(zip_root / "🧵️stream/🦀️.rs"), ensure_ascii=False)).replace("BUNDLE", json.dumps(str(zip_root / "📚️bundle/🦀️.rs"), ensure_ascii=False)).replace("SIZE", str(fixture["entries"][1]["size"]) + "usize").replace("SEED", str(fixture["entries"][1]["seed"]) + "usize")
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="stored-zip-", dir=generated) as work_dir:
    work = Path(work_dir); source = work / "zip.rs"; exe = work / "zip"; archive = work / "test.zip"; again = work / "again.zip"
    source.write_text(constants + program)
    subprocess.run(["repo", "capacity", "run", "--memory=256", "--", "repo", "tools", "exec", "--light", "rustc", "--", "--edition=2024", "-O", source, "-o", exe], check=True)
    subprocess.run([exe, archive], check=True); subprocess.run([exe, again], check=True)
    assert archive.read_bytes() == again.read_bytes()
    with zipfile.ZipFile(archive) as check:
        assert check.namelist() == [entry["name"] for entry in fixture["entries"]]
        for entry in fixture["entries"]:
            expected = entry["text"].encode() if "text" in entry else bytes((i + entry["seed"]) % 251 for i in range(entry["size"]))
            assert check.read(entry["name"]) == expected
            assert check.getinfo(entry["name"]).compress_type == zipfile.ZIP_STORED
        assert check.testzip() is None
print("stored ZIP stream matches Python zipfile")
