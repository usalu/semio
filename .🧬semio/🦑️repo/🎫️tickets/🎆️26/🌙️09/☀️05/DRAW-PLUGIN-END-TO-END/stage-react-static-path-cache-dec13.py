from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZIP_DEFLATED
import json

root = Path(__file__).parent
source = root / "🗑️generated/draw-point-drag-performance-dec13.zip"
digest = lambda data: sha256(data).hexdigest()
assert digest(source.read_bytes()) == "d8b80f47a8fce06a98fd46640b3f9a1e432f1c196ec874758c41396e03528ee1"
with ZipFile(source) as archive:
    entries = {item.filename: archive.read(item) for item in archive.infolist() if not item.is_dir()}
names = [name for name in entries if "/🗂️layers-session/🟦️.ts" in name]
assert len(names) == 1
name = names[0]
session = entries[name].decode()
assert digest(session.encode()) == "d27bc0f830e22a086d4cbd581df86031f0eaf2d1d18c1feb9b4c73f6b63f12c5"
painter_path = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🟦️.ts")
painter = painter_path.read_text()
assert digest(painter.encode()) == "967d35f77a178aa45b4cc7911a94c7b1906986d5855fd629806ed715ad085cc4"
def replace(text, old, new):
    assert text.count(old) == 1, old
    return text.replace(old, new)

painter = replace(painter, 'export function drawSceneNode(ctx: CanvasRenderingContext2D, layer: CanvasSceneNode, imageCache: ReadonlyMap<string, HTMLImageElement>, pixelRatio = 1): void {', 'export function drawSceneNode(ctx: CanvasRenderingContext2D, layer: CanvasSceneNode, imageCache: ReadonlyMap<string, HTMLImageElement>, pixelRatio = 1, pathCache?: WeakMap<readonly PathSegment[], Path2D>): void {')
painter = replace(painter, '  const path = buildScenePath(layer.segments);', '  const segments = layer.segments;\n  let path = segments && pathCache?.get(segments);\n  if (!path) {\n    path = buildScenePath(segments) ?? undefined;\n    if (path && segments) pathCache?.set(segments, path);\n  }')
session = replace(session, '  private readonly imageCache = new Map<string, HTMLImageElement>();', '  private readonly imageCache = new Map<string, HTMLImageElement>();\n  private readonly pathCache = new WeakMap<NonNullable<CanvasLayerRecord["segments"]>, Path2D>();')
session = replace(session, '    private readonly splitFrame = new SplitFramePrototype(),', '    private readonly splitFrame = new SplitFramePrototype(),\n    private readonly immutablePaths = false,')
session = replace(session, 'drawSceneNode(ctx, layer, this.imageCache, dpr);', 'drawSceneNode(ctx, layer, this.imageCache, dpr, this.immutablePaths ? this.pathCache : undefined);')
entries[name] = session.encode()
painter_entry = "tree/" + str(painter_path)
assert painter_entry not in entries
entries[painter_entry] = painter.encode()
(root / "🗑️generated/react-static-session-dec13.ts").write_text(session)
(root / "🗑️generated/react-static-painter-dec13.ts").write_text(painter)
out = root / "🗑️generated/draw-react-static-path-cache-dec13.zip"
with ZipFile(out, "w", ZIP_DEFLATED) as archive:
    for path, data in entries.items():
        archive.writestr(path, data)
manifest = {"input": digest(source.read_bytes()), "session": digest(session.encode()), "painter": digest(painter.encode()), "archive": digest(out.read_bytes())}
(root / "🗑️generated/react-static-path-cache-dec13.json").write_text(json.dumps(manifest))
print(json.dumps(manifest))
