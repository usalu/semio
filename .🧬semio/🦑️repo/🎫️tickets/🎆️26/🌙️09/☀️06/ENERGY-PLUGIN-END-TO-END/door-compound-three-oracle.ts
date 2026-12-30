import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
import { Vector3, Plane, Box3 } from "three";
const input = JSON.parse(readFileSync(new URL("./door-compound-fixture.json", import.meta.url), "utf8"));
const clone = <T>(x: T): T => structuredClone(x);
const vec = (point: number[]) => new Vector3(...point);
const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);
function run(original: any, event: any): { state: any, inverse: any } | null {
  if (event.id !== original.host.id || event.newVerticesM.length !== 4) return null;
  const hostPoints = event.newVerticesM.map(vec);
  const plane = new Plane().setFromCoplanarPoints(hostPoints[0], hostPoints[1], hostPoints[2]);
  const host = new Box3().setFromPoints(hostPoints);
  const keys = new Set<string>();
  for (const change of event.apertures) {
    const key = `${change.kind}:${change.id}`;
    if (keys.has(key) || !original.apertures.some((row: any) => row.kind === change.kind && row.id === change.id && row.host === event.id)) return null;
    keys.add(key);
  }
  const state = clone(original);
  const inverse = { id: event.id, newVerticesM: clone(original.host.vertices), apertures: [] as any[] };
  state.host.vertices = clone(event.newVerticesM);
  for (const row of state.apertures) {
    const change = event.apertures.find((entry: any) => entry.kind === row.kind && entry.id === row.id);
    if (change) {
      const undo: any = { kind: row.kind, id: row.id, newVerticesM: clone(row.vertices), newAreaM2: null, newHeightM: null, newSillHeightM: null };
      for (const [incoming, field] of [["newAreaM2","areaM2"],["newHeightM","heightM"],["newSillHeightM","sillHeightM"]]) {
        if (!Object.hasOwn(change, incoming)) return null;
        if (change[incoming] !== null) { if (!Number.isFinite(change[incoming])) return null; undo[incoming] = row[field]; row[field] = change[incoming]; }
      }
      inverse.apertures.push(undo); row.vertices = clone(change.newVerticesM);
    }
  }
  const boxes = [] as Box3[];
  for (const row of state.apertures) {
    const points = row.vertices.map(vec);
    if (points.length !== 4 || points.some((p: Vector3) => !Number.isFinite(p.x+p.y+p.z) || Math.abs(plane.distanceToPoint(p)) > 1e-9 || !host.clone().expandByScalar(1e-9).containsPoint(p))) return null;
    boxes.push(new Box3().setFromPoints(points));
  }
  for (let i=0; i<boxes.length; i++) for (let j=i+1; j<boxes.length; j++) {
    const a=boxes[i], b=boxes[j];
    if (Math.min(a.max.x,b.max.x)-Math.max(a.min.x,b.min.x)>1e-9 && Math.min(a.max.z,b.max.z)-Math.max(a.min.z,b.min.z)>1e-9) return null;
  }
  return {state, inverse};
}
for (const test of input.cases) {
  const original = clone(input.initial), result = run(original, test.payload);
  if (test.outcome === "refuse") { assert.equal(result, null, test.name); assert.deepEqual(original,input.initial); continue; }
  assert.ok(result, test.name);
  if (test.outcome === "no-op") { assert.deepEqual(result.state,original); continue; }
  assert.equal(same(result.state, original), false, test.name);
  const undo = run(result.state, result.inverse);
  assert.ok(undo, test.name); assert.deepEqual(undo.state,original, test.name);
  const redo = run(undo.state, undo.inverse);
  assert.ok(redo, test.name); assert.deepEqual(redo.state,result.state, test.name);
}
console.log(`Three.js compound oracle checked ${input.cases.length} cases and mixed undo/redo`);
