from pathlib import Path
import difflib
import hashlib
import sys

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
overlay = Path(sys.argv[1])
base = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/📜️source")
test = base / "🧪️.rs"
fixture = base / "🔣️.json"
original = (overlay / test).read_text()
assert "cancelled_pdf_source_retires_and_new_revision_replaces_old" in original
assert not (overlay / fixture).exists()
extra = (generated / "pdf-source-nested-test-1932.inc").read_text()
fixture_text = (generated / "pdf-source-byte-fixture.json").read_text()
output = list(difflib.unified_diff(original.splitlines(keepends=True), (original + extra).splitlines(keepends=True), fromfile=str(test), tofile=str(test)))
output.extend(difflib.unified_diff([], fixture_text.splitlines(keepends=True), fromfile="/dev/null", tofile=str(fixture)))
for path in (test, fixture):
    units = len(str((generated / "s" / path).absolute()).encode("utf-16-le")) // 2
    assert units <= 256, (path, units)
    print(f"{path.name} stage_utf16={units}")
print("test_base_sha256=" + hashlib.sha256(original.encode()).hexdigest())
print("fixture_sha256=" + hashlib.sha256(fixture_text.encode()).hexdigest())
(generated / "pdf-source-nested-test-1932.patch").write_text("".join(output))
