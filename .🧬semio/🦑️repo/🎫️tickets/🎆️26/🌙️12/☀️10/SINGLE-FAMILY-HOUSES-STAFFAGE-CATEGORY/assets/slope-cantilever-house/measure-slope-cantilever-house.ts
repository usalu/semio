/** 🏗️ Prints the product's structural result of the candidate document of this folder per pose: support reactions, the largest bending moment and the tip deflection of every member (`bun measure-slope-cantilever-house.ts [pose,…] [all]`).
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts */
import { readFileSync } from "node:fs";
import { join } from "node:path";

import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";

const document = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8"));
const asset = document.asset ?? document;
const brief = (value: unknown, depth = 0): unknown => (typeof value === "number" ? Number(value.toPrecision(5)) : Array.isArray(value) ? (value.length > 6 ? `[${value.length} items]` : value.map((v) => brief(v, depth + 1))) : value !== null && typeof value === "object" ? (depth > 3 ? "{…}" : Object.fromEntries(Object.entries(value).map(([k, v]) => [k, brief(v, depth + 1)]))) : value);
for (const pose of (process.argv[2] ?? asset.poses.map((p: { id: string }) => p.id).join(",")).split(",")) {
  const state = evaluate(asset as never, { kind: "pose", pose } as never, { kind: "scale", scale: { denominator: 50 } } as never);
  const result = solveStructure(state) as unknown as Record<string, unknown>;
  console.log(`== ${pose}: ${Object.keys(result).join(", ")}`);
  const joints = result.joints as Record<string, { momentNm: number; shearN: number }>;
  const members = result.members as Record<string, { deflection: readonly unknown[] | null }>;
  console.log("cantilever root", JSON.stringify(brief({ momentNm: joints.cantilever!.momentNm, shearN: joints.cantilever!.shearN })), "tip deflection", JSON.stringify(brief(members.cantilever!.deflection?.at(-1))));
  console.log("reactions", JSON.stringify((result.reactions as { anchor: string; fyN: number }[]).map((r) => [r.anchor, Math.round(r.fyN / 1000)])));
  if (process.argv[3] === "all") for (const [key, value] of Object.entries(result)) console.log(key, JSON.stringify(brief(value)).slice(0, 1500));
}
