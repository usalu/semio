/** 🎛️ Verifies the release watcher against a neutral run-ledger fixture. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { layoutSessionRunStatus } from "./build-layout-after-session.mjs";

const fixture = JSON.parse(await readFile(new URL("./layout-release-handoff-cases.json", import.meta.url), "utf8"));

for (const item of fixture.cases) {
  test(item.name, () => {
    const run = { id: fixture.runId, command: fixture.command, ...item.receipt };
    if (item.error) assert.throws(() => layoutSessionRunStatus(run, fixture.runId, fixture.nativeRunId), new RegExp(item.error));
    else assert.equal(layoutSessionRunStatus(run, fixture.runId, fixture.nativeRunId), item.ready);
  });
}
