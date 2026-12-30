import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
const captureDir = process.env.IFC_CAPTURE_DIR ?? fileURLToPath(new URL("./🗑️generated/", import.meta.url));
const web = createRequire(import.meta.url)("./🗑️generated/web-ifc-proof/web-ifc-api-node.js"),
  api = new web.IfcAPI();
await api.Init();
for (const [file, openingId, relationId, centre] of [["ifc-slab-rectangular-cut.ifc", 36, 37, [0, 0]], ["ifc-slab-rectangular-cut-mm.ifc", 53, 54, [1, 0.5]]]) {
  const model = api.OpenModel(await readFile(resolve(captureDir, file)));
  try {
    const host = api.GetLine(model, 21),
      opening = api.GetLine(model, openingId),
      rel = api.GetLine(model, relationId);
    assert.equal(host.constructor.name, "IfcSlab");
    assert.equal(rel.RelatingBuildingElement.value, 21);
    assert.equal(rel.RelatedOpeningElement.value, openingId);
    const placement = api.GetLine(model, opening.ObjectPlacement.value);
    assert.equal(placement.PlacementRelTo.value, host.ObjectPlacement.value);
    const axis = api.GetLine(model, placement.RelativePlacement.value),
      point = api.GetLine(model, axis.Location.value),
      factor = file.includes("-mm") ? 0.001 : 1;
    assert.ok(Math.abs(point.Coordinates[0].value * factor - centre[0]) < 1e-10);
    assert.ok(Math.abs(point.Coordinates[1].value * factor - centre[1]) < 1e-10);
    const mesh = api.GetFlatMesh(model, 21);
    assert.equal(mesh.geometries.size(), 1);
    const part = mesh.geometries.get(0),
      geo = api.GetGeometry(model, part.geometryExpressID);
    try {
      const vertices = api.GetVertexArray(geo.GetVertexData(), geo.GetVertexDataSize()),
        indices = api.GetIndexArray(geo.GetIndexData(), geo.GetIndexDataSize()),
        m = part.flatTransformation;
      const point = i => {
        const x = vertices[6 * i],
          y = vertices[6 * i + 1],
          z = vertices[6 * i + 2];
        return [0, 1, 2].map(n => m[n + 12] + x * m[n] + y * m[n + 4] + z * m[n + 8]);
      };
      if (file.includes("-mm")) {
        const points = Array.from(indices, point),
          low = [8.5, 5, -22],
          high = [11.5, 5.2, -18];
        console.log("bounds", [0, 1, 2].map(a => [Math.min(...points.map(p => p[a])), Math.max(...points.map(p => p[a]))]));
        for (let axis = 0; axis < 3; axis++) {
          assert.ok(Math.abs(Math.min(...points.map(p => p[axis])) - low[axis]) < 1e-5);
          assert.ok(Math.abs(Math.max(...points.map(p => p[axis])) - high[axis]) < 1e-5);
        }
      }
      let v = 0;
      for (let i = 0; i < indices.length; i += 3) {
        const [a, b, c] = [point(indices[i]), point(indices[i + 1]), point(indices[i + 2])];
        v += (a[0] * (b[1] * c[2] - b[2] * c[1]) + a[1] * (b[2] * c[0] - b[0] * c[2]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6;
      }
      assert.ok(Math.abs(Math.abs(v) - 2.2) < 1e-5, `volume ${v}`);
      console.log(JSON.stringify({
        file,
        volume: Math.abs(v),
        opening: openingId,
        relation: relationId,
        placement: placement.PlacementRelTo.value
      }));
    } finally {
      geo.delete();
    }
  } finally {
    api.CloseModel(model);
  }
}
api.Dispose();
