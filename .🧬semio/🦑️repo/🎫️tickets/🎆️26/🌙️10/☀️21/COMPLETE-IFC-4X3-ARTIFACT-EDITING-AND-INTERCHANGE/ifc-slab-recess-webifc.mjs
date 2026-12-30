/** 📐 Verifies native top recesses in metre and rotated millimetre models using WebIFC. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { measureWebIfcFlatMeshVolume } from "./ifc-webifc-flat-mesh-volume.mjs";

const captures = process.env.IFC_CAPTURE_DIR ?? fileURLToPath(new URL("./🗑️generated/", import.meta.url));
const metric = JSON.parse(await readFile(new URL("./ifc-slab-recess-mm-case.json", import.meta.url), "utf8"));
const web = createRequire(import.meta.url)("./🗑️generated/web-ifc-proof/web-ifc-api-node.js");
const api = new web.IfcAPI();
await api.Init();
const cases = [
  { file: "recess.ifc", hostId: 21, count: 2, position: [1, 0, 0.1], cutterDepth: 0.12, volume: 2.1 },
  { file: "recess-mm.ifc", hostId: metric.host, count: 1,
    position: [metric.recessPositionM.x * 1000, metric.recessPositionM.y * 1000, metric.nativeBottomMm],
    cutterDepth: metric.nativeCutterDepthMm, volume: metric.remainingVolumeM3 },
];
try {
  for (const trial of cases) {
    const model = api.OpenModel(await readFile(join(captures, "ifc-slab-recess", trial.file)));
    try {
      const host = api.GetLine(model, trial.hostId);
      const ids = api.GetLineIDsWithType(model, web.IFCRELVOIDSELEMENT);
      assert.equal(ids.size(), trial.count);
      const matching = [];
      for (let i = 0; i < ids.size(); i++) {
        const relation = api.GetLine(model, ids.get(i));
        assert.equal(relation.RelatingBuildingElement.value, trial.hostId);
        const opening = api.GetLine(model, relation.RelatedOpeningElement.value);
        if (opening.PredefinedType.value === "RECESS") matching.push(opening);
      }
      assert.equal(matching.length, 1);
      const opening = matching[0];
      const placement = api.GetLine(model, opening.ObjectPlacement.value);
      assert.equal(placement.PlacementRelTo.value, host.ObjectPlacement.value);
      const axis = api.GetLine(model, placement.RelativePlacement.value);
      const point = api.GetLine(model, axis.Location.value);
      const shape = api.GetLine(model, opening.Representation.value);
      const body = api.GetLine(model, shape.Representations[0].value);
      const solid = api.GetLine(model, body.Items[0].value);
      const position = point.Coordinates.map(value => value.value);
      assert.deepEqual(position, trial.position);
      assert.ok(Math.abs(solid.Depth.value - trial.cutterDepth) < 1e-9);
      const volume = measureWebIfcFlatMeshVolume(api, model, trial.hostId);
      assert.ok(Math.abs(volume - trial.volume) < 1e-5, "Unexpected volume: " + volume);
      console.log(JSON.stringify({ file: trial.file, volume, position, cutterDepth: solid.Depth.value, relations: ids.size() }));
    } finally { api.CloseModel(model); }
  }
} finally { api.Dispose(); }
