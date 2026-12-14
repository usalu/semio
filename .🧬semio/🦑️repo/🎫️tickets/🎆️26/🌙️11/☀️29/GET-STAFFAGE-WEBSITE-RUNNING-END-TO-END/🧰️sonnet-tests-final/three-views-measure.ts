#!/usr/bin/env repo
/** ⏱️ Measures the three-views sweep per asset (seconds per asset for the shard budget) and, for the asset ids given after `--same`, proves that the sweep without the second evaluation yields the same findings and rows as the old two-pass sweep; `repo ./three-views-measure.ts [--same id ...]`. */
import { writeFileSync } from "node:fs";
import { evaluate } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { authoredScales, catalog, catalogIds, consistency, extentOf, missingViews, queries, sweep, toleranceM } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧊️three-views/🟦️.ts";
const args = process.argv.slice(2);
const split = args.indexOf("--same");
const same = split < 0 ? [] : args.slice(split + 1);
const select = (denominator: number) => ({ kind: "scale", scale: { denominator } }) as const;
const spreadOf = (state: ReturnType<typeof evaluate>): boolean => Object.values(state.bones).some((bone) => Math.abs(bone.offset.abductionDeg) > 1e-9 || Math.abs(bone.offset.twistDeg) > 1e-9);
const rowOf = (id: string, scale: number, name: string, missing: string[], tolerance: number, state: ReturnType<typeof evaluate> | undefined) =>
  state === undefined ? { asset: id, scale, name, missing, error: true } : { asset: id, scale, name, missing, tolerance, spread: spreadOf(state), e: extentOf(state.shapes.elevation) ?? null, f: extentOf(state.shapes.front) ?? null, p: extentOf(state.shapes.plan) ?? null };
for (const id of same) {
  const asset = catalog([id])[0]!;
  const oldFindings: string[] = [], oldRows: unknown[] = [], newFindings: string[] = [], newRows: unknown[] = [];
  for (const scale of authoredScales(asset)) {
    for (const f of sweep(asset, scale)) oldFindings.push(f.check + f.message);
    const missing = missingViews(asset, scale);
    for (const { name, query } of queries(asset)) {
      try { oldRows.push(rowOf(id, scale, name, missing, toleranceM(asset), evaluate(asset, query, select(scale)))); } catch { oldRows.push(rowOf(id, scale, name, missing, 0, undefined)); }
    }
    for (const f of sweep(asset, scale, (name, state) => newRows.push(rowOf(id, scale, name, missing, toleranceM(asset), state)))) newFindings.push(f.check + f.message);
  }
  const a = JSON.stringify([oldFindings, oldRows]), b = JSON.stringify([newFindings, newRows]);
  console.log(JSON.stringify({ same: id, rows: oldRows.length, findings: oldFindings.length, identical: a === b }));
}
if (process.env.TV_BROKEN !== undefined) {
  const asset = structuredClone(catalog([process.env.TV_BROKEN])[0]!);
  const scale = authoredScales(asset)[0]!;
  const clean = sweep(asset, scale).length;
  const rep = asset.representations[String(scale) as keyof typeof asset.representations] as unknown as { geometry: Record<string, unknown[]> };
  rep.geometry.elevation = [];
  console.log(JSON.stringify({ broken: process.env.TV_BROKEN, cleanFindings: clean, brokenFindings: sweep(asset, scale).map((f) => f.check) }));
}
if (split !== 0) {
  const ids = catalogIds();
  const times: Record<string, number> = {};
  const units: Record<string, number> = {};
  let total = 0;
  for (const id of ids) {
    const t = performance.now();
    const asset = catalog([id])[0]!;
    for (const scale of authoredScales(asset)) {
      const u = performance.now();
      sweep(asset, scale);
      consistency(asset, scale);
      units[`${id}/${scale}`] = Math.round(performance.now() - u);
    }
    times[id] = Math.round(performance.now() - t);
    total += times[id]!;
  }
  writeFileSync(process.env.TV_TIMES ?? "times.json", JSON.stringify(times));
  writeFileSync(process.env.TV_UNITS ?? "units.json", JSON.stringify(units));
  const sorted = Object.entries(times).sort((x, y) => y[1] - x[1]);
  console.log(JSON.stringify({ assets: ids.length, totalSeconds: Math.round(total / 1000), meanMs: Math.round(total / ids.length), slowest: sorted.slice(0, 8) }));
}
