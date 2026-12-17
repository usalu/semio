"""🧷 Apply exact raster dependency hunks to the coordinator-matched Canvas archive."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json
import re
import subprocess
import sys

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
source = "wgpu-mounted-canvas-raster-sequence-composed-dec13"
with_paired = "--paired" in sys.argv
destination = "wgpu-mounted-canvas-raster-dependencies-dec13"
if with_paired:
    destination = "wgpu-mounted-canvas-preparation-packed-dec13"
expected = "c21b6ad0101fe9c093dbe21220a0d740e8d4e87c65bc9c988e953d13f2460f72"
def digest(data):
    return sha256(data).hexdigest()

with ZipFile(generated / (source + ".zip")) as base, ZipFile(generated / (source + "-dependencies-peer.zip")) as capture:
    assert digest(Path(base.filename).read_bytes()) == expected
    manifest = json.loads(base.read("stage.json"))
    report = json.loads(capture.read("manifest.json"))
    assert not report["guardFailures"]
    outputs = {path: base.read("tree/" + path) for path in manifest["bases"]}
    for path in report["supplemental"]:
        guard = report["effective"][path]
        assert guard["operation"] == "put", path
        checksum = guard["sha256"]
        outputs[path] = capture.read("peer/" + checksum)
        assert digest(outputs[path]) == checksum
        manifest["bases"][path] = checksum

def hunks(patch):
    path = None
    hunk = None
    for line in patch.splitlines(keepends=True):
        if line.startswith(("--- a/", "@@ ")):
            if hunk is not None:
                yield path, *hunk
                hunk = None
            if line.startswith("--- a/"):
                path = line[6:].rstrip("\n")
                assert len(path.encode("utf-16-le")) // 2 <= 256
            else:
                hunk = (line.rstrip("\n"), [], [])
        elif line.startswith("+++ b/"):
            assert line[6:].rstrip("\n") == path
        else:
            assert hunk is not None and line[0] in " +-", line[:80]
            if line[0] != "+":
                hunk[1].append(line[1:])
            if line[0] != "-":
                hunk[2].append(line[1:])
    if hunk is not None:
        yield path, *hunk

def replace_once(text, old, new):
    assert old != new and text.count(old) == 1, old[:160]
    return text.replace(old, new, 1)

def reconcile(name, path, header, text, old, new):
    position = int(re.match(r"@@ -(\d+)", header)[1])
    if name.startswith("image-decode-bounded-turn-") and position == 51:
        assert text.count("pub struct ImageDecodeTurn {") == 1
        assert text.count("pub fn advance_one(") == 1
        assert text.count("next_nonpaged_work_demand()") == 1
        assert "pub reconciled: bool" in text
        return text
    if name.startswith("png-inflate-marker-") and "/📷️png/" in path:
        peer = "70f03c1d160686ef1e61689e8050b68aa3fb68a568b06de0998de22fbe4ec269"
        assert manifest["bases"][path] == peer and "self.paged_output" not in text
        if position == 231:
            before = " fn inflate_step(&mut self,maximum_capacity_bytes:usize)->Result<usize,PngDecodeError>{"
            after = " fn inflate_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<usize,PngDecodeError>{"
            assert before in old and after in new
            return replace_once(text, before, after)
        if position == 254:
            declaration = " fn allocation_step("
            before = old[old.index(declaration):old.index(" fn paged_initializing")].replace(
                "0 if self.paged_output.is_some()=>0,", "")
            after = new[new.index(declaration):new.index("  fn paged_initializing")].replace(
                "0 if self.paged_output.is_some() => 0, ", "")
            return replace_once(text, before, after)
        if position == 270:
            before = " pub fn next_copy_byte_demand("
            insertion = new[new.index(" /// ⏱️ Quotes the original work"):new.index(before)].replace(
                '  if self.paged_output.is_some(){return Err(invalid("Paged PNG work requires its own quote"));}\n', "")
            return replace_once(text, before, insertion + before)
        if position == 333:
            before = 'let copy=self.next_copy_byte_demand()?;let capacity=self.next_capacity_byte_demand()?;'
            assert 'if effect.actual().is_some() && self.next_capacity_byte_demand()?>0 { break; }' in new
            return replace_once(text, before, before + 'if effect.actual().is_some()&&capacity>0{break;}')
        if position == 343:
            before = '"allocation"=>self.allocation_step()'
            after = '"allocation"=>self.allocation_step(effect)'
            assert before in old and after in new
            text = replace_once(text, before, after)
            return replace_once(text, '_=>self.inflate_step(grant.maximum_capacity_bytes-receipt.retained_capacity_bytes)',
                                '_=>self.inflate_step(effect)')
    if name.startswith("canvas-raster-conversion-preallocated-bound-") and position == 93:
        before = "pub fn draw_checkerboard("
        start = new.index("pub struct CanvasRasterConversion {")
        start = new.rfind("\n", 0, new.rfind("\n", 0, start - 1)) + 1
        tail = new[start:new.index(before)]
        assert tail.lstrip().startswith(("///", "pub struct"))
        assert "pub struct CanvasRasterRequests {" in text and "pub struct CanvasRasterRequests {" not in tail
        assert "pub struct FrameCanvasRasterConversion {" in tail and "pub struct FrameCanvasRasterConversion {" not in text
        return replace_once(text, before, tail + before)
    if name.startswith("canvas-raster-conversion-preallocated-bound-") and position == 11:
        collector = "    CanvasRasterRequests, CanvasRasterRequest, CanvasRasterRequestError, "
        before = collector + "CANVAS2D_SELECTION_GLOW, CANVAS2D_SELECTION_RING,"
        after, = (line for line in new.splitlines() if line.startswith(collector))
        return replace_once(text, before, after)
    return None

patches = {}
observed = []
refused = []
for name in (arg for arg in sys.argv[1:] if arg not in {"--inspect", "--paired"}):
    patch = (ticket / name).read_bytes()
    checksum = digest(patch)
    expected_dependency = manifest["pending_dependencies"].get(name, checksum)
    assert checksum == expected_dependency, name
    start = len(refused)
    for path, range_header, old_lines, new_lines in hunks(patch.decode()):
        text = outputs[path].decode()
        old, new = "".join(old_lines), "".join(new_lines)
        if text.count(new) == 1:
            observed.append((name, path, range_header, "already present"))
        elif text.count(old) == 1:
            outputs[path] = text.replace(old, new, 1).encode()
            observed.append((name, path, range_header, "applied"))
        elif (reconciled := reconcile(name, path, range_header, text, old, new)) is not None:
            outputs[path] = reconciled.encode()
            observed.append((name, path, range_header, "reconciled"))
        else:
            refused.append((name, path, range_header, text.count(old), text.count(new)))
            if "--inspect" in sys.argv:
                from difflib import SequenceMatcher
                lines=text.splitlines(keepends=True)
                closest=max(range(max(1,len(lines)-len(old_lines)+1)),
                            key=lambda k: SequenceMatcher(None,old_lines,lines[k:k+len(old_lines)]).ratio())
                print("REFUSED",name,path,range_header,"at",closest)
                print("expected",repr(old[:900]))
                print("found",repr("".join(lines[closest:closest+len(old_lines)])[:900]))
                print("added",repr("".join(x for x in new_lines if x not in old_lines)[:500]))
    if len(refused) == start:
        patches[name] = checksum
        manifest["pending_dependencies"].pop(name, None)
for row in refused:
    print("Hunk refused", *row)
print(json.dumps(dict(applied=sum(row[3]=="applied" for row in observed), present=sum(row[3]=="already present" for row in observed),
                      reconciled=sum(row[3]=="reconciled" for row in observed), refused=len(refused), paths=len(manifest["bases"]))))
if refused:
    sys.exit(1)
if with_paired:
    name = "wgpu-canvas-paired-native-dec13"
    paired_digest = "2430d703444dc164d6de958e16bcbc53f226965031e947cd38870deb8c3658aa"
    path = generated / (name + ".zip")
    assert digest(path.read_bytes()) == paired_digest
    with ZipFile(path) as child:
        index = json.loads(child.read("stage.json"))
        assert index["parent"] == {"name": source + ".zip", "sha256": expected}
        for path, base in index["bases"].items():
            if path in outputs:
                assert manifest["bases"][path] == base
                assert digest(outputs[path]) == index["dependencies"][path]
            else:
                assert base is None
            manifest["bases"][path] = base
            outputs[path] = child.read("tree/" + path)
        manifest["components"][name] = paired_digest

manifest.update(id=destination, parent=dict(id=source, sha256=expected), raster_dependencies=patches,
                outputs={path: digest(data) for path, data in outputs.items()})
rust = [data.decode() for path, data in outputs.items() if path.endswith(".rs")]
parsed = "\n".join(f"mod source_{k} {{\n{text}\n}}" for k, text in enumerate(rust))
subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","-Zparse-crate-root-only","-"],
               input=parsed,text=True,check=True)
entries = {"stage.json": json.dumps(manifest, ensure_ascii=False, sort_keys=True).encode(),
           **{"tree/" + path: data for path, data in outputs.items()}}
path = generated / (destination + ".zip")
with ZipFile(path, "w") as archive:
    for key, data in sorted(entries.items()):
        archive.writestr(ZipInfo(key), data, compress_type=ZIP_DEFLATED)
with ZipFile(path) as archive:
    assert archive.testzip() is None
    assert all(archive.read(key) == data for key, data in entries.items())
print(json.dumps(dict(sha256=digest(path.read_bytes()), parsed_rust=len(rust), paths=len(outputs))))
