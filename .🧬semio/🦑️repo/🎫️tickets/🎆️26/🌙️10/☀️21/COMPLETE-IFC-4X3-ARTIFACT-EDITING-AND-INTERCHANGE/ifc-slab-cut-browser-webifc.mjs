/** 📏 Measures the full native slab and its through-cut from the actual browser exports. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const web = createRequire(import.meta.url)("./🗑️generated/web-ifc-proof/web-ifc-api-node.js");
const directory = dirname(fileURLToPath(import.meta.url));
const captures = process.env.IFC_CAPTURE_DIR ?? join(directory, "🗑️generated");
const plan = JSON.parse(await readFile(join(directory, "ifc-slab-cut-browser.json"), "utf8"));
const hostId = Number(plan.host);
const api = new web.IfcAPI();
await api.Init();

function meshVolume(model) {
  const mesh = api.GetFlatMesh(model, hostId);
  assert.equal(mesh.geometries.size(), 1);
  const part = mesh.geometries.get(0);
  const geometry = api.GetGeometry(model, part.geometryExpressID);
  try {
    const vertices = api.GetVertexArray(geometry.GetVertexData(), geometry.GetVertexDataSize());
    const indices = api.GetIndexArray(geometry.GetIndexData(), geometry.GetIndexDataSize());
    const matrix = part.flatTransformation;
    const point = index => {
      const [x, y, z] = vertices.subarray(6 * index, 6 * index + 3);
      return [0, 1, 2].map(axis => matrix[axis + 12] + x * matrix[axis] + y * matrix[axis + 4] + z * matrix[axis + 8]);
    };
    let volume = 0;
    for (let index = 0; index < indices.length; index += 3) {
      const [a, b, c] = [indices[index], indices[index + 1], indices[index + 2]].map(point);
      volume += (a[0] * (b[1] * c[2] - b[2] * c[1]) + a[1] * (b[2] * c[0] - b[0] * c[2]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6;
    }
    return { volume: Math.abs(volume), triangles: indices.length / 3 };
  } finally {
    geometry.delete();
  }
}

async function inspect(phase, expectedCount) {
  const file = join(captures, "ifc-native-slab-" + phase + ".ifc");
  const model = api.OpenModel(await readFile(file));
  try {
    const slab = api.GetLine(model, hostId);
    assert.equal(slab.constructor.name, "IfcSlab");
    const voids = api.GetLineIDsWithType(model, web.IFCRELVOIDSELEMENT);
    assert.equal(voids.size(), expectedCount);
    const openings = [];
    for (let index = 0; index < voids.size(); index++) {
      const relationId = voids.get(index), relation = api.GetLine(model, relationId);
      assert.equal(relation.RelatingBuildingElement.value, hostId);
      const openingId = relation.RelatedOpeningElement.value, opening = api.GetLine(model, openingId);
      assert.equal(opening.constructor.name, "IfcOpeningElement");
      const placement = api.GetLine(model, opening.ObjectPlacement.value);
      assert.equal(placement.PlacementRelTo.value, slab.ObjectPlacement.value);
      const axis = api.GetLine(model, placement.RelativePlacement.value);
      const point = api.GetLine(model, axis.Location.value);
      openings.push({ openingId, relationId, x: point.Coordinates[0].value, y: point.Coordinates[1].value });
    }
    return { ...meshVolume(model), openings };
  } finally {
    api.CloseModel(model);
  }
}

try {
  if (process.argv.includes("--multicut")) {
    const cuts = JSON.parse(await readFile(join(directory, "ifc-slab-multicut-browser.json"), "utf8"));
    const after = await inspect("two-cuts", 2);
    const centres = after.openings.map(({ x, y }) => [x, y]).sort((a, b) => a[0] - b[0]);
    assert.deepEqual(centres, [[cuts.firstX, cuts.y], [cuts.secondX, cuts.y]]);
    assert.ok(Math.abs(after.volume - cuts.remainingVolumeM3) < 1e-5);
    console.log(JSON.stringify({ hostId, after }));
  } else {
    const before = await inspect("before", 0), after = await inspect("after", 1);
    const expectedFull = plan.slab.length * plan.slab.thickness * plan.slab.height;
    assert.ok(Math.abs(before.volume - expectedFull) < 1e-5);
    assert.ok(Math.abs(after.volume - plan.remainingVolumeM3) < 1e-5);
    if (process.argv.includes("--removed")) {
      const removed = await inspect("removed", 0);
      assert.ok(Math.abs(removed.volume - expectedFull) < 1e-5);
      assert.equal(removed.triangles, before.triangles);
      console.log(JSON.stringify({ hostId, before, after, removed }));
    } else console.log(JSON.stringify({ hostId, before, after }));
  }
} finally {
  api.Dispose();
}
