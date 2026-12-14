/** 🧵️ How the guard compares the slender solids of a person: `bun slender.ts <id|file.json> <scale> [solid id filter]` prints per slender solid and view whether the reference is the solid itself (its triangles: a filled `loft` shape of its bone draws its body) or strokes, with the number of stroke segments, the width followed and the box of the reference. Run it through `run.sh` of lane A.
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts — `strokesOf`, `drawsBody` */
import { readDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { VIEWPOINTS, drawnFor, strokeDrawings, strokesOf, worldSolids } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const [name, scaleArg, pick] = process.argv.slice(2) as string[];
const asset = readDoc(name!).doc.asset;
const scale = Number(scaleArg);
const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: scale } } as never);
const solids = (worldSolids(asset, state.bones as never, scale) as any[]).filter((w) => w.texture !== true);
for (const solid of solids.filter((w) => w.slender === true && (pick === undefined || w.id.includes(pick))))
  for (const view of VIEWPOINTS) {
    const drawn = strokeDrawings(view, solids, drawnFor(asset, state as never, view, scale));
    const rings = strokesOf(view, solid, drawn) as { x: number; y: number }[][];
    const body = rings.length > 0 && rings.every((ring) => ring.length === 3);
    const points = rings.flat();
    const widths = body ? [] : rings.map((ring) => Math.hypot(ring[0]!.x - ring[3]!.x, ring[0]!.y - ring[3]!.y));
    console.log(`${solid.id}@${solid.bone} 1:${scale} ${view}: ${body ? `the solid itself (${rings.length} triangles)` : `${rings.length} strokes of width ${(Math.max(0, ...widths) * 1000).toFixed(1)} mm`}, box x ${Math.min(...points.map((p) => p.x)).toFixed(3)}..${Math.max(...points.map((p) => p.x)).toFixed(3)} y ${Math.min(...points.map((p) => p.y)).toFixed(3)}..${Math.max(...points.map((p) => p.y)).toFixed(3)}`);
  }
