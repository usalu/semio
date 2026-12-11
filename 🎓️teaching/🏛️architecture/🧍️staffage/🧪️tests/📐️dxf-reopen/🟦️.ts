/** 📐️ Subject of the DXF export: the owned `writeDxf` writes the model scene and hands the file to ezdxf (🐍️.py) as raw output; the projection states what the writer promises.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ./🐍️.py — the ezdxf oracle
 */
import { strict as assert } from "node:assert";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { snapLineweight, writeDxf } from "../../🔨️modules/📤️export/📐️dxf/🟦️.ts";
import { modelScene } from "../🧰️support/🧰️.ts";

const NOTE = "staffage walking-commuter walk-cycle t=0.3 dark-line plan 1:100 conventional-symbol";
const round = (value: number): number => Math.round(value * 1e6) / 1e6 + 0;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "header-note": { subject: () => ({ raw: writeDxf(modelScene(), NOTE), projection: { projectname: NOTE } }) },
    "version-units-audit": { subject: () => ({ raw: writeDxf(modelScene()), projection: { version: "AC1015", insunits: 6, measurement: 1, errors: [], fixes: [], layouts: ["Model", "Layout1"] } }) },
    "extents-layers-polylines-text": {
      subject: () => {
        const scene = modelScene();
        const points = scene.layers.flatMap((layer) => layer.polylines.flatMap((line) => line.points));
        const xs = points.map((point) => point.x);
        const ys = points.map((point) => point.y);
        return {
          raw: writeDxf(scene),
          projection: {
            extmin: [round(Math.min(...xs)), round(Math.min(...ys))],
            extmax: [round(Math.max(...xs)), round(Math.max(...ys))],
            bboxEqualsExtents: true,
            layers: Object.fromEntries(scene.layers.map((layer) => [layer.name, { aci: layer.aci, lineweight: snapLineweight(layer.lineweight) }])),
            polylines: scene.layers.flatMap((layer) => layer.polylines.map((line) => ({ layer: layer.name, closed: line.closed, points: line.points.map((point) => [round(point.x), round(point.y)]) }))),
            texts: [{ text: "1,80 m · 2,5 m²", height: 0.1 }],
          },
        };
      },
    },
    "empty-scene-and-refusals": {
      subject: () => {
        const empty = writeDxf({ units: "m", asset: "probe", timeS: 0, representation: { kind: "none" }, layers: [] });
        assert.throws(() => writeDxf({ ...modelScene(), units: "mm" as "m" }), /units/u);
        return { raw: empty, projection: { errors: [], snapped48: snapLineweight(48), snapped0: snapLineweight(0), refusesNonMetre: true } };
      },
    },
  },
});
