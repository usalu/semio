from pathlib import Path
import difflib, hashlib, json, os
T = Path(__file__).parent
pins = json.loads((T / "ifc-earlier-measurement-pins.json").read_text())
def once(s, a, b):
    if s.count(a) != 1: raise ValueError(f"anchor count {s.count(a)}: {a}")
    return s.replace(a, b, 1)
base = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc")
core = (T / "ifc-earlier-measurement-core.ts").read_text()
body = core[core.index("export async function resolveEarlierMeasurement"):].replace("export async", "async", 1)
patches = []
for path, digest in pins.items():
    file = Path(path); before = file.read_text()
    if hashlib.sha256(before.encode()).hexdigest() != digest: raise ValueError(f"preimage changed: {path}")
    s = before
    if file.name == "edition.ts":
        s = once(s, "limited: boolean; fileName?: string };", "limited: boolean; fileName?: string; metresPerUnit?: number };")
    elif file.name == "edition-worker.ts":
        modules = [("LengthUnitWork, DEFAULT_LENGTH_UNIT_LIMITS", "📐️geometry/📏️units/🟦️.ts", False), ("GeometryGraph", "📐️geometry/📖️graph/🟦️.ts", True), ("Ifc4GeometryGraph", "🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/📐️geometry/📖️reader/🟦️.ts", False), ("Ifc2x3GeometryGraph", "🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧬️schema/📐️geometry/📖️reader/🟦️.ts", False)]
        imports = "".join("import " + ("type " if typ else "") + "{ " + name + " } from " + json.dumps(os.path.relpath(base / rel, file.parent), ensure_ascii=False) + ";\n" for name, rel, typ in modules)
        s = imports + s
        s = once(s, "const worker = globalThis", body + "\nconst worker = globalThis")
        s = once(s, "scene: GeometryScene, fileName?: string): EditionPreview", "scene: GeometryScene, fileName?: string, metresPerUnit?: number): EditionPreview")
        s = once(s, "limited: scene.status !== \"complete\", fileName };", "limited: scene.status !== \"complete\", fileName, metresPerUnit };")
        s = once(s, "  let scene: GeometryScene | undefined;", "  let scene: GeometryScene | undefined;\n  let metresPerUnit: number | undefined;")
        for edition, graph in [("Ifc4", "new Ifc4GeometryGraph(model)"), ("Ifc2x3", "new Ifc2x3GeometryGraph(model.document)")]:
            a = f"      scene = project{edition}(model, undefined, projectProgress);"
            s = once(s, a, a + f"\n      const graph = {graph};\n      metresPerUnit = await resolveEarlierMeasurement(graph, work => progress(\"edition-units\", work, graph.length * 67 + 256));")
        s = once(s, "preview(entities, scene, fileName)", "preview(entities, scene, fileName, metresPerUnit)")
    elif file.name == "app.ts":
        helper = (T / "ifc-earlier-measurement-distance.ts").read_text().replace("export function", "function", 1)
        s = once(s, "function measurementAvailable(): boolean {", helper + "\nfunction measurementAvailable(): boolean {")
        s = once(s, "edition: EarlierIfcEdition; session: EditionSession; filename: string; history?: never", "edition: EarlierIfcEdition; session: EditionSession; filename: string; metresPerUnit?: number; history?: never")
        s = once(s, '  return model?.source.edition === "IFC4X3_ADD2" && !model.typePreview && !!placedPreview(model)?.meshes.length;', '  const scale = model?.source.edition === "IFC4X3_ADD2" ? 1 : model?.source.metresPerUnit;\n  return scale !== undefined && Number.isFinite(scale) && scale > 0 && !model?.typePreview && !!placedPreview(model)?.meshes.length;')
        s = once(s, '  const distance = Math.hypot(second[0] - first[0], second[1] - first[1], second[2] - first[2]);\n  measureStatus.textContent = Number.isFinite(distance)', '  const scale = model?.source.edition === "IFC4X3_ADD2" ? 1 : model?.source.metresPerUnit;\n  const distance = measurementDistance(first, second, scale);\n  measureStatus.textContent = distance !== undefined')
        s = once(s, "const source = { edition, session, filename };", "const source = { edition, session, filename, metresPerUnit: outcome.metresPerUnit };")
    patches.extend(difflib.unified_diff(before.splitlines(keepends=True), s.splitlines(keepends=True), fromfile="a/"+path, tofile="b/"+path))
(T / "ifc-earlier-measurement.patch").write_text("".join(patches))
