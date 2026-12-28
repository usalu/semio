/** 🧵 Prints how the silhouette rule draws slender solids of the body: per solid and view the number of stroke quads and the box of their union: `bun strokes-street-court-house.ts <scale> <id part>`. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { VIEWPOINTS, drawnFor, strokesOf, worldSolids } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const d = Number(process.argv[2]);
const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: d } } as never);
for (const solid of worldSolids(asset, state.bones as never, d, "body").filter((w) => w.id.includes(process.argv[3]!)).slice(0, 3))
  for (const view of VIEWPOINTS) {
    const rings = strokesOf(view, solid, drawnFor(asset, state as never, view, d));
    const pts = rings.flat();
    const widths = rings.map((r) => Math.min(Math.hypot(r[0]!.x - r[1]!.x, r[0]!.y - r[1]!.y), Math.hypot(r[1]!.x - r[2]!.x, r[1]!.y - r[2]!.y)));
    console.log(solid.id, view, rings.length, "box", Math.min(...pts.map((p) => p.x)).toFixed(3), Math.max(...pts.map((p) => p.x)).toFixed(3), Math.min(...pts.map((p) => p.y)).toFixed(3), Math.max(...pts.map((p) => p.y)).toFixed(3), "short side max", Math.max(...widths).toFixed(4));
  }
