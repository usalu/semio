/** 🏗️ Prints the structural results of the candidate document of this folder per pose: support reactions, the largest moment per member and the deflections: `bun solve-corner-football-house.ts [pose,…]`.
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts */
import { readFileSync } from "node:fs";
import { join } from "node:path";

import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";

const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const brief = (value: unknown, depth = 0): unknown => (Array.isArray(value) ? (value.length > 6 && typeof value[0] === "object" ? `[${value.length} items] first ${JSON.stringify(value[0]).slice(0, 300)} last ${JSON.stringify(value[value.length - 1]).slice(0, 300)}` : value.map((item) => brief(item, depth + 1))) : typeof value === "number" ? Number(value.toPrecision(6)) : value !== null && typeof value === "object" ? Object.fromEntries(Object.entries(value).map(([key, item]) => [key, brief(item, depth + 1)])) : value);
for (const pose of (process.argv[2] ?? "self-weight,live-load").split(",")) {
  const result = solveStructure(evaluate(asset as never, { kind: "pose", pose } as never, { kind: "scale", scale: { denominator: 100 } } as never));
  console.log(pose, JSON.stringify(brief(result), null, 1).slice(0, Number(process.argv[3] ?? 6000)));
}
