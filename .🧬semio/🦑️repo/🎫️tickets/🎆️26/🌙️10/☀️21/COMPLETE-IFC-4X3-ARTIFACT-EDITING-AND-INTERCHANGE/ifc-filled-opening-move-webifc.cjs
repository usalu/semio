/** 📐 Proves that an IFC window follows its opening in world space. */
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const plan = require("./ifc-filled-opening-move-browser.json");
const web = require("./🗑️generated/web-ifc-proof/web-ifc-api-node.js");

function inspect(api, file) {
  const model = api.OpenModel(new Uint8Array(readFileSync(file)));
  assert.ok(model >= 0);
  try {
    assert.equal(api.GetModelSchema(model), "IFC4X3_ADD2");
    const single = schema => {
      const rows = api.GetLineIDsWithType(model, schema);
      assert.equal(rows.size(), 1);
      return api.GetLine(model, rows.get(0));
    };
    const opening = single(web.IFCOPENINGELEMENT);
    const window = single(web.IFCWINDOW);
    const voidRelation = single(web.IFCRELVOIDSELEMENT);
    const fill = single(web.IFCRELFILLSELEMENT);
    const parent = api.GetLine(model, opening.ObjectPlacement.value);
    const child = api.GetLine(model, window.ObjectPlacement.value);
    assert.deepEqual([voidRelation.expressID, voidRelation.RelatingBuildingElement.value, voidRelation.RelatedOpeningElement.value], [Number(plan.voidRelation), Number(plan.host), Number(plan.opening)]);
    assert.deepEqual([fill.RelatingOpeningElement.value, fill.RelatedBuildingElement.value], [opening.expressID, window.expressID]);
    assert.equal(child.PlacementRelTo.value, parent.expressID);
    const placement = api.GetLine(model, parent.RelativePlacement.value);
    const point = api.GetLine(model, placement.Location.value);
    assert.equal(point.expressID, Number(plan.point));
    const mesh = api.GetFlatMesh(model, window.expressID);
    assert.equal(mesh.geometries.size(), 1);
    const instance = mesh.geometries.get(0);
    return {
      identity: [window.expressID, fill.expressID, parent.expressID, child.expressID],
      origin: point.Coordinates.map(value => value.value),
      matrix: Array.from(instance.flatTransformation),
    };
  } finally {
    api.CloseModel(model);
  }
}

async function check() {
  const api = new web.IfcAPI();
  await api.Init();
  try {
    const prior = inspect(api, process.argv[2] ?? join(process.env.IFC_CAPTURE_DIR ?? join(__dirname, "🗑️generated"), "ifc-filled-opening-before-move.ifc"));
    const next = inspect(api, process.argv[3] ?? join(process.env.IFC_CAPTURE_DIR ?? join(__dirname, "🗑️generated"), "ifc-filled-opening-after-move.ifc"));
    assert.deepEqual(next.identity, prior.identity);
    const destination = [plan.position.x, plan.position.y, plan.position.z];
    assert.deepEqual(next.origin, destination);
    assert.deepEqual(next.matrix.slice(0, 12), prior.matrix.slice(0, 12));
    const displacement = next.matrix.slice(12, 15).map((value, axis) => value - prior.matrix[12 + axis]);
    assert.ok(Math.abs(displacement[0] - (plan.position.x - prior.origin[0])) < 1e-6);
    assert.ok(Math.abs(displacement[1]) < 1e-6 && Math.abs(displacement[2]) < 1e-6);
    console.log(JSON.stringify({ retained: next.identity, displacement }));
  } finally {
    api.Dispose();
  }
}

check().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
