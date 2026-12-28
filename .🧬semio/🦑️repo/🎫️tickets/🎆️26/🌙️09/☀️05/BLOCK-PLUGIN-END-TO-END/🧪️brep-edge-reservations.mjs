import assert from "node:assert/strict";
import Ajv from "ajv";
import { Vector3 } from "three";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const dir = dirname(fileURLToPath(import.meta.url));
const fixture = JSON.parse(readFileSync(join(dir, "🧫️brep-edge-reservations.json"), "utf8"));
const solid = JSON.parse(readFileSync("✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-solid/🔣️.json", "utf8"));
const schema = JSON.parse(readFileSync(join(dir, "🧬️brep-edge-reservations.schema.json"), "utf8"));
assert.ok(new Ajv().validate(schema, fixture));

function preflight(f, cancelAfter = Infinity) {
  const allLabels = [...f.vertexLabels, ...f.edgeLabels].map(BigInt);
  if (new Set(allLabels.map(String)).size !== allLabels.length) throw Error("duplicate-label");
  let work = 0;
  const turn = () => { if (work++ === cancelAfter) throw Error("cancelled"); };
  const edges = f.edges.map(([a, b]) => { turn(); if (a === b || a >= f.vertexLabels.length || b >= f.vertexLabels.length) throw Error("missing-endpoint"); return [a, b]; });
  const incidence = Array.from({ length: edges.length }, () => []);
  for (const [face, cycle] of f.faceCycles.entries()) {
    const ring = cycle.map(ref => { turn(); const id = ref < 0 ? -ref - 1 : ref; if (!edges[id]) throw Error("missing-edge"); const edge = edges[id]; incidence[id].push(ref < 0 ? -1 : 1); return ref < 0 ? [edge[1], edge[0]] : edge; });
    if (ring.some((edge, i) => edge[1] !== ring[(i + 1) % ring.length][0])) throw Error("unclosed-cycle");
    assert.deepEqual(ring.map(edge => edge[0]), solid.topology.faces[face].vertices);
  }
  if (incidence.some(x => x.length !== 2 || x[0] + x[1] !== 0)) throw Error("open-or-inconsistent-shell");
  return { vertices: f.vertexLabels.length, edges: edges.length, coedges: incidence.flat().length, loops: f.faceCycles.length };
}
assert.deepEqual(preflight(fixture), fixture.expected);
function lineParameters(origin, direction, points) {
  const dd = direction.dot(direction);
  if (!Number.isFinite(dd) || dd <= 0) throw Error("degenerate-line");
  return points.map(p => Math.max(-1e6, Math.min(1e6, p.clone().sub(origin).dot(direction) / dd)));
}
const points = solid.topology.vertices.map(point => new Vector3(...point));
for (const [a, b] of fixture.edges) {
  const direction = points[b].clone().sub(points[a]);
  assert.deepEqual(lineParameters(points[a], direction, [points[a], points[b]]), [0, 1]);
  assert.deepEqual(lineParameters(points[a], direction, [points[b], points[a]]), [1, 0]);
}
assert.deepEqual(lineParameters(new Vector3(), new Vector3(1, 0, 0), [new Vector3(-2e6, 0, 0), new Vector3(2e6, 0, 0)]), [-1e6, 1e6]);
assert.throws(() => lineParameters(new Vector3(), new Vector3(), [new Vector3()]), /degenerate-line/);
const absent = structuredClone(fixture); absent.edges[0][0] = 4;
assert.throws(() => preflight(absent), /missing-endpoint/);
const broken = structuredClone(fixture); broken.faceCycles[0][0] = -1;
assert.throws(() => preflight(broken), /unclosed-cycle/);
for (let turn = 0; turn < 18; turn++) assert.throws(() => preflight(fixture, turn), /cancelled/);
console.log("Ajv and Three.js: asymmetric endpoints, native line domain, reversal, degeneracy and 18 cancellation boundaries passed");
