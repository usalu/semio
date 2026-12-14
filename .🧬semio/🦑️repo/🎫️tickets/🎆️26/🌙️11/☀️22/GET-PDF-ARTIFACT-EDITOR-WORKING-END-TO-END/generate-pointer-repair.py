from pathlib import Path
import difflib
import hashlib
import json

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
source = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/👆️pointer-lane/🟦️.ts")
before = source.read_text()
extension = (generated / "pdf-pointer-archived-1712.ts").read_text().strip() + "\n"
for name in ("createFrameCoalescer", "localDragPath", "decimatePath", "CANVAS_LOCAL_DRAG_PATH_MAX"):
    assert f"export function {name}(" not in before and f"export const {name} " not in before, name
assert before.count("//#endregion CanvasPointerGestureLane") == 1
after = before.replace("//#endregion CanvasPointerGestureLane", extension + "//#endregion CanvasPointerGestureLane")
patch = difflib.unified_diff(before.splitlines(keepends=True), after.splitlines(keepends=True), fromfile=str(source), tofile=str(source))
(generated / "pdf-pointer-repair-1936.patch").write_text("".join(patch))
relative = "../../🏛️ShellHost/🎯️input-ledger/🟦️.ts"
assert after.count(relative) == 1
absolute = (source.parent / relative).resolve().as_posix()
isolated = after.replace('"' + relative + '"', json.dumps(absolute, ensure_ascii=False))
(generated / "pdf-pointer-module-1936.ts").write_text(isolated)
probe = (generated / "pdf-pointer-contract-1936.ts").read_text().replace("./pdf-pointer-archived-1712.ts", "./pdf-pointer-module-1936.ts")
(generated / "pdf-pointer-source-probe-1936.ts").write_text(probe)
print("source_sha256=" + hashlib.sha256(before.encode()).hexdigest())
print("extension_sha256=" + hashlib.sha256(extension.encode()).hexdigest())
print("source_utf16=" + str(len(str(source.absolute()).encode("utf-16-le")) // 2))
