import { readFileSync } from "node:fs";
import { isDeepStrictEqual } from "node:util";
import { z } from "zod";

const cases = z.array(z.object({ change: z.string(), equal: z.boolean() }).strict()).parse(JSON.parse(readFileSync("🧰️framework/🔨️modules/📡️replication/🔗️causal/transition-row-comparison.json", "utf8")));
const original = { mutation: "m", document: "d", actor: "a", dependencies: ["m"], observed: "m", target: ["t".repeat(192)], diffSchema: "d", diffPayload: [0, 1], inverseSchema: "i", inversePayload: [0, 2], timestamp: [0, 1, 2], transaction: ["transaction", "tool"], verb: "verb", line: "line", references: "references" };
for (const { change, equal } of cases) {
  const row = structuredClone(original);
  switch (change) {
    case "equal": break;
    case "mutation": case "document": case "actor": row[change] += "x"; break;
    case "dependency": row.dependencies[0] += "x"; break;
    case "dependency-count": row.dependencies = []; break;
    case "observed": row.observed = null; break;
    case "target": row.target[0] += "x"; break;
    case "target-count": row.target = []; break;
    case "diff-schema": row.diffSchema += "x"; break;
    case "diff-payload": row.diffPayload = [42]; break;
    case "inverse-schema": row.inverseSchema += "x"; break;
    case "inverse-payload": row.inversePayload = [42]; break;
    case "timestamp-actor": row.timestamp[0] ^= 1; break;
    case "timestamp-physical": row.timestamp[1] ^= 1; break;
    case "timestamp-logical": row.timestamp[2] ^= 1; break;
    case "transaction-id": row.transaction[0] += "x"; break;
    case "transaction-tool": row.transaction[1] += "x"; break;
    case "transaction-presence": row.transaction = null; break;
    case "verb": case "line": case "references": row[change] = null; break;
    default: throw new Error(`Unknown scenario ${change}`);
  }
  if (isDeepStrictEqual(original, row) !== equal) throw new Error(`Oracle mismatch: ${change}`);
}
console.log(`Validated ${cases.length} transition-row fixture expectations with Zod and independent structural equality.`);
