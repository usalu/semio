from pathlib import Path
import difflib
import sys

ticket = Path(__file__).resolve().parent
base = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync")
source = base / "📖️archive-source.rs"
entry = base / "🦀️.rs"
original = source.read_text()
header = """pub struct NativeFolderBlobSnapshot<'a>{_guard:std::sync::MutexGuard<'a,()>,file:File,index:std::collections::BTreeMap<[u8;32],(u64,u64)>}
impl NativeFolderBlobSnapshot<'_>{
 /// 📄️ Reads and authenticates one indexed page in bounded windows without rescanning the log.
"""
new_header = """pub struct NativeFolderBlobSnapshot<'a> {
    _guard: std::sync::MutexGuard<'a, ()>,
    reader: NativeFolderBlobReader,
}

impl NativeFolderBlobSnapshot<'_> {
    /// 📄️ Reads an indexed page from the same locked folder prefix.
    pub fn read_page(&mut self, hash: &str, output: &mut [u8], cancelled: &impl Fn() -> bool) -> io::Result<Option<usize>> {
        self.reader.read_page(hash, output, cancelled)
    }

    fn into_reader(self) -> io::Result<NativeFolderBlobReader> {
        self.reader.file.unlock()?;
        Ok(self.reader)
    }
}

/// 📚️ Retains the exact verified original file and bounded page index while the actor yields.
pub struct NativeFolderBlobReader {
    file: File,
    index: std::collections::BTreeMap<[u8; 32], (u64, u64)>,
}

impl NativeFolderBlobReader {
 /// 📄️ Authenticates the requested immutable page again before returning its bytes.
"""
assert original.count(header) == 1
changed = original.replace(header, new_header)
constructor = "Ok(NativeFolderBlobSnapshot{_guard:guard,file,index})"
assert changed.count(constructor) == 1
changed = changed.replace(constructor, "Ok(NativeFolderBlobSnapshot { _guard: guard, reader: NativeFolderBlobReader { file, index } })")
anchor = "    /// 📥️ Persists one authenticated page through the folder's existing durable blob event path.\n"
assert changed.count(anchor) == 1
changed = changed.replace(anchor, """    /// 📖️ Opens a verified indexed prefix once so reads can proceed while new events are appended.
    pub fn open_blob_reader(&self, cancelled: &impl Fn() -> bool, progress: &mut impl FnMut(BlobClosureProgress)) -> io::Result<NativeFolderBlobReader> {
        self.open_blob_snapshot(cancelled, progress)?.into_reader()
    }

""" + anchor)
old_entry = entry.read_text()
anchor = "NativeFolderArchiveSeal, FOLDER_ARCHIVE_PAGE_BYTES"
assert old_entry.count(anchor) == 1
new_entry = old_entry.replace(anchor, "NativeFolderArchiveSeal, NativeFolderBlobReader, FOLDER_ARCHIVE_PAGE_BYTES")
patch = "".join(
    line
    for target, old, new in [(source, original, changed), (entry, old_entry, new_entry)]
    for line in difflib.unified_diff(old.splitlines(keepends=True), new.splitlines(keepends=True),
        fromfile=f"a/{target}", tofile=f"b/{target}")
)
(ticket / "native-indexed-blob-reader.DRAFT.patch").write_text(patch)
if len(sys.argv) > 1:
    output = Path(sys.argv[1])
    output.mkdir(parents=True, exist_ok=True)
    (output / source.name).write_text(changed)
    (output / entry.name).write_text(new_entry)
