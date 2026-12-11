/** 🧮 Prints the force and moment residual and the notes of the product solver per pose for the candidate of this folder. `bun residual-street-court-house.ts [pose,…]`.
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";

const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
for (const pose of (process.argv[2] ?? "self-weight,live-load,snow,wind,glazing-open").split(",")) {
  const r = solveStructure(evaluate(asset as never, { kind: "pose", pose } as never, { kind: "scale", scale: { denominator: 100 } } as never)) as { residual: Record<string, number>; notes: unknown[] };
  console.log(pose, JSON.stringify(r.residual), "notes:", JSON.stringify(r.notes).slice(0, 300));
}
