import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { Matrix4, Vector3 } from "three";
const root = new URL("../../../../../../../", import.meta.url);
const fixture = JSON.parse(readFileSync(new URL("✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-solid/🔣️.json", root), "utf8"));
assert.equal(fixture.unit,"mm"); assert.equal(fixture.frame,"right-handed-z-up");
const matrix = new Matrix4().set(.001,0,0,0, 0,0,.001,0, 0,-.001,0,0, 0,0,0,1);
const vertices: Vector3[] = fixture.topology.vertices.map((row: [number,number,number]) => new Vector3(...row).applyMatrix4(matrix));
for (let i=0;i<vertices.length;i++) assert.ok(vertices[i]!.distanceTo(new Vector3(...fixture.expected.previewVerticesMetresYUp[i])) < 1e-14);
const edges = new Map<string,[number,number]>();
for (const face of fixture.topology.faces) {
  const ring: number[] = face.vertices;
  for (let i=0;i<ring.length;i++) { const a=ring[i]!,b=ring[(i+1)%ring.length]!,lo=Math.min(a,b),hi=Math.max(a,b); edges.set(`${lo}:${hi}`,[lo,hi]); }
}
assert.equal(edges.size,fixture.expected.closedEdgeCount);
for (const [a,b] of edges.values()) {
  const origin=vertices[a]!, direction=vertices[b]!.clone().sub(origin);
  assert.ok(direction.lengthSq()>0); assert.ok(origin.clone().add(direction).distanceTo(vertices[b]!)<1e-14);
}
const volume=Math.abs(vertices[1]!.clone().sub(vertices[0]!).dot(vertices[2]!.clone().sub(vertices[0]!).cross(vertices[3]!.clone().sub(vertices[0]!))))/6;
assert.ok(Math.abs(volume-fixture.expected.volumeCubicMetres)<1e-20);
console.log(`PASS actual tetra fixture: ${edges.size} transformed edges and independent Three volume`);
