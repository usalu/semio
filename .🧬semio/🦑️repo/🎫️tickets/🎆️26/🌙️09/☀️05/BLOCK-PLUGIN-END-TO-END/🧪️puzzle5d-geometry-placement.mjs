import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import lodash from "lodash";
import { Box2, Matrix4, Sphere, Quaternion, Vector2, Vector3 } from "three";

const fixture = JSON.parse(readFileSync("✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json", "utf8"));
const { presentation2d: board, presentation3d: model, representations, grips } = fixture.wire;
const bytes = new DataView(new ArrayBuffer(8));
const binary64 = ({ bits }) => {
  bytes.setBigUint64(0, BigInt(`0x${bits}`));
  return bytes.getFloat64(0);
};
const placement = fixture.placement;
assert.equal(board.shape, placement.shape);
assert.ok(Object.is(binary64(board.width), -0));
assert.equal(binary64(board.height), placement.height);
assert.equal(board.iconKind, placement.icon);
assert.equal(representations.find(row => row.url)?.url, placement.meshUrl);
assert.equal(grips[0].id, placement.gripId);
const rotation = new Quaternion(...model.orientation.map(binary64));
const scale = new Vector3(...model.scale.map(binary64));
assert.deepEqual(scale.toArray(), placement.scale);
const transform = new Matrix4().compose(new Vector3(), rotation, scale);
const transformed = new Vector3(...placement.meshPoint).applyMatrix4(transform);
for (const [index, coordinate] of transformed.toArray().entries()) {
  assert.ok(Math.abs(coordinate - placement.transformedMeshPoint[index]) < 1e-12);
}
console.log("Authored board placement and 3D mesh transform matched the Three.js reference");

const hostHalf = new Vector2(...placement.plannerFootprint.host).multiplyScalar(0.5);
const host = new Box2(hostHalf.clone().negate(), hostHalf);
const rawWidth = binary64(board.width);
const candidateHalf = new Vector2(rawWidth > 0 ? rawWidth : 48, binary64(board.height)).multiplyScalar(0.5);
const candidate = new Box2(candidateHalf.clone().negate(), candidateHalf);
const center = new Vector2(host.max.x + placement.plannerFootprint.gap - candidate.min.x, host.getCenter(new Vector2()).y);
assert.deepEqual(center.toArray(), placement.plannerFootprint.center);
assert.equal(candidate.clone().translate(center).min.x - host.max.x, placement.plannerFootprint.gap);
console.log("Planner rectangle placement preserved the specified board gap");

const trace = JSON.parse(readFileSync("🧰️framework/🔨️modules/🖱️ui/🎬️scene/🧪️tests/🧫️fixtures/🚚️board2d-scene-lanes/🔣️.json", "utf8")).traceShapes;
const authoredTraceRows = JSON.parse(trace.glyphCatalogsJson).nodeKinds.slice(4);
const referenceTrace = authoredTraceRows.map(row => {
  if (row.shape === "circle") {
    const sphere = new Sphere(new Vector3(), row.radius);
    return { kind: "circle", radius: sphere.radius };
  }
  const half = new Vector2(row.width || trace.kindSize, row.height).multiplyScalar(0.5);
  const size = new Box2(half.clone().negate(), half).getSize(new Vector2());
  return { kind: "rectangle", width: size.x, height: size.y };
});
assert.deepEqual(referenceTrace, trace.shapes.slice(4));
console.log("Board preview extents match centered Three.js reference geometry");

const lane = ["box", "marker", placement.meshUrl, "/missing.glb"];
const referenceSlots = (sources) => {
  const owners = lodash.groupBy(sources.flatMap((rows, index) =>
    rows.flatMap(row => row.url ? [{ url: row.url, shape: index + 1 }] : [])), "url");
  return lane.map((url, index) => {
    const shapes = lodash.uniq((owners[url] ?? []).map(owner => owner.shape));
    return index >= 2 && shapes.length === 1 ? shapes[0] : 0;
  });
};
assert.deepEqual(referenceSlots([representations]), placement.plannerFootprint.previewSlots);
assert.deepEqual(referenceSlots([representations, [{ url: placement.meshUrl }]]), placement.plannerFootprint.sharedMeshSlots);
console.log("Planner mesh slot ownership matched the Lodash reference for unique and shared assets");
