/** 🔎️ Prints, for evenly spaced times of a clip, the centre of mass and every support with its place and reaction: `inspect-clip.ts <asset json> <clip> <step s> [<from s> <to s>]`. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import type { AssetDocument } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";

const [file, clipId, step, from, to] = process.argv.slice(2) as [string, string, string, string?, string?];
const asset = (JSON.parse(readFileSync(resolve(file), "utf8")) as AssetDocument).asset;
const clip = asset.clips.find((candidate) => candidate.id === clipId)!;
for (let t = Number(from ?? 0); t <= Number(to ?? clip.durationS) + 1e-9; t += Number(step)) {
  const state = evaluate(asset, { kind: "clip", clip: clip.id, timeS: t });
  const s = solveStructure(state);
  console.log(`${t.toFixed(3)} com ${s.centreOfMass.x.toFixed(3)},${s.centreOfMass.y.toFixed(3)} res ${s.residual.fxN.toExponential(1)} | ${s.reactions.map((r) => `${r.anchor}@${r.at.x.toFixed(3)},${r.at.y.toFixed(3)}${r.active ? "" : "(off)"} ${r.fxN.toFixed(1)},${r.fyN.toFixed(1)}`).join(" ; ")}`);
}
