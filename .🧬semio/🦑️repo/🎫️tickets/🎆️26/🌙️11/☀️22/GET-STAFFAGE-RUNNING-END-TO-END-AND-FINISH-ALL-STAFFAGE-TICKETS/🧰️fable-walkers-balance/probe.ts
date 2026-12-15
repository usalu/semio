/** 🔎️ Prints what the ground has to give at instants of a clip: `bun probe.ts <asset json> <clip> <t>…`: contacts with their places and patches, centre of pressure, yaw, normal force and the verdict of the moment rule, then the residual, notes and reactions of the structure solver that the force rule reads.
 *
 * @see ./gait.ts — `measure` */
import { readFileSync } from "node:fs";
import type { AssetDocument } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";
import { measure } from "./gait.ts";

if (import.meta.main) {
  const asset = (JSON.parse(readFileSync(process.argv[2]!, "utf8")) as AssetDocument).asset;
  for (const t of process.argv.slice(4).map(Number)) {
    const m = measure(asset, process.argv[3]!, t);
    console.log(`${t.toFixed(4)} cop ${(m.cop.x * 1000).toFixed(1)}/${(m.cop.z * 1000).toFixed(1)} mm, yaw ${m.yawNm.toFixed(1)} N·m, N ${m.normalN.toFixed(0)} N, ${m.balance === null ? "not judged" : m.balance.cause === undefined ? "ok" : `fail ${m.balance.normNm.toFixed(2)} N·m ${m.balance.cause}`}`);
    for (const id of m.state.contacts) { const a = m.state.anchors[id]!; console.log(`    ${id} at ${(a.at.x * 1000).toFixed(1)}/${(a.at.y * 1000).toFixed(1)}/${((a.z ?? 0) * 1000).toFixed(1)} mm, patch ${a.anchor.footprintLengthM} x ${a.anchor.footprintWidthM}`); }
    const solved = solveStructure(evaluate(asset, { kind: "clip", clip: process.argv[3]!, timeS: t }));
    console.log(`    residual ${solved.residual.fxN.toFixed(1)}/${solved.residual.fyN.toFixed(1)}/${solved.residual.fzN.toFixed(1)} N; ${solved.notes.map((note) => note[0]).join(" ")}`);
    for (const reaction of solved.reactions) console.log(`    ${JSON.stringify(reaction, (_, value) => (typeof value === "number" ? Math.round(value * 10) / 10 : value)).slice(0, 300)}`);
  }
}
