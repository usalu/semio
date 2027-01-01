import assert from "node:assert/strict";
import { readFileSync, writeFileSync, existsSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

type Row = { stage: "guest" | "host"; path: string; before: string | null; after: string; source: "object" };
type Input = { review: string; pin: string; objects: string };
const digest = /^[a-f0-9]{64}$/u;
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");

/** 🧬 Composes exact source reviews against the same candidate ancestry, preserving any ordered replacements. */
export function combineOutlineReviews(inputs: readonly Input[], objects: string) {
  const rows = new Map<string, Row>();
  for (const input of inputs) {
    const bytes = readFileSync(input.review);
    assert.equal(sha(bytes), input.pin, "An outline review changed");
    const review = JSON.parse(bytes.toString("utf8"));
    assert.equal(review.schema, "semio.bim.source-layer-review/v1");
    assert.ok(!review.dependencyMode, "Outline review must not change dependencies");
    for (const row of review.changes as Row[]) {
      assert.ok(row.source === "object" && (row.stage === "guest" || row.stage === "host") &&
        typeof row.path === "string" && row.path.length <= 256 && !row.path.includes("\\") &&
        row.path.split("/").every(part => !!part && part !== "." && part !== ".." && !part.includes(":")) &&
        (row.before === null || digest.test(row.before)) && digest.test(row.after) && row.before !== row.after,
        "Invalid outline review row");
      const prior = rows.get(row.path);
      if (prior) assert.ok(prior.stage === row.stage && prior.after === row.before, "Outline reviews disagree at " + row.path);
      const content = readFileSync(join(input.objects, row.after));
      assert.equal(sha(content), row.after, "Outline review object changed at " + row.path);
      const target = join(objects, row.after);
      if (!existsSync(target)) writeFileSync(target, content, { flag: "wx" });
      else assert.equal(sha(readFileSync(target)), row.after, "Candidate outline object changed at " + row.path);
      const before = prior ? prior.before : row.before;
      if (before === row.after) rows.delete(row.path);
      else rows.set(row.path, { ...row, before });
    }
  }
  assert.ok(rows.size > 0, "Empty outline release changes");
  return Buffer.from(JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes: [...rows.values()] }, null, 2) + "\n");
}

if (import.meta.main) {
  const [input, output, extra] = process.argv.slice(2);
  assert.ok(input && output && !extra, "Provide outline review input list and output path");
  assert.equal(dirname(resolve(output)), import.meta.dirname, "Write the outline review in the ticket");
  const inputs = JSON.parse(readFileSync(input, "utf8")) as Input[];
  assert.ok(Array.isArray(inputs) && inputs.length >= 2, "Expected multiple exact outline reviews");
  const bytes = combineOutlineReviews(inputs, join(import.meta.dirname, "🗑️generated", "sheet-objects"));
  writeFileSync(output, bytes, { flag: "wx" });
  console.log(sha(bytes));
}
