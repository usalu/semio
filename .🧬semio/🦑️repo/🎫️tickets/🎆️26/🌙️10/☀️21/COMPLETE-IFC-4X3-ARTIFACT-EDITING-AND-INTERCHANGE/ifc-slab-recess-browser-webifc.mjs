import assert from "node:assert/strict";
import { measureWebIfcFlatMeshVolume } from "./ifc-webifc-flat-mesh-volume.mjs";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const directory=dirname(fileURLToPath(import.meta.url)),web=createRequire(import.meta.url)("./🗑️generated/web-ifc-proof/web-ifc-api-node.js"),api=new web.IfcAPI();
await api.Init();
const captures = process.env.IFC_CAPTURE_DIR ?? join(directory, "🗑️generated");
async function inspect(suffix, types, remainingVolume) {
  const model = api.OpenModel(await readFile(join(captures, "ifc-slab-recess-browser" + suffix + ".ifc")));
  try {
    const host = api.GetLine(model, 21), relations = api.GetLineIDsWithType(model, web.IFCRELVOIDSELEMENT);
    assert.equal(relations.size(), types.length);
    const cuts = [];
    for (let index = 0; index < relations.size(); index++) {
      const relationId = relations.get(index), relation = api.GetLine(model, relationId);
      assert.equal(relation.RelatingBuildingElement.value, 21);
      const openingId = relation.RelatedOpeningElement.value, opening = api.GetLine(model, openingId);
      const type = opening.PredefinedType.value;
      const placement = api.GetLine(model, opening.ObjectPlacement.value);
      assert.equal(placement.PlacementRelTo.value, host.ObjectPlacement.value);
      if (type !== "RECESS") {
        cuts.push({ relationId, openingId, type });
        continue;
      }
      const axis = api.GetLine(model, placement.RelativePlacement.value);
      const point = api.GetLine(model, axis.Location.value);
      const shape = api.GetLine(model, opening.Representation.value);
      const body = api.GetLine(model, shape.Representations[0].value);
      const solid = api.GetLine(model, body.Items[0].value);
      const bottom = point.Coordinates[2].value, cutterDepth = solid.Depth.value;
      assert.ok(Math.abs(bottom - 0.1) < 1e-9);
      assert.ok(Math.abs(cutterDepth - 0.12) < 1e-9);
      cuts.push({ relationId, openingId, type, bottom, cutterDepth });
    }
    assert.deepEqual(cuts.map(cut => cut.type).sort(), types.toSorted());
    const volume = measureWebIfcFlatMeshVolume(api, model, 21);
    assert.ok(Math.abs(volume - remainingVolume) < 1e-5, "Unexpected volume: " + volume);
    return { cuts, volume };
  } finally { api.CloseModel(model); }
}

try {
  const recess = await inspect("", ["RECESS"], 2.3);
  const two = await inspect("-two", ["RECESS", "OPENING"], 2.1);
  const removed = await inspect("-removed", ["OPENING"], 2.2);
  assert.deepEqual(two.cuts.find(cut => cut.type === "RECESS"), recess.cuts[0]);
  assert.deepEqual(two.cuts.find(cut => cut.type === "OPENING"), removed.cuts[0]);
  console.log(JSON.stringify({ hostId: 21, recess, two, removed }));
} finally { api.Dispose(); }
