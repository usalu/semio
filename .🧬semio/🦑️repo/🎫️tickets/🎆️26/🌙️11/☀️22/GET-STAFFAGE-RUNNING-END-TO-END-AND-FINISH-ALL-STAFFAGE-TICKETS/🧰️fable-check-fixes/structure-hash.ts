/** #️⃣ Prints a digest of the structural result of every pose of asset documents, to show that a change of the solver leaves its results bit for bit the same.
 * Usage: `bun structure-hash.ts <asset document json>...`. */
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import type { Asset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";

for (const file of process.argv.slice(2)) {
  const asset = JSON.parse(readFileSync(file, "utf8")).asset as Asset;
  for (const pose of asset.poses) {
    const { state: _state, ...result } = solveStructure(evaluate(asset, { kind: "pose", pose: pose.id })) as unknown as Record<string, unknown>;
    console.log(`${asset.id} ${pose.id} ${createHash("sha256").update(JSON.stringify(result, (_key, value) => (typeof value === "function" ? undefined : value))).digest("hex").slice(0, 16)}`);
  }
}
