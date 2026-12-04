import { test } from "bun:test";
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { sourceClosureDigestV1 } from "../🟦️.ts";

export async function createSourceClosureTests() {
  const rows = JSON.parse(readFileSync(join(import.meta.dirname, "🧫️fixtures", "🔣️.json"), "utf8"));
  for (const row of rows) {
    const root = mkdtempSync(join(tmpdir(), "semio-closure-"));
    try {
      for (const [path, text] of Object.entries(row.tree as Record<string, string>)) { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), text); }
      assert.equal(sourceClosureDigestV1(root, row.manifest, row.lockfile).digest, row.digest, row.name);
    } finally { rmSync(root, { recursive: true, force: true }); }
  }
  console.log("source-closure-tests: ok");
}

if (import.meta.main) await createSourceClosureTests();

test("source closure digest equals the independent oracle", async () => { await createSourceClosureTests(); });
