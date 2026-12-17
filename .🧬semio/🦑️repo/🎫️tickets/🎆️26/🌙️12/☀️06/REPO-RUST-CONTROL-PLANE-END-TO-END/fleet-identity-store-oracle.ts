import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { runFleetWhyNotReadyCliV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/⌨️command/🟦️.ts";

const workspace = mkdtempSync(join(import.meta.dir, "🗑️generated", "fleet-identity-"));
const state = join(workspace, ".cache");
const store = join(workspace, "registered-store");
const missing = join(workspace, "missing-store");
const origin = join(store, "v1", "origins", "g1-m03");
const machine = join(state, "f", "machine.json");
delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
delete process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;
try {
  mkdirSync(origin, { recursive: true });
  mkdirSync(join(state, "f"), { recursive: true });
  writeFileSync(join(origin, "fleet-auth.json"), "{}");
  writeFileSync(join(origin, "ready.json"), '{"ready":true}');

  for (const [groupId, machineStore, environmentStore] of [
    ["invalid group", missing, store],
    ["g1", store, missing],
  ]) {
    writeFileSync(machine, JSON.stringify({originId: "g1-m03", groupId, storeRoot: machineStore}));
    const stdout: string[] = [];
    const exit = await runFleetWhyNotReadyCliV1(workspace, ["g1-m03", "--json"], { SEMIO_STORE_ROOT: environmentStore }, (line) => stdout.push(line));
    assert.equal(exit, 0);
    assert.equal(stdout.length, 1);
    assert.equal(JSON.parse(stdout[0]!).workers[0].kind, "ready");
  }
  const render = async (args: string[]) => {
    const lines: string[] = [];
    const exit = await runFleetWhyNotReadyCliV1(workspace, ["g1-m03", ...args], {}, (line) => lines.push(line));
    assert.equal(exit, 0);
    return lines;
  };
  const en = await render(["--language=en"]);
  const de = await render(["--language=de"]);
  assert.equal(en.length, 1);
  assert.equal(de.length, 1);
  assert.deepEqual(await render([]), [...en, ...de]);
  process.stdout.write("Both store precedence cases and all three notice language outcomes matched the TypeScript route.\n");
} finally {
  rmSync(workspace, { recursive: true, force: true });
}
