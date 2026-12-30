import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { test } from "node:test";

const fixture = JSON.parse(readFileSync(new URL("./release-memory-selection.json", import.meta.url), "utf8"));
const supervisor = fileURLToPath(new URL("./wait-release-memory.cjs", import.meta.url));
const planning = value => spawnSync(process.execPath, [supervisor, "probe-release", "probe-site", "--plan", String(value)], { encoding: "utf8" });

test("release admission preflight selects a feasible exact parent grant", () => {
  for (const { reachableMiB, carriedMiB } of fixture.cases) {
    const run = planning(reachableMiB);
    assert.equal(run.status, 0, run.stderr);
    assert.deepEqual(JSON.parse(run.stdout), {carriedMiB});
  }
  for (const value of fixture.invalid) assert.notEqual(planning(value).status, 0, value);
});
