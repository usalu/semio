#!/usr/bin/env repo
import { evaluate, evaluateDrawing } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { catalog, queries } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧊️three-views/🟦️.ts";
const asset = catalog(["volleyball-player"])[0]!;
const sel = { kind: "scale", scale: { denominator: 50 } } as const;
const q = queries(asset).filter((_, i) => i % 60 === 0).slice(0, 18);
const ms = (f: () => unknown): number => { const t = performance.now(); f(); return performance.now() - t; };
evaluate(asset, q[0]!.query, sel);
let eager = 0, drawing = 0, elev = 0, front = 0, plan = 0, kin = 0;
for (const { query } of q) {
  eager += ms(() => evaluate(asset, query, sel));
  let s: ReturnType<typeof evaluateDrawing>;
  drawing += ms(() => { s = evaluateDrawing(asset, query, sel); });
  front += ms(() => s!.shapes.front);
  plan += ms(() => s!.shapes.plan);
  kin += ms(() => s!.kinematics);
}
console.log(JSON.stringify({ n: q.length, shapes: asset.representations["50"] && 1, eagerMs: Math.round(eager / q.length), drawingMs: Math.round(drawing / q.length), frontMs: Math.round(front / q.length), planMs: Math.round(plan / q.length), kinMs: Math.round(kin / q.length) }));
