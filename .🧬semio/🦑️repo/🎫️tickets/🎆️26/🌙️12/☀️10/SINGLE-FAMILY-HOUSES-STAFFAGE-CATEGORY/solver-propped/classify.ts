/** 🔎️ Lists every catalog pose the solver marks Unbalanced with residual, active supports and applied loads: `classify.ts <out.json>`. */
import { readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";

const root = join(import.meta.dir, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog");
const files: string[] = [];
const walk = (dir: string): void => {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) walk(path);
    else if (name === "🔣️.json") files.push(path);
  }
};
walk(root);
const r = (x: number): number => Math.round(x * 100) / 100;
const out: Record<string, unknown> = {};
for (const file of files.sort()) {
  const asset = JSON.parse(readFileSync(file, "utf8")).asset;
  if (!asset?.structure || !asset?.rig) continue;
  for (const pose of (asset.poses ?? []) as { id: string }[]) {
    try {
      const res = solveStructure(evaluate(asset, { kind: "pose", pose: pose.id } as never, { kind: "scale", scale: { denominator: 100 } } as never));
      if (!res.notes.some((n) => /Unbalanced|Unsupported/.test(n.en))) continue;
      const anchors = new Map<string, { support?: string; kind: string; bone: string }>(asset.anchors.map((a: { id: string; support?: string; kind: string; bone: string }) => [a.id, a]));
      out[`${asset.id}/${pose.id}`] = {
        residual: Object.fromEntries(Object.entries(res.residual).map(([k, v]) => [k, r(v as number)])),
        weightN: r(res.segmentWeights.reduce((a, f) => a - f.fyN, 0)),
        active: res.reactions.filter((x) => x.active).map((x) => `${x.anchor}:${anchors.get(x.anchor)?.support ?? anchors.get(x.anchor)?.kind}@${anchors.get(x.anchor)?.bone}(${r(x.at.x)},${r(x.at.y)},${r(x.z)}) f=${r(x.fxN)},${r(x.fyN)},${r(x.fzN)}`),
        inactive: res.reactions.filter((x) => !x.active).map((x) => x.anchor),
        loads: res.applied.map((a) => `${a.id}:${r(a.fxN)},${r(a.fyN)},${r(a.fzN)}`),
        flags: res.notes.map((n) => n.en).filter((n) => /Unbalanced|Unsupported|Collinear/.test(n)).map((n) => n.slice(0, 60)),
      };
    } catch (e) {
      out[`${asset.id}/${pose.id}`] = { error: (e as Error).message.slice(0, 80) };
    }
  }
}
writeFileSync(process.argv[2]!, JSON.stringify(out, null, 1));
console.log(Object.keys(out).length, "unbalanced poses");
