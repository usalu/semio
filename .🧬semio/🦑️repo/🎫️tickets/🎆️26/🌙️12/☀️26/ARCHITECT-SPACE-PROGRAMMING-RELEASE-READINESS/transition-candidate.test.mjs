import { readFile } from "node:fs/promises";
import { test, expect } from "bun:test";
import Ajv from "ajv";
import equal from "fast-deep-equal";
const dir = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🔭️derived-replay/🔏️replay-probe/";
const law = JSON.parse(await readFile(dir + "transition-candidate.json", "utf8"));
const schema = JSON.parse(await readFile(dir + "transition-candidate.schema.json", "utf8"));
test("transition candidate neutral cases agree with independent whole-row equality", () => {
  expect(new Ajv({ strict: true }).compile(schema)(law)).toBe(true);
  for (const row of law.cases) {
    const original = { id: "id", document: "document", actor: "actor", dependencies: ["previous"], observed: null, target: [], forwardSchema: "history", forward: [1,2], inverseSchema: "history", inverse: [3], timestamp: [1,2,3], transaction: null, verb: null, line: null, references: null };
    const incoming = structuredClone(original);
    if (row.change === "actor") incoming.actor += "-changed";
    if (row.change === "payload") incoming.forward = [42];
    if (row.change === "missing") incoming.id += "-missing";
    const ledger = row.change === "duplicate" ? [original, structuredClone(original)] : [original];
    const matches = ledger.filter(value => value.id === incoming.id);
    const result = row.change === "cancel" ? "cancelled" : row.change === "stale" ? "refused" : row.change === "denied" ? "pending" : matches.length === 0 ? "absent" : matches.length > 1 ? "ambiguous" : equal(incoming, matches[0]) ? "exact" : "different";
    expect(result).toBe(row.expected);
  }
});
