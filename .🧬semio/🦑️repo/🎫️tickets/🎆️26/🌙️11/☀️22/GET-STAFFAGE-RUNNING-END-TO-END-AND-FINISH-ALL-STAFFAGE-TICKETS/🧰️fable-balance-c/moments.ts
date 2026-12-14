/** 🧭️ Probes every pose and every clip (25 even times, or `--times <n>`) of the given assets for what the solver itself notes as unbalanced (forces or moments): `moments.ts [--times <n>] [--all] <asset json>…`. Prints the residual moment about z, the centre of mass and every support with its place and reaction; `--all` prints the balanced poses too. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import type { AssetDocument } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { EvaluationQuery } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🔗️contracts/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";

const args = process.argv.slice(2);
const all = args.includes("--all");
const at = args.indexOf("--times");
const times = at >= 0 ? Number(args[at + 1]) : 25;
for (const file of args.filter((arg, index) => !arg.startsWith("--") && (at < 0 || index !== at + 1))) {
  const asset = (JSON.parse(readFileSync(resolve(file), "utf8")) as AssetDocument).asset;
  const queries: { label: string; query: EvaluationQuery }[] = [
    ...asset.poses.map((pose) => ({ label: `pose ${pose.id}`, query: { kind: "pose", pose: pose.id } as EvaluationQuery })),
    ...asset.clips.flatMap((clip) => Array.from({ length: times }, (_, i) => ({ label: `clip ${clip.id}@${((clip.durationS * i) / (times - 1)).toFixed(3)}`, query: { kind: "clip", clip: clip.id, timeS: (clip.durationS * i) / (times - 1) } as EvaluationQuery }))),
  ];
  let red = 0;
  for (const { label, query } of queries) {
    const s = solveStructure(evaluate(asset, query));
    const supported = s.reactions.some((r) => r.active);
    const bad = supported && s.notes.some((note) => note.en.startsWith("Unbalanced"));
    if (bad) red++;
    if (bad || all) console.log(`${bad ? "✗" : "·"} ${asset.id} ${label}: mz ${s.residual.mzNm.toExponential(2)} mx ${s.residual.mxNm.toExponential(1)} f ${s.residual.fxN.toExponential(1)},${s.residual.fyN.toExponential(1)} com ${s.centreOfMass.x.toFixed(4)},${s.centreOfMass.y.toFixed(4)} m ${s.totalMassKg.toFixed(1)} | ${s.reactions.map((r) => `${r.anchor}@${r.at.x.toFixed(4)},${r.at.y.toFixed(4)}${r.active ? "" : "(off)"} ${r.fxN.toFixed(1)},${r.fyN.toFixed(1)}`).join(" ; ")}`);
  }
  console.log(`${asset.id}: ${queries.length} states, ${red} unbalanced`);
}
