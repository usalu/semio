import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";
import { test } from "node:test";
import { assessProgressiveFind, validFindSample } from "./progressive-find-evidence.mjs";

const fixture = JSON.parse(await readFile(new URL("progressive-find-cases.json", import.meta.url), "utf8"));
const schema = JSON.parse(await readFile(new URL("progressive-find-cases.schema.json", import.meta.url), "utf8"));
const valid = new (createRequire(import.meta.url)("ajv"))().compile(schema);

test("owner, progress and pending pointer vectors agree with independent oracle", () => {
  assert.ok(valid(fixture), JSON.stringify(valid.errors));
  const actual = fixture.cases.map(item => {
    const value = structuredClone(fixture.base);
    if (item.path) { const parts = item.path.split("."), last = parts.pop(); parts.reduce((entry,key) => entry[key], value)[last] = item.value; }
    const result = assessProgressiveFind(value); const reason = result.pass ? "pass" : result.reason;
    assert.equal(reason, item.expect, item.name); return reason;
  });
  const oracle = fileURLToPath(new URL("progressive-find-evidence-oracle.py", import.meta.url));
  const run = spawnSync("repo", ["tools", "exec", "--light", "python", "--", oracle], { input: JSON.stringify(fixture), encoding: "utf8" });
  assert.equal(run.status, 0, run.stderr); const line = run.stdout.split("\n").find(value => value.startsWith('["'));
  assert.ok(line, run.stdout); assert.deepEqual(JSON.parse(line), actual);
});

test("Pending and terminal counts are localized and truthful in English and German", () => {
  const sample = { query: "BetaNeedle", input: "BetaNeedle", scanned: 8, total: 640, hits: 1, complete: false, active: null, text: "1 Treffer – Suche läuft, Seite 8 von 640", visible: true, live: "polite", role: null };
  for (const [locale, initial, scanned, stale] of [
    ["en", "Searching…", "Searching, 1 of 640 pages scanned", "No matches – searching, page 1 of 640"],
    ["de", "Suche läuft…", "Suche läuft, 1 von 640 Seiten durchsucht", "Keine Treffer – Suche läuft, Seite 1 von 640"],
  ]) {
    assert.equal(validFindSample({ ...sample, scanned: 0, hits: 0, text: initial }, locale), true);
    assert.equal(validFindSample({ ...sample, scanned: 1, hits: 0, text: scanned }, locale), true);
    assert.equal(validFindSample({ ...sample, scanned: 1, hits: 0, text: stale }, locale), false);
  }
  assert.equal(validFindSample(sample, "de"), true);
  assert.equal(validFindSample({ ...sample, text: "1 Treffer" }, "de"), false);
  assert.equal(validFindSample({ ...sample, scanned: 640, hits: 3, complete: true, text: "3 Treffer" }, "de"), true);
});
