/** 🔎️ Prints the frames of the bones and the world boxes of the solids of a plant whose ids match: probe.ts <asset> <scale> <id pattern> */
import { readPlant, world, type Vec } from "../kit/🟦️.ts";
const [asset, scale = "50", pattern = "."] = process.argv.slice(2);
const plant = readPlant(asset!, {});
const r = (p: Vec) => p.map((x) => x.toFixed(2)).join(",");
const seen = new Set<string>();
const volume = plant.asset.volumes[scale as "50"] as { body: any[] };
for (const solid of volume.body) {
  if (!new RegExp(pattern, "u").test(solid.id)) continue;
  const frame = plant.frames[solid.bone]!;
  if (!seen.has(solid.bone)) { seen.add(solid.bone); console.log("bone", solid.bone, "o", r(frame.o), "u", r(frame.u), "v", r(frame.v)); }
  const points: Vec[] = (solid.vertices ?? solid.path ?? solid.sections?.flatMap((s: any) => [s.centre ?? s.at]) ?? []).filter(Boolean).map((p: Vec) => world(frame, p));
  const box = points.length === 0 ? "" : [0, 1, 2].map((d) => `${Math.min(...points.map((p) => p[d]!)).toFixed(2)}..${Math.max(...points.map((p) => p[d]!)).toFixed(2)}`).join(" ");
  console.log(" ", solid.id, solid.kind, solid.material, solid.role, solid.transform ? "T" : "", solid.repeat ? `x${solid.repeat.count}` : "", box);
}
console.log(volume.body.length, "solids");
