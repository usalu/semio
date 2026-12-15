/** 🕵️ Counterfactual of a pin hold: per instant of a clip the force the pin must give (N, against the weight) and the moment shortfall the contacts alone would leave when the pin spans are removed.
 *
 * `bun holds.ts <asset json> <clip id> [--steps 40] [--pins a,b]` */
import { readFileSync } from "node:fs";
import { parseArgs } from "node:util";
import type { Asset, AssetDocument } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";
import { momentBalanceOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🟦️.ts";

const { values, positionals } = parseArgs({ allowPositionals: true, options: { steps: { type: "string", default: "40" }, from: { type: "string", default: "0" }, to: { type: "string" }, pins: { type: "string" } } });
const asset: Asset = (JSON.parse(readFileSync(positionals[0]!, "utf8")) as AssetDocument).asset;
const clip = asset.clips.find((c) => c.id === positionals[1])!;
const pins = values.pins ? values.pins.split(",") : asset.anchors.filter((a) => (a as { support?: string }).support === "pin").map((a) => a.id);
const free: Asset = structuredClone(asset);
const fc = free.clips.find((c) => c.id === clip.id)!;
(fc.contacts as { anchor: string }[]) = (fc.contacts as { anchor: string }[]).filter((s) => !pins.includes(s.anchor));
const n = Number(values.steps), t0 = Number(values.from), t1 = values.to ? Number(values.to) : clip.durationS;
for (let i = 0; i <= n; i++) {
  const t = Math.min(clip.durationS, Math.max(0, t0 + ((t1 - t0) * i) / n));
  const p = evaluate(asset, { kind: "clip", clip: clip.id, timeS: t });
  const s = solveStructure(p);
  const w = s.totalMassKg * s.gravityMS2;
  const held = s.reactions.filter((r) => r.active && pins.includes(r.anchor)).map((r) => `${r.anchor} F=(${r.fxN.toFixed(1)},${r.fyN.toFixed(1)},${r.fzN.toFixed(1)}) |${Math.hypot(r.fxN, r.fyN, r.fzN).toFixed(1)}| M=${Math.hypot(r.mxNm, r.myNm, r.mzNm).toFixed(1)}`).join("; ");
  const pf = evaluate(free, { kind: "clip", clip: clip.id, timeS: t });
  const b = momentBalanceOf(free, t, pf, solveStructure(pf));
  const pb = momentBalanceOf(asset, t, p, s);
  console.log(`${t.toFixed(3)} W=${w.toFixed(0)}N held[${held || "-"}] heldJudged=${pb === null ? "no" : pb.cause ?? "ok"} free=${b === null ? "notjudged(ballistic?)" : b.cause ? `${b.cause} ${b.normNm.toFixed(2)}Nm (${b.mxNm.toFixed(1)},${b.myNm.toFixed(1)},${b.mzNm.toFixed(1)}) tol ${b.toleranceNm.toFixed(2)}` : "ok"} contacts ${p.contacts.join(",")}`);
}
