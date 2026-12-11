/** 🏗️ Prints the product solver's results of the candidate document next to this file: `bun solve-hillside-badminton-house.ts <scale> [pose]`.
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";

const [scale, pose] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const state = evaluate(asset as never, { kind: "pose", pose: pose ?? asset.presentation.defaultPose } as never, { kind: "scale", scale: { denominator: Number(scale) } } as never);
const result = solveStructure(state) as unknown as { totalMassKg: number; residual: unknown; reactions: unknown; members: Record<string, { stations: readonly unknown[]; deflection?: readonly unknown[] }>; notes: readonly { en: string }[] };
console.log("mass", result.totalMassKg, "residual", JSON.stringify(result.residual));
console.log("reactions", JSON.stringify(result.reactions).slice(0, 900));
for (const [id, member] of Object.entries(result.members)) console.log("member", id, "stations", member.stations.length, "first", JSON.stringify(member.stations[0]), "tip", JSON.stringify(member.deflection?.at(-1) ?? null));
for (const note of result.notes) console.log("note", note.en);
