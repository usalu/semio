/** 📐️ Prints the product's volume measurements (`measureVolumes`) of the candidate document of this folder: `bun measure-twin-cantilever-house.ts <scale> [rule] [name filter]`; `bun measure-twin-cantilever-house.ts <scale> print <drawn denominator>` prints the print suitability; `bun measure-twin-cantilever-house.ts <scale> cut [drawing]` prints per drawn cut shape how far it lies from the cut of the body volume. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { measureVolumes } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";

import { DEFAULT_PRINT_PROFILE, measureSuitability } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";

const [scale, rule, filter] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
if (rule === "structure") {
  const { evaluate } = await import("../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts");
  const { solveStructure } = await import("../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts");
  const state = evaluate(asset as never, { kind: "pose", pose: filter ?? asset.presentation.defaultPose } as never, { kind: "scale", scale: { denominator: Number(scale) } } as never);
  const r = solveStructure(state) as any;
  console.log("mass", r.totalMassKg, "com", JSON.stringify(r.centreOfMass), "residual", JSON.stringify(r.residual));
  console.log("reactions", JSON.stringify(r.reactions));
  for (const [id, j] of Object.entries(r.joints)) console.log("joint", id, JSON.stringify(j));
  for (const [id, m] of Object.entries(r.members) as any) console.log("member", id, "stations", m.stations.length, "first", JSON.stringify(m.stations[0]), "deflection", JSON.stringify(m.deflection?.at(-1) ?? null));
  for (const n of r.notes) console.log("note", n.en);
  process.exit(0);
}
if (rule === "cut") {
  const R = "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/";
  const { evaluateDrawing } = await import(`${R}🧮️evaluation/🟦️.ts`);
  const { CUT, cutLoops, project, worldSolids } = await import(`${R}🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts`);
  const { planOf, drawingsOf } = await import(`${R}🎨️depiction/🏛️drawing/🟦️.ts`);
  const { distanceToRegion, measureCutAgreement } = await import(`${R}🎨️depiction/🏛️drawing/📏️agreement/🟦️.ts`);
  const mm = Number(scale) / 1000;
  for (const drawing of drawingsOf(asset.representations[scale]) as any[]) {
    if (drawing.section === undefined || (filter !== undefined && drawing.id !== filter)) continue;
    const plan = planOf(asset as never, Number(scale), drawing.id);
    const state = evaluateDrawing(plan.asset, { kind: "pose", pose: asset.presentation.defaultPose } as never, { kind: "scale", scale: { denominator: Number(scale) } } as never) as any;
    const groups = (worldSolids(asset as never, state.bones, Number(scale), "body") as any[]).map((solid) => cutLoops(solid, CUT[drawing.viewpoint].axis, drawing.section.plane).map((loop: number[][]) => loop.map((q) => project(drawing.viewpoint, q[0]!, q[1]!, q[2]!)))).filter((loops) => loops.length > 0);
    const a = measureCutAgreement(asset as never, Number(scale), drawing.id);
    console.log(`${drawing.id} plane ${drawing.section.plane}: outside ${a.outsideMm.toFixed(2)} mm, uncovered ${a.uncoveredMm.toFixed(2)} mm, agrees ${a.agrees}`);
    for (const cut of state.shapes[drawing.viewpoint].filter((shape: any) => shape.shape.cut === true)) {
      let worst = { d: 0, x: 0, y: 0 };
      for (const ring of cut.rings) for (const p of ring) { const d = distanceToRegion(p, groups) / mm; if (d > worst.d) worst = { d, x: p.x, y: p.y }; }
      if (worst.d > 0.2) console.log(`  ${cut.shape.id}: ${worst.d.toFixed(2)} mm at (${worst.x.toFixed(3)}, ${worst.y.toFixed(3)})`);
    }
  }
  process.exit(0);
}
if (rule === "print") {
  const s = measureSuitability(asset as never, asset.representations[scale] as never, Number(filter), DEFAULT_PRINT_PROFILE);
  console.log(`1:${scale} drawn at 1:${filter}: suitable ${s.suitable}, feature ${s.minFeatureMm}, gap ${s.minGapMm}, stroke ${s.minStrokeMm}`);
  for (const v of s.violations) console.log(JSON.stringify(v));
  process.exit(0);
}
for (const m of measureVolumes(asset as never, { scale: Number(scale), ...(rule === undefined ? {} : { rules: [rule] }) } as never))
  if (filter === undefined || m.name.includes(filter)) console.log(`${m.ok ? " " : "!"} ${m.rule} ${m.list ?? ""} ${m.name} = ${Number(m.value.toFixed(4))} (${m.bound} ${m.limit > 1e300 ? "-" : Number(m.limit.toFixed(4))})`);
