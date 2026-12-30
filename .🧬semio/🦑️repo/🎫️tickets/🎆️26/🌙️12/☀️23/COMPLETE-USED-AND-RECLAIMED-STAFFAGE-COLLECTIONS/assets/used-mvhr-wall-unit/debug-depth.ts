/** 🔬️ Proves that the paint-order constraints of the candidate's front, elevation and plan drawings have no cycle in every pose and at clip instants, at every scale: `bun debug-depth.ts`. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { evaluate, restShapeDepth, shapeDepth } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";

type Item = { shape: { id: string; bone: string; z: number; role: string } };
const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const queries: [string, object][] = [...asset.poses.map((pose: { id: string }) => [pose.id, { kind: "pose", pose: pose.id }] as [string, object]), ...[1, 5, 8, 11, 16, 20].map((t) => [`filter-change@${t}`, { kind: "clip", clip: "filter-change", timeS: t }] as [string, object]), ["lift@3", { kind: "clip", clip: "lift", timeS: 3 }], ["lift@6", { kind: "clip", clip: "lift", timeS: 6 }]];
let cycles = 0;
for (const scale of [50, 100, 200, 500])
  for (const [name, query] of queries)
    for (const view of ["front", "elevation", "plan"] as const) {
      const state = evaluate(asset as never, query as never, { kind: "scale", scale: { denominator: scale } } as never) as never as { representation: never; shapes: Record<string, Item[]> };
      const items = state.shapes[view]!.map((e, index) => ({ e, index })).sort((a, b) => a.e.shape.z - b.e.shape.z || a.index - b.index).map(({ e }) => e).filter((e) => e.shape.role !== "ground");
      const dep = items.map((e) => ({ now: shapeDepth(state as never, e.shape as never, view), then: restShapeDepth(asset, e.shape as never, view, state.representation) }));
      const after: number[][] = items.map(() => []);
      for (let i = 0; i < items.length; i++)
        for (let j = i + 1; j < items.length; j++) (items[i]!.shape.bone !== items[j]!.shape.bone && dep[i]!.now - dep[j]!.now > 0.002 && dep[i]!.then - dep[j]!.then <= 0.002 ? after[j]! : after[i]!).push(items[i]!.shape.bone !== items[j]!.shape.bone && dep[i]!.now - dep[j]!.now > 0.002 && dep[i]!.then - dep[j]!.then <= 0.002 ? i : j);
      const waiting = items.map(() => 0);
      for (const list of after) for (const target of list) waiting[target]!++;
      const queue = waiting.flatMap((count, index) => (count === 0 ? [index] : []));
      let done = 0;
      while (queue.length > 0) {
        const index = queue.pop()!;
        done++;
        for (const target of after[index]!) if (--waiting[target]! === 0) queue.push(target);
      }
      if (done < items.length) {
        cycles++;
        const stuck = new Set(items.flatMap((_, index) => (waiting[index]! > 0 ? [index] : [])));
        const before: number[][] = items.map(() => []);
        for (const [from, list] of after.entries()) for (const target of list) if (stuck.has(from) && stuck.has(target)) before[target]!.push(from);
        const path: number[] = [[...stuck][0]!];
        while (path.indexOf(path.at(-1)!) === path.length - 1) path.push(before[path.at(-1)!]![0]!);
        console.log(`[DEBUG] cycle 1:${scale} ${name} ${view}: ${path.slice(path.indexOf(path.at(-1)!)).reverse().map((k) => `${items[k]!.shape.id}(${dep[k]!.now.toFixed(3)}/${dep[k]!.then.toFixed(3)})`).join(" < ")}`);
      }
    }
console.log(`[DEBUG] cycles ${cycles}`);
