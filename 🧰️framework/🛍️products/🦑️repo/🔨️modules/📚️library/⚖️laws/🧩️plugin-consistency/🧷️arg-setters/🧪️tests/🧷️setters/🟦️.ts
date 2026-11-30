/** 🧷️ The arg-setter law reports exactly the undeclared and wrong-kind setter breaches and the skipped count its language-agnostic corpus names and rejects a malformed corpus. */
import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import Ajv from "ajv";
import { policyArgSetterBreaches, policyArgSetterScan } from "../../🟦️.ts";
import corpus from "./🔣️.json" with { type: "json" };
import corpusSchema from "./🧬️schema/🔣️.json" with { type: "json" };

type Breach = { id: string; kind: string; priority?: string; line?: number; summary?: string };
const rules: Record<string, (root: string, row: any) => readonly any[]> = {
  policyArgSetterBreaches: (root) => policyArgSetterBreaches(root),
  policyArgSetterSkipped: (root) => [{ id: "skipped", kind: "", priority: "", line: policyArgSetterScan(root).skipped }],
};
const artifacts = realpathSync(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR || tmpdir()));
const order = (rows: readonly unknown[]) => [...rows].sort((a, b) => { const x = JSON.stringify(a), y = JSON.stringify(b); return x < y ? -1 : x > y ? 1 : 0; });
const triples = (breaches: readonly Breach[]) => order(breaches.map((b) => [b.id, b.kind, b.priority ?? "", b.line ?? 0]));
const observe = (found: readonly any[]) => triples(found);
const wanted = (row: any) => order(row.expect);
const files = (row: any) => { const out: Record<string, string> = {}; for (const [path, lines] of Object.entries(row.files as Record<string, string[]>)) out[path] = lines.length ? lines.join("\n") + "\n" : ""; return out; };
const run = (row: any) => {
  const root = mkdtempSync(join(artifacts, "lawcov-"));
  try {
    for (const [path, text] of Object.entries(files(row))) { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), text); }
    return observe(rules[row.rule]!(root, row));
  } finally { rmSync(root, { recursive: true, force: true }); }
};
test("the corpus satisfies the strict independent validator and names every case once", () => {
  const ajv = new Ajv({ strict: true, allErrors: true });
  expect(ajv.validate(corpusSchema, corpus), JSON.stringify(ajv.errors)).toBe(true);
  expect(new Set(corpus.cases.map((row) => row.id)).size).toBe(corpus.cases.length);
});

for (const row of corpus.cases as any[]) {
  test(`${row.rule}: ${row.id}`, () => {
    const found = run(row);
    expect(found, "law versus corpus").toEqual(wanted(row) as never);
  });
}
