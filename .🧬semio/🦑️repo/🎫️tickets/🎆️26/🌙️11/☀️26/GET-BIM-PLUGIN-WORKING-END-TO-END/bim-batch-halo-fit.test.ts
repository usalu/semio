import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { expect, test } from "bun:test";
import * as T from "three";
import { bimCombinedScheduleReviewNameV1, bimCombinedScheduleReviewPinV1 } from "./bim-final-source.ts";

const generated = new URL("./🗑️generated/", import.meta.url);
const root = JSON.parse(readFileSync(new URL("bim-candidate-source-1625.json", generated), "utf8")).root;
const layer = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/";
const batchPath = layer + "🧩️instance-batch-layer/🟦️.tsx";
const reviewed = readFileSync(new URL(bimCombinedScheduleReviewNameV1, generated));
assert.equal(Bun.SHA256.hash(reviewed, "hex"), bimCombinedScheduleReviewPinV1);
const rows = JSON.parse(reviewed.toString()) as { changes: { path: string; after: string }[] };
const selected = rows.changes.find(row => row.path === batchPath);
const selectedSource = selected
  ? readFileSync(new URL("sheet-objects/" + selected.after, generated), "utf8")
  : readFileSync(join(root, batchPath), "utf8");
assert.equal(Bun.SHA256.hash(selectedSource, "hex"), selected?.after ?? "5d59570ec336bd199bad5558536ec6114bf9e11ead387e6ed7b48d32a881299a");
const source = selectedSource;
const batchHelpers = readFileSync(join(root, layer, "🧩️instance-batches/🟦️.ts"), "utf8");

function between(text: string, start: string, end: string) {
  const first = text.indexOf(start), last = text.indexOf(end, first + start.length);
  assert.ok(first >= 0 && last > first, start);
  return text.slice(first, last);
}

test("a former selection halo does not remain in 3D Fit View", () => {
  const mesh = new T.InstancedMesh(new T.BoxGeometry(2, 2, 2), new T.MeshBasicMaterial(), 1);
  const near = new T.Mesh(mesh.geometry, mesh.material);
  mesh.setMatrixAt(0, new T.Matrix4().makeTranslation(100, 0, 0));
  const haloSource = new Float32Array([-1, 0, 0, 1, 0, 0]);
  const capacity = between(batchHelpers, "export function worldBatchCapacity", "\n}\n") + "\n}";
  const outline = between(batchHelpers, "export function writeWorldInstanceOutline", "\n}\n") + "\n}";
  const halo = between(source, "  const halo = useMemo", "\n  useEffect(() => () => {\n    halo?.geometry.dispose()");
  const writer = between(source, "  const selectedSlotsRef = useRef", "\n  useEffect(() => () => {\n    lines?.geometry.dispose()");
  const constants = ["WORLD_INSTANCE_BATCH_CHUNK", "WORLD_INSTANCE_BATCH_MIN_CAPACITY", "WORLD_INSTANCE_OUTLINE_VERTEX_BUDGET"].map(name => {
    const line = batchHelpers.split("\n").find(line => line.includes("const " + name + " = "));
    assert.ok(line, name);
    return line;
  });
  const code = new Bun.Transpiler({ loader: "ts" }).transformSync([...constants, capacity, outline, halo, writer].join("\n").replace(/^export /gm, ""));
  const environment = {
    mesh, haloSource, useMemo: (callback: () => unknown) => callback(), useRef: <T>(current: T) => ({ current }),
    useLayoutEffect: (callback: () => void) => callback(),
    BufferAttribute: T.BufferAttribute, BufferGeometry: T.BufferGeometry, LineSegments: T.LineSegments,
    LineBasicMaterial: T.LineBasicMaterial, Box3: T.Box3,
  };
  const names = Object.keys(environment);
  const run = new Function(...names, code + "\nreturn { halo, selectedSlotsRef, haloStaleRef, writeHaloRef };");
  const live = run(...Object.values(environment));
  live.selectedSlotsRef.current.add(0);
  live.haloStaleRef.current = true;
  live.writeHaloRef.current();
  const drawn = new T.Group().add(near, mesh, live.halo);
  expect(new T.Box3().setFromObject(drawn).max.x).toBe(101);

  mesh.count = 0;
  mesh.boundingBox = null;
  live.selectedSlotsRef.current.clear();
  live.haloStaleRef.current = true;
  live.writeHaloRef.current();
  expect(live.halo.visible).toBe(false);
  expect(new T.Box3().setFromObject(drawn).max.x).toBe(new T.Box3().setFromObject(near).max.x);
});
