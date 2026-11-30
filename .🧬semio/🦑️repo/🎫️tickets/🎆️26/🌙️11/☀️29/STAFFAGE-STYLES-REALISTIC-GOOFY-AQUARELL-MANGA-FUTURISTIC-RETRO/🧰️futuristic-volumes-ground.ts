/** ⏚️ The lowest point of the futuristic body of an asset in every pose and at four instants of every clip, with the solids that reach below the ground: bun ./🧰️futuristic-volumes-ground.ts <category/asset>
 * @see ./🧑‍🎨️volume-modelling-brief.md
 */
import fs from "node:fs";
import path from "node:path";
import { evaluate } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { worldSolids } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const CATALOG = path.resolve(import.meta.dirname, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog");
const folder = process.argv[2] ?? "🐕️animals/domestic-cat";
const asset = JSON.parse(fs.readFileSync(path.join(CATALOG, folder, "🔣️.json"), "utf8")).asset;
const rendition = JSON.parse(fs.readFileSync(path.join(CATALOG, folder, "🎭️styles", "futuristic", "🔣️.json"), "utf8")).rendition;
const styled = structuredClone(asset);
styled.volumes["50"] = { ...styled.volumes["50"], body: rendition.volumes["50"].body.map(({ swatch: _swatch, ...solid }: Record<string, unknown>) => solid), thermal: [], structure: [] };
const queries: { label: string; query: unknown }[] = asset.poses.map((p: { id: string }) => ({ label: p.id, query: { kind: "pose", pose: p.id } }));
for (const clip of asset.clips) for (const k of [0, 1, 2, 3]) queries.push({ label: `${clip.id}@${((clip.durationS * (k + 0.5)) / 4).toFixed(2)}s`, query: { kind: "clip", clip: clip.id, timeS: (clip.durationS * (k + 0.5)) / 4 } });
const lowest = (a: typeof asset, query: unknown): [string, number][] => {
  const state = evaluate(a, query as never, { kind: "scale", scale: { denominator: 50 } });
  return worldSolids(a, state.bones as never, 50).map((w) => {
    let y = Infinity;
    for (let i = 1; i < w.positions.length; i += 3) y = Math.min(y, w.positions[i]!);
    return [w.id, y] as [string, number];
  }).sort((p, q) => p[1] - q[1]);
};
let worst = 0;
for (const { label, query } of queries) {
  const mine = lowest(styled, query), real = lowest(asset, query);
  worst = Math.min(worst, mine[0]![1]);
  const below = mine.filter(([, y]) => y < -0.0005).map(([id, y]) => `${id} ${(y * 1000).toFixed(1)}`);
  console.log(label.padEnd(26), "styled", (mine[0]![1] * 1000).toFixed(1).padStart(6), "mm · real", (real[0]![1] * 1000).toFixed(1).padStart(6), "mm", below.length ? `· below: ${below.join(", ")}` : "");
}
console.log("lowest styled point over all", (worst * 1000).toFixed(1), "mm");
