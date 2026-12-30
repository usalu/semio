/** 🏠 Independently checks the door and wall volumes in real browser-exported IFC. */
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const plan = require("./ifc-door-filling-browser.json");
const windowPlan = require("./ifc-window-filling-browser.json");
const web = require("./🗑️generated/web-ifc-proof/web-ifc-api-node.js");

function volume(api, model, product) {
  const mesh = api.GetFlatMesh(model, product);
  assert.equal(mesh.geometries.size(), 1);
  const instance = mesh.geometries.get(0);
  const shape = api.GetGeometry(model, instance.geometryExpressID);
  try {
    const positions = api.GetVertexArray(shape.GetVertexData(), shape.GetVertexDataSize());
    const indices = api.GetIndexArray(shape.GetIndexData(), shape.GetIndexDataSize());
    const matrix = instance.flatTransformation;
    assert.ok(positions.length > 0 && indices.length >= 36 && indices.length % 3 === 0);
    const point = index => {
      const [x, y, z] = positions.subarray(6 * index, 6 * index + 3);
      return [0, 1, 2].map(n => matrix[n + 12] + x * matrix[n] + y * matrix[n + 4] + z * matrix[n + 8]);
    };
    let integral = 0;
    for (let index = 0; index < indices.length; index += 3) {
      const [a, b, c] = [indices[index], indices[index + 1], indices[index + 2]].map(point);
      integral += (a[0] * (b[1] * c[2] - b[2] * c[1]) + a[1] * (b[2] * c[0] - b[0] * c[2]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6;
    }
    return { volume: Math.abs(integral), triangles: indices.length / 3 };
  } finally {
    shape.delete();
  }
}

async function check() {
  const api = new web.IfcAPI();
  await api.Init();
  const removed = process.argv.includes("--removed");
  const window = process.argv.includes("--window");
  const kind = window ? "window" : "door";
  const override = process.argv.find(arg => arg.startsWith("--file="))?.slice(7);
  const filename = "ifc-" + kind + "-filling" + (removed ? "-deleted" : "") + "-browser.ifc";
  const path = override ?? join(process.env.IFC_CAPTURE_DIR ?? join(__dirname, "🗑️generated"), filename);
  const model = api.OpenModel(new Uint8Array(readFileSync(path)));
  assert.ok(model >= 0);
  try {
    assert.equal(api.GetModelSchema(model), "IFC4X3_ADD2");
    const host = Number(plan.host), openingId = Number(plan.opening), voidId = Number(plan.voidRelation);
    const cut = api.GetLine(model, voidId);
    assert.deepEqual([cut.RelatingBuildingElement.value, cut.RelatedOpeningElement.value], [host, openingId]);
    const opening = api.GetLine(model, openingId);
    const containment = api.GetLine(model, Number(plan.containment));
    const panels = api.GetLineIDsWithType(model, window ? web.IFCWINDOW : web.IFCDOOR);
    const fills = api.GetLineIDsWithType(model, web.IFCRELFILLSELEMENT);
    assert.equal(panels.size(), removed ? 0 : 1);
    assert.equal(fills.size(), removed ? 0 : 1);
    assert.equal(containment.RelatingStructure.value, Number(plan.storey));
    const wall = volume(api, model, host);
    assert.ok(Math.abs(wall.volume - plan.wallVolume) < 1e-5);
    let panel;
    let panelVolume;
    if (!removed) {
      panel = panels.get(0);
      const element = api.GetLine(model, panel);
      const relation = api.GetLine(model, fills.get(0));
      const placement = api.GetLine(model, element.ObjectPlacement.value);
      assert.equal(element.Name.value, window ? windowPlan.name : plan.doorName);
      assert.deepEqual([relation.RelatingOpeningElement.value, relation.RelatedBuildingElement.value], [openingId, panel]);
      assert.equal(placement.PlacementRelTo.value, opening.ObjectPlacement.value);
      assert.deepEqual([element.OverallWidth.value, element.OverallHeight.value], [1, 1]);
      panelVolume = volume(api, model, panel);
      assert.ok(Math.abs(panelVolume.volume - (window ? windowPlan.panelVolume : plan.doorVolume)) < 1e-5);
      if (window) {
        const appearance = api.GetLineIDsWithType(model, web.IFCSTYLEDITEM);
        assert.equal(appearance.size(), 1);
        const item = api.GetLine(model, appearance.get(0));
        const surface = api.GetLine(model, item.Styles[0].value);
        const shading = api.GetLine(model, surface.Styles[0].value);
        const color = api.GetLine(model, shading.SurfaceColour.value);
        const [red, green, blue, alpha] = windowPlan.rgba;
        assert.deepEqual([color.Red.value, color.Green.value, color.Blue.value], [red, green, blue]);
        assert.ok(Math.abs(1 - shading.Transparency.value - alpha) < 1e-12);
        const shape = api.GetLine(model, element.Representation.value);
        const representation = api.GetLine(model, shape.Representations[0].value);
        assert.equal(item.Item.value, representation.Items[0].value);
      }
    }
    assert.deepEqual(containment.RelatedElements.map(row => row.value), removed ? [host] : [host, panel]);
    console.log(JSON.stringify({ host, opening: openingId, wall, kind, panel, panelVolume, removed }));
  } finally {
    api.CloseModel(model);
    api.Dispose();
  }
}

check().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
