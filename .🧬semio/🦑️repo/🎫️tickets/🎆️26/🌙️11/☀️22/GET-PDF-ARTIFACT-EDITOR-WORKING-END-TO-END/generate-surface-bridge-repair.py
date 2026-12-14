from pathlib import Path
import difflib
import hashlib
import json

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
source = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🔌️surface-bridge/🟦️.tsx")
before = source.read_text()
assert "export function surfaceKindSceneFromLanes" not in before
anchor = "  TABLE_SCENE_LANES\n} from \"@semio-tech/framework\";"
assert before.count(anchor) == 1
after = before.replace(anchor, "  TABLE_SCENE_LANES,\n  canvas2dSceneFromLanes,\n  sceneFromLanes\n} from \"@semio-tech/framework\";")
anchor = "export function surfaceKindSceneLanes(kind: string): readonly SceneLane<Record<string, unknown>>[] | undefined {\n  return SURFACE_KIND_SCENE_LANES[kind];\n}\n"
assert after.count(anchor) == 1
helper = '''
/** 🧩️ Restores a surface's lanes through its canonical scene contract. */
export function surfaceKindSceneFromLanes(kind: string, spine: Record<string, unknown>, texts: ReadonlyMap<string, string>): Record<string, unknown> {
  if (kind === "canvas-2d") return canvas2dSceneFromLanes(spine as unknown as Parameters<typeof canvas2dSceneFromLanes>[0], texts) as unknown as Record<string, unknown>;
  return sceneFromLanes(spine, texts, surfaceKindSceneLanes(kind) ?? []);
}
'''
after = after.replace(anchor, anchor + helper)
(generated / "pdf-surface-bridge-repair-1939.patch").write_text("".join(difflib.unified_diff(before.splitlines(keepends=True), after.splitlines(keepends=True), fromfile=str(source), tofile=str(source))))
section = after[after.index("const SURFACE_KIND_SCENE_LANES:"):after.index("\nfunction menuRefFromContract")]
scene = Path("🧰️framework/🔨️modules/🖱️ui/🎬️scene")
uri = lambda path: json.dumps(str(path.resolve()), ensure_ascii=False)
imports = 'import { BOARD2D_SCENE_LANES, CANVAS2D_SCENE_LANES, PAINT2D_SCENE_LANES, TILEDMAP_SCENE_LANES, WORLD3D_SCENE_LANES, canvas2dSceneFromLanes, sceneFromLanes } from ' + uri(scene / "🛤️lanes/🟦️.ts") + ';\n'
imports += 'import { TEXT_EDITOR_SCENE_LANES, NODE_GRAPH_SCENE_LANES } from ' + uri(scene / "🕸️node-graph/🟦️.ts") + ';\n'
imports += 'import { TABLE_SCENE_LANES } from ' + uri(scene / "📄️documents/🟦️.ts") + ';\n'
imports += 'import type { SceneLane } from ' + uri(scene / "🚚️lane-contract/🟦️.ts") + ';\n'
(generated / "pdf-surface-bridge-isolated-1939.ts").write_text(imports + section + "\n")
print("source_sha256=" + hashlib.sha256(before.encode()).hexdigest())
print("source_utf16=" + str(len(str(source.absolute()).encode("utf-16-le")) // 2))
