from pathlib import Path
import difflib
import hashlib
import sys

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
overlay = Path(sys.argv[1])
source = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/📜️source")
changes = {
    "🦀️.rs": ("impl SourceRenderWork {\n", "impl SourceRenderWork {\n    #[cfg(test)]\n    pub(super) fn staged_bytes_for_test(&self) -> usize { self.producer.as_ref().map_or(0, SourceProducer::staged_bytes_for_test) }\n\n"),
    "⚙️producer.rs": ("impl SourceProducer {\n", "impl SourceProducer {\n    #[cfg(test)]\n    pub(super) fn staged_bytes_for_test(&self) -> usize { self.pages.as_ref().map_or(0, |pages| pages.len()) }\n\n"),
}
output = []
for name in ("🦀️.rs", "⚙️producer.rs", "🧪️.rs"):
    path = source / name
    original = (overlay / path).read_text()
    if name in changes:
        before, after = changes[name]
        assert original.count(before) == 1
        updated = original.replace(before, after, 1)
    else:
        updated = original + (generated / "pdf-source-cancel-test-1924.inc").read_text()
    absolute_stage = (generated / "s" / path).absolute()
    units = len(str(absolute_stage).encode("utf-16-le")) // 2
    assert units <= 256, (path, units)
    print(f"{name} base={hashlib.sha256(original.encode()).hexdigest()} stage_utf16={units}")
    output.extend(difflib.unified_diff(original.splitlines(keepends=True), updated.splitlines(keepends=True), fromfile=str(path), tofile=str(path)))
(generated / "pdf-source-cancel-test-1924.patch").write_text("".join(output))
