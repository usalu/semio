import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";
import { test } from "node:test";
import { assessColdOffline } from "./cold-offline-evidence.mjs";

const fixture = JSON.parse(await readFile(new URL("cold-offline-cases.json", import.meta.url), "utf8"));
const schema = JSON.parse(await readFile(new URL("cold-offline-cases.schema.json", import.meta.url), "utf8"));
const valid = new (createRequire(import.meta.url)("ajv"))().compile(schema);

test("cold-origin acceptance is fail-closed and matches the independent oracle", () => {
  assert.ok(valid(fixture), JSON.stringify(valid.errors));
  const actual = fixture.cases.map(item => {
    const value = structuredClone(fixture.base);
    if (item.path) {
      const parts = item.path.split("."), last = parts.pop();
      const target = parts.reduce((entry, key) => entry[key], value);
      target[last] = item.value;
    }
    const result = assessColdOffline(value);
    assert.equal(result.pass ? "pass" : result.reason, item.expect, item.name);
    return result.pass ? "pass" : result.reason;
  });
  const oracle = fileURLToPath(new URL("cold-offline-evidence-oracle.py", import.meta.url));
  const run = spawnSync("repo", ["tools", "exec", "--light", "python", "--", oracle], { input: JSON.stringify(fixture), encoding: "utf8" });
  assert.equal(run.status, 0, run.stderr);
  const line = run.stdout.split("\n").find(value => value.startsWith('["'));
  assert.ok(line, run.stdout); assert.deepEqual(JSON.parse(line), actual);
});
