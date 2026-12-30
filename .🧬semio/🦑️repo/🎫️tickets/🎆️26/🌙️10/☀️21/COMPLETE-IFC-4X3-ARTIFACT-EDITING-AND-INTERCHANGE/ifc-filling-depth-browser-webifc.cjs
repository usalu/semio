/** 🧊 Measures native filling geometry exported by the browser using WebIFC. */
const assert = require("node:assert/strict");
const { readFile } = require("node:fs/promises");
const { join } = require("node:path");
const { IfcAPI } = require("./🗑️generated/web-ifc-proof/web-ifc-api-node.js");

async function inspect(api, kind, phase) {
  const name = "ifc-filling-depth-" + kind + "-" + phase + ".ifc";
  const model = api.OpenModel(await readFile(join(process.env.IFC_CAPTURE_DIR ?? join(__dirname, "🗑️generated"), name)));
  try {
    const line = id => api.GetLine(model, id);
    const window = kind === "window";
    const fillingId = window ? 49 : 45;
    const relationId = window ? 50 : 46;
    const panel = api.GetFlatMesh(model, fillingId).geometries.get(0);
    const geometry = api.GetGeometry(model, panel.geometryExpressID);
    const vertices = api.GetVertexArray(geometry.GetVertexData(), geometry.GetVertexDataSize());
    const min = [Infinity, Infinity, Infinity], max = [-Infinity, -Infinity, -Infinity];
    for (let vertex = 0; vertex < vertices.length; vertex += 6) {
      for (let axis = 0; axis < 3; axis++) {
        min[axis] = Math.min(min[axis], vertices[vertex + axis]);
        max[axis] = Math.max(max[axis], vertices[vertex + axis]);
      }
    }
    const extents = max.map((bound, axis) => bound - min[axis]).sort((a, b) => a - b);
    assert.deepEqual([line(34).RelatingBuildingElement.value, line(34).RelatedOpeningElement.value], [21, 33]);
    assert.deepEqual([line(relationId).RelatingOpeningElement.value, line(relationId).RelatedBuildingElement.value], [33, fillingId]);
    assert.equal(line(fillingId).ObjectPlacement.value, 37);
    if (window) assert.equal(line(44).Transparency.value, 0.65);
    const thickness = line(40).YDim.value;
    assert.ok(extents.every((extent, index) => Math.abs(extent - [thickness, 1, 1][index]) < 1e-6));
    return { thickness, extents, placement: Array.from(panel.flatTransformation), fillingId, relationId };
  } finally {
    api.CloseModel(model);
  }
}

async function verify() {
  const api = new IfcAPI();
  await api.Init();
  for (const kind of ["door", "window"]) {
    const before = await inspect(api, kind, "before");
    const after = await inspect(api, kind, "after");
    assert.equal(before.thickness, kind === "window" ? 0.03 : 0.05);
    assert.equal(after.thickness, 0.18);
    assert.deepEqual(after.placement, before.placement);
    console.log(JSON.stringify({ kind, before: before.extents, after: after.extents, unchanged: [21, 33, 37, after.fillingId, after.relationId] }));
  }
}
verify().catch(error => { console.error(error); process.exitCode = 1; });
