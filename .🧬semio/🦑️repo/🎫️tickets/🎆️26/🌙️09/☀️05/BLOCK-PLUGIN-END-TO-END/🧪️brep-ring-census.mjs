import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { Vector3 } from "three";
import Ajv from "ajv";

const dir = dirname(fileURLToPath(import.meta.url));
const fixture = JSON.parse(readFileSync(join(dir, "🧫️brep-edge-reservations.json"), "utf8"));
const schema = JSON.parse(readFileSync(join(dir, "🧬️brep-edge-reservations.schema.json"), "utf8"));
const tetra = JSON.parse(readFileSync("✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-solid/🔣️.json", "utf8"));
assert.ok(new Ajv().validate(schema, fixture));

function makeSource() {
  const vertices = fixture.vertexLabels.map((id, i) => ({ id, point: tetra.topology.vertices[i] }));
  const edges = fixture.edgeLabels.map((id, i) => ({ id, start: vertices[fixture.edges[i][0]].id, end: vertices[fixture.edges[i][1]].id }));
  const loops = [], uses = [], faces = [];
  for (const [i, cycle] of fixture.faceCycles.entries()) {
    const face = tetra.topology.faces[i].id, loop = `${face}-loop`;
    const ids = cycle.map((_, n) => `${face}-coedge-${n}`);
    faces.push({ id: face, outer: loop, orientation: true });
    loops.push({ id: loop, uses: ids });
    for (const [j, ref] of cycle.entries()) {
      const e = ref < 0 ? -ref - 1 : ref;
      uses.push({ id: ids[j], edge: edges[e].id, loop, forward: ref >= 0, next: ids[(j + 1) % 3], prev: ids[(j + 2) % 3] });
    }
  }
  return { vertices, edges, loops, faces, uses };
}

function start(source) {
  if ([source.vertices.length, source.edges.length, source.loops.length, source.faces.length, source.uses.length].join() !== "4,6,4,4,12") throw Error("unsupported-count");
  const rows = [...source.vertices, ...source.edges, ...source.loops, ...source.faces, ...source.uses];
  if (rows.some(x => typeof x.id !== "string" || !x.id.length || x.id.length > 256)) throw Error("invalid-id");
  for (const group of [source.vertices, source.edges, source.loops, source.faces, source.uses]) if (new Set(group.map(x => x.id)).size !== group.length) throw Error("duplicate-id");
  if (new Set([...source.vertices, ...source.edges].map(x => x.id)).size !== 10) throw Error("duplicate-label");
  if (source.loops.some(x => x.uses.length !== 3) || source.faces.some(x => !x.orientation)) throw Error("unsupported-ring");
  const lookup = (rows, id) => { const matches = rows.map((row, i) => row.id === id ? i : -1).filter(i => i >= 0); if (matches.length !== 1) throw Error("missing-reference"); return matches[0]; };
  let cursor = 0, cancelled = false, consumed = false;
  const result = [];
  return {
    step() {
      if (cancelled || consumed) throw Error("unavailable");
      if (cursor === source.uses.length) return false;
      const row = source.uses[cursor], edge = lookup(source.edges, row.edge), loop = lookup(source.loops, row.loop), next = lookup(source.uses, row.next), prev = lookup(source.uses, row.prev);
      const a = lookup(source.vertices, source.edges[edge].start), b = lookup(source.vertices, source.edges[edge].end);
      if (a === b) throw Error("degenerate-edge");
      const face = source.faces.filter(f => f.outer === row.loop);
      if (face.length !== 1 || source.loops[loop].uses.filter(id => id === row.id).length !== 1) throw Error("ring-ownership");
      const position = source.loops[loop].uses.indexOf(row.id);
      if (row.next !== source.loops[loop].uses[(position + 1) % 3] || row.prev !== source.loops[loop].uses[(position + 2) % 3]) throw Error("broken-cycle");
      const nextRow = source.uses[next], prevRow = source.uses[prev];
      if (nextRow.loop !== row.loop || prevRow.loop !== row.loop || nextRow.prev !== row.id || prevRow.next !== row.id) throw Error("broken-cycle");
      const nextEdge = source.edges[lookup(source.edges, nextRow.edge)];
      if ((row.forward ? source.edges[edge].end : source.edges[edge].start) !== (nextRow.forward ? nextEdge.start : nextEdge.end)) throw Error("broken-endpoint");
      const mates = source.uses.map((other, i) => other.edge === row.edge && i !== cursor ? i : -1).filter(i => i >= 0);
      if (mates.length !== 1 || source.uses[mates[0]].forward === row.forward || source.uses[mates[0]].loop === row.loop) throw Error("wrong-mate");
      result.push({ sourceId: row.id, edgeId: row.edge, loopId: row.loop, startId: row.forward ? source.edges[edge].start : source.edges[edge].end, endId: row.forward ? source.edges[edge].end : source.edges[edge].start, nextId: row.next, prevId: row.prev, mateId: source.uses[mates[0]].id });
      cursor++;
      return true;
    },
    cancel() { cancelled = true; },
    take() { if (cancelled || consumed || cursor !== 12) throw Error("unavailable"); consumed = true; return result; }
  };
}

const source = makeSource();
const census = start(source);
assert.throws(() => census.take(), /unavailable/);
for (let i = 0; i < 12; i++) assert.equal(census.step(), true);
assert.equal(census.step(), false);
const records = census.take();
assert.equal(records.length, 12);
assert.equal(records[0].sourceId, "floor-coedge-0");
assert.deepEqual([records[0].startId, records[0].endId], ["7", "11"]);
assert.deepEqual(records.slice(0,3).map(x=>x.edgeId),fixture.assembly.firstRingEdgeLabels);
assert.deepEqual(records.slice(0,3).map(x=>[x.startId,x.endId]),[["7","11"],["11","9"],["9","7"]]);
for (const row of records) assert.equal(records.find(x => x.sourceId === row.mateId).mateId, row.sourceId);
assert.throws(() => census.take(), /unavailable/);
for (let n = 0; n <= 12; n++) { const plan = start(source); for (let i = 0; i < n; i++) plan.step(); plan.cancel(); assert.throws(() => plan.take(), /unavailable/); }
for (const mutate of [s => s.uses[0].next = "missing", s => s.uses[0].edge = "missing", s => s.uses[0].prev = s.uses[0].id, s => s.uses[0].forward = !s.uses[0].forward, s => s.uses[1].id = s.uses[0].id]) {
  const bad = structuredClone(source); mutate(bad);
  assert.throws(() => { const plan = start(bad); while (plan.step()) {} plan.take(); });
}
const points = tetra.topology.vertices.map(x => new Vector3(...x));
const sixVolume = tetra.topology.faces.reduce((sum, f) => sum + points[f.vertices[0]].dot(points[f.vertices[1]].clone().cross(points[f.vertices[2]])), 0);
assert.equal(sixVolume, 24);
console.log("12 source-ID ring reservations, mates, positive orientation and 13 cancellation boundaries passed");
