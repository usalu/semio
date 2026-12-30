/** 🔁️ Lists the paint-order cycles of a manga rendition of the heat recovery unit in every pose, at clip instants and at every scale: `bun used-mvhr-wall-unit-cycles.ts <asset.json> <rendition.json>`. */
import { readFileSync } from "node:fs";
import { VIEWS, evaluate, itemsOf, load, styles } from "../🧰️turned-paint-order/common.ts";

const { restShapeDepth, shapeDepth } = await load("🧮️evaluation/🟦️.ts");
const asset = JSON.parse(readFileSync(process.argv[2]!, "utf8")).asset;
const document = JSON.parse(readFileSync(process.argv[3]!, "utf8"));
const styling = { style: styles.get("manga"), rendition: document.rendition ?? document };
const queries: [string, object][] = [...asset.poses.map((p: { id: string }) => [p.id, { kind: "pose", pose: p.id }] as [string, object]), ...([["filter-change", 1], ["filter-change", 5], ["filter-change", 11], ["filter-change", 16], ["lift", 3], ["lift", 6]] as const).map(([clip, timeS]) => [`${clip}@${timeS}`, { kind: "clip", clip, timeS }] as [string, object])];
let cycles = 0;
for (const denominator of [50, 100, 200, 500])
  for (const [name, query] of queries)
    for (const view of VIEWS) {
      const state = evaluate(asset, query, { kind: "scale", scale: { denominator } }, styling);
      const items = itemsOf(state, view).filter((e: any) => e.shape.role !== "ground");
      const depth = items.map((e: any) => ({ now: shapeDepth(state, e.shape, view), then: restShapeDepth(asset, e.shape, view, state.representation) }));
      const before: number[][] = items.map(() => []);
      for (let i = 0; i < items.length; i++)
        for (let j = i + 1; j < items.length; j++) {
          const flip = items[i].shape.bone !== items[j].shape.bone && depth[i]!.now - depth[j]!.now > 0.002 && depth[i]!.then - depth[j]!.then <= 0.002;
          if (flip) before[i]!.push(j);
          else before[j]!.push(i);
        }
      const left = new Set(items.map((_: unknown, k: number) => k));
      for (let moved = true; moved; ) {
        moved = false;
        for (const k of left) if (!before[k]!.some((b) => left.has(b))) moved = left.delete(k) || moved;
      }
      if (left.size === 0) continue;
      cycles++;
      const path = [[...left][0]!];
      while (path.indexOf(path.at(-1)!) === path.length - 1) path.push(before[path.at(-1)!]!.find((b) => left.has(b))!);
      console.log(`1:${denominator} ${name} ${view}: ${path.slice(path.indexOf(path.at(-1)!)).reverse().map((k) => `${items[k].shape.id}(${depth[k]!.now.toFixed(3)}/${depth[k]!.then.toFixed(3)}/${items[k].shape.z})`).join(" < ")}`);
    }
console.log(`cycles ${cycles}`);
