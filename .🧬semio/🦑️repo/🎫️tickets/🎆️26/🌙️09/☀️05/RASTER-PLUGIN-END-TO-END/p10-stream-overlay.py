from pathlib import Path
from difflib import unified_diff
from hashlib import sha256

relative = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🟦️.tsx")
frozen = (Path("/Users/ueli/.l/raster-bundle") / relative).read_text()
live = relative.read_text()
def filter_line(source):
    found = [line for line in source.splitlines() if line.startswith("  const filterImage=")]
    assert len(found) == 1
    return found[0]
candidate = live.replace(filter_line(live), filter_line(frozen))
assert candidate != frozen and candidate.count("releasedStream") == live.count("releasedStream")
assert candidate.replace(filter_line(frozen), filter_line(live)) == live
patch = "".join(unified_diff(frozen.splitlines(keepends=True), candidate.splitlines(keepends=True), fromfile="a/" + str(relative), tofile="b/" + str(relative)))
assert "filterImage" not in patch
out = Path(__file__).parent / "🗑️generated" / "p10-stream-tail.patch"
out.parent.mkdir(exist_ok=True)
out.write_text(patch)
print("B sha256", sha256(frozen.encode()).hexdigest())
print("overlay target sha256", sha256(candidate.encode()).hexdigest())
print("live sha256", sha256(live.encode()).hexdigest())
print("patch", out, "hunks", patch.count("@@ -"))
