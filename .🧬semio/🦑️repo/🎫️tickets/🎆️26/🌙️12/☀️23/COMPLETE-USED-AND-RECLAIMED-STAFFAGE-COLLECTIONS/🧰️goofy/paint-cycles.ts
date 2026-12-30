/** 🔁️ Names, for every scale, pose and four instants of every clip, the bodies of a goofy drawing that a body behind them covers against the engine's own depth rule (a cycle in the authored order): `bun paint-cycles.ts <folder>/<slug>`. */
import { S, VIEWS, drawings, evaluate, files, itemsOf, load } from "../🧰️turned-paint-order/common.ts";

const { restShapeDepth, shapeDepth } = await load("🧮️evaluation/🟦️.ts");
const [folder, slug] = process.argv[2]!.split("/");
const document = JSON.parse(await Bun.file(`${S}/🗂️catalog/${folder}/${slug}/🔣️.json`).text());
const asset = document.asset ?? document;
const { styling } = (await drawings({ asset, categoryFolder: folder })).find((entry) => entry.id === "goofy")!;
const queries = [...asset.poses.map((p: any) => ({ kind: "pose", pose: p.id })), ...asset.clips.flatMap((c: any) => [0.2, 0.45, 0.6, 0.85].map((t) => ({ kind: "clip", clip: c.id, timeS: c.durationS * t })))];
let cycles = 0;
for (const denominator of [50, 100, 200, 500])
  for (const query of queries)
    for (const view of VIEWS) {
      const state = evaluate(asset, query, { kind: "scale", scale: { denominator } }, styling);
      const items = itemsOf(state, view);
      const now = items.map((e) => shapeDepth(state, e.shape, view));
      const then = items.map((e) => restShapeDepth(asset, e.shape, view, state.representation));
      const before = items.map(() => new Set<number>());
      for (let i = 0; i < items.length; i++)
        for (let j = i + 1; j < items.length; j++) {
          const flips = items[i].shape.bone !== items[j].shape.bone && now[i] - now[j] > 0.002 && then[i] - then[j] <= 0.002;
          if (flips) before[i]!.add(j);
          else before[j]!.add(i);
        }
      const open = new Set(items.keys());
      for (let moved = true; moved; ) {
        moved = false;
        for (const i of open) if (![...before[i]!].some((j) => open.has(j))) moved = open.delete(i);
      }
      if (open.size === 0) continue;
      cycles++;
      console.log(`1:${denominator} ${(query as any).pose ?? `${(query as any).clip}@${(query as any).timeS}`} ${view}: ${[...open].slice(0, 14).map((i) => `${items[i].shape.id}(${now[i].toFixed(3)}/${then[i].toFixed(3)})`).join(" ")}${open.size > 14 ? ` … ${open.size}` : ""}`);
    }
console.log(`cycles ${cycles}`);
