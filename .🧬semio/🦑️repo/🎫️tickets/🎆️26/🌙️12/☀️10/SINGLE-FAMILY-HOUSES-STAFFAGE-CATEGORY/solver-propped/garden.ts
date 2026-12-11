/** 🏡️ Solves the garden-veranda candidate with the anchor `pipe-prop` moved to its real bone `cantilever` (same world point) and prints reactions, clamp moment and deflection per pose: `garden.ts [<asset.json>]`. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";

const file = process.argv[2] ?? join(import.meta.dir, "../assets/garden-veranda-house/🔣️.json");
const asset = JSON.parse(readFileSync(file, "utf8")).asset;
const prop = asset.anchors.find((a: { id: string }) => a.id === "pipe-prop");
const origin = asset.rig.bones.find((b: { id: string }) => b.id === "cantilever");
console.log("pipe-prop before", prop.bone, prop.x, prop.y, prop.z);
if (prop.bone !== "cantilever") {
  prop.x -= origin.x;
  prop.bone = "cantilever";
}
console.log("pipe-prop now", prop.bone, prop.x, prop.y, prop.z, "cantilever length", origin.lengthM);
const r = (x: number, d = 3): number => Math.round(x * 10 ** d) / 10 ** d;
for (const pose of ["self-weight", "live-load"]) {
  const result = solveStructure(evaluate(asset, { kind: "pose", pose } as never, { kind: "scale", scale: { denominator: 100 } } as never));
  const member = result.members["cantilever"]!;
  const line = member.deflection;
  const joint = result.joints["cantilever"]!;
  console.log(pose, {
    reactionsKN: result.reactions.map((x) => [x.anchor, r(x.fyN / 1000, 1)]),
    clampMomentKNm: r(joint.momentNm / 1000, 1),
    clampShearKN: r(joint.shearN / 1000, 1),
    maxSaggingKNm: r(Math.max(...member.stations.map((s) => s.momentNm)) / 1000, 1),
    tipDeflectionMm: line ? r(line.at(-1)!.y * 1000, 4) : null,
    maxDeflectionMm: line ? r(Math.min(...line.map((p) => p.y)) * 1000, 4) : null,
    propDeflectionMm: line ? r(line.reduce((b, p) => (Math.abs(p.x - 4.8) < Math.abs(b.x - 4.8) ? p : b)).y * 1000, 6) : null,
    residualN: [r(result.residual.fxN, 3), r(result.residual.fyN, 3), r(result.residual.mzNm, 3)],
  });
}
