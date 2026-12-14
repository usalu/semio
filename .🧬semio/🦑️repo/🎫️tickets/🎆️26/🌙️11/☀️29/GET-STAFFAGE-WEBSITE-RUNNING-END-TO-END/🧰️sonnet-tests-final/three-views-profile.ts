#!/usr/bin/env repo
/** ⏱️ Times the parts of the three-views sweep for some assets: reading the document, sweeping every instant, the second evaluation of the same instants, the consistency check; `repo ./three-views-profile.ts <id> ...`. */
import { evaluate } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { authoredScales, catalog, consistency, queries, sweep } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧊️three-views/🟦️.ts";
const now = (): number => performance.now();
for (const id of process.argv.slice(2)) {
  let t = now();
  const asset = catalog([id])[0]!;
  const read = now() - t;
  const scales = authoredScales(asset);
  const q = queries(asset);
  let sw = 0, again = 0, cons = 0, one = 0;
  for (const scale of scales) {
    t = now(); sweep(asset, scale); sw += now() - t;
    t = now(); for (const { query } of q) evaluate(asset, query, { kind: "scale", scale: { denominator: scale } }); again += now() - t;
    t = now(); consistency(asset, scale); cons += now() - t;
  }
  t = now(); evaluate(asset, q[0]!.query, { kind: "scale", scale: { denominator: scales[0]! } }); one = now() - t;
  console.log(JSON.stringify({ id, queries: q.length, scales: scales.length, readMs: Math.round(read), sweepMs: Math.round(sw), secondEvaluationMs: Math.round(again), consistencyMs: Math.round(cons), oneEvaluateMs: Math.round(one) }));
}
