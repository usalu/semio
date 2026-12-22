import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const directory = "/Users/ueli/Library/Caches/semio/host-capacity";
const data = join(directory, "warden");
const { ensureHostWardenV1, readHostWardenStateV1 } = await import(pathToFileURL(join(process.cwd(), "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts")).href);
const predecessor = JSON.parse(readFileSync(join(data, "state.json"), "utf8"));
assert(!predecessor.suspended.length);
assert.equal(predecessor.mode, "enforce");
console.log("Authored warden start", JSON.stringify(ensureHostWardenV1({ directory, memoise: false })));
const deadline = Date.now() + 24000;
while (Date.now() < deadline) {
  const state = readHostWardenStateV1(directory);
  if (state !== null && state.pid !== 72185 && Date.now() - state.atMs < 12000) {
    assert.equal(state.mode, "enforce");
    console.log("New warden", JSON.stringify({ pid: state.pid, mode: state.mode, level: state.level, trigger: state.trigger, atMs: state.atMs }));
    process.exit(0);
  }
  await Bun.sleep(1000);
}
throw Error("No fresh successor warden state");
