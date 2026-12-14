/** ⚖️ Probes the structural balance of one clip on a fine grid: `balance.ts <asset json> <clip> [--step <s>] [--from <s>] [--to <s>] [--all]`. Grid: 9 even times, every key, contact, phase and event time, their midpoints, each ± one kinematic step, plus an even `--step` grid. Prints every instant whose force residual exceeds the tolerance of the check (max(1e-6 N, weight × 1e-6)) and every instant the solver itself notes as unbalanced (forces or moments, marked `M`); `--all` prints every instant. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { parseArgs } from "node:util";
import type { AssetDocument } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";

const { values, positionals } = parseArgs({ allowPositionals: true, options: { step: { type: "string" }, from: { type: "string" }, to: { type: "string" }, all: { type: "boolean", default: false } } });
const asset = (JSON.parse(readFileSync(resolve(positionals[0]!), "utf8")) as AssetDocument).asset;
const clip = asset.clips.find((candidate) => candidate.id === positionals[1])!;
const d = clip.durationS;
const marks = new Set<number>([0, d]);
for (let i = 0; i < 9; i++) marks.add((d * i) / 8);
for (const key of clip.keys) marks.add(key.t);
for (const span of clip.contacts) marks.add(span.fromS), marks.add(span.toS);
for (const phase of clip.phases) marks.add(phase.fromS), marks.add(phase.toS);
for (const event of clip.events ?? []) marks.add(event.t);
for (const track of clip.tracks ?? []) for (const key of track.keys) marks.add(key.t);
const sorted = [...marks].filter((t) => t >= 0 && t <= d).sort((a, b) => a - b);
const times = new Set<number>(sorted);
for (let i = 1; i < sorted.length; i++) times.add((sorted[i - 1]! + sorted[i]!) / 2);
for (const t of sorted) for (const k of [-2, -1, 1, 2]) times.add(t + k / 240);
if (values.step !== undefined) for (let t = 0; t <= d + 1e-9; t += Number(values.step)) times.add(Math.round(t * 1e6) / 1e6);
const from = Number(values.from ?? 0);
const to = Number(values.to ?? d);
let worst = 0;
let red = 0;
let count = 0;
for (const t of [...times].filter((t) => t >= from && t <= to && t >= 0 && t <= d).sort((a, b) => a - b)) {
  const s = solveStructure(evaluate(asset, { kind: "clip", clip: clip.id, timeS: t }));
  const tolerance = Math.max(1e-6, s.totalMassKg * s.gravityMS2 * 1e-6);
  const supported = s.reactions.some((r) => r.active);
  const tipping = supported && s.notes.some((note) => note.en.startsWith("Unbalanced"));
  const bad = (supported && (Math.abs(s.residual.fxN) > tolerance || Math.abs(s.residual.fyN) > tolerance)) || tipping;
  count++;
  if (bad) red++, (worst = Math.max(worst, Math.abs(s.residual.fxN), Math.abs(s.residual.fyN)));
  if (bad || values.all || !supported) console.log(`${bad ? (tipping ? "✗M" : "✗") : supported ? "·" : "∅"} ${t.toFixed(4)} mz ${s.residual.mzNm.toExponential(1)} fx ${s.residual.fxN.toExponential(2)} fy ${s.residual.fyN.toExponential(2)} tol ${tolerance.toExponential(2)} | ${s.reactions.map((r) => `${r.anchor}${r.active ? "" : "(off)"} ${r.fxN.toFixed(2)},${r.fyN.toFixed(2)}`).join(" ; ")}`);
}
console.log(`${asset.id} ${clip.id}: ${count} instants, ${red} red, worst ${worst.toExponential(2)} N`);
