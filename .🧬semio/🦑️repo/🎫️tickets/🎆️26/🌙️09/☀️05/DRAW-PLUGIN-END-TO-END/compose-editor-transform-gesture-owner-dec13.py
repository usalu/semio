"""📦 Keep the active Canvas pointer lane across same-owner scene publication."""
from hashlib import sha256
import difflib
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "draw-editor-transform-gesture-owner-dec13"
packed = generated / "draw-canvas-frame-validation-parity-r2-dec13.zip"
parent_hash = "f8e7f8ef603a0521853b696d0b80fbc3398617f5f85fe55e6c3b3ffc93051b27"

def digest(data):
    return sha256(data).hexdigest()

assert digest(packed.read_bytes()) == parent_hash
with ZipFile(packed) as source:
    manifest = json.loads(source.read("stage.json"))
    path, = (part for part in manifest["bases"] if part.endswith("📐️Canvas2dHost/🔶️scene/🟦️.tsx"))
    old = source.read("tree/" + path).decode()
    before = """  const dispatch = useCallback(
    (action: string, args?: Record<string, unknown>, origin?: "tick" | "gesture"): void | Promise<unknown> => {
      const ownedArgs = { surfaceId: node.surfaceId, ...args };
      return onAction({ controllerId: node.controllerId, action, args: ownedArgs, ...(origin ? { provenance: { windowId: null, causedBy: null, origin } } : {}) });
    },
    [node.controllerId, node.surfaceId, onAction],
  );"""
    after = """  const dispatchOwnerRef = useRef({ windowInstanceId, controllerId: node.controllerId, surfaceId: node.surfaceId, onAction });
  const heldDispatch = dispatchOwnerRef.current;
  if (heldDispatch.windowInstanceId !== windowInstanceId || heldDispatch.controllerId !== node.controllerId || heldDispatch.surfaceId !== node.surfaceId) {
    dispatchOwnerRef.current = { windowInstanceId, controllerId: node.controllerId, surfaceId: node.surfaceId, onAction };
  } else {
    heldDispatch.onAction = onAction;
  }
  const dispatchOwner = dispatchOwnerRef.current;
  const dispatch = useCallback(
    (action: string, args?: Record<string, unknown>, origin?: "tick" | "gesture"): void | Promise<unknown> => {
      const ownedArgs = { surfaceId: dispatchOwner.surfaceId, ...args };
      return dispatchOwner.onAction({ controllerId: dispatchOwner.controllerId, action, args: ownedArgs, ...(origin ? { provenance: { windowId: null, causedBy: null, origin } } : {}) });
    },
    [dispatchOwner],
  );"""
    assert old.count(before) == 1
    updated = old.replace(before, after, 1)
    final = {**manifest, "id": name, "parent": {"name": packed.name, "sha256": parent_hash}}
    final["outputs"] = {}
    result = generated / f"{name}.zip"
    with ZipFile(result, "x") as archive:
        for part in sorted(final["bases"]):
            value = updated.encode() if part == path else source.read("tree/" + part)
            final["outputs"][part] = digest(value)
            archive.writestr(ZipInfo("tree/" + part), value, compress_type=ZIP_DEFLATED)
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
    with (ticket / "editor-browser-transform-gesture-owner-dec13.guarded.patch").open("x", encoding="utf-8") as patch:
        patch.writelines(difflib.unified_diff(
            old.splitlines(keepends=True), updated.splitlines(keepends=True), "a/" + path, "b/" + path
        ))
print(name, digest(result.read_bytes()), digest(updated.encode()))
