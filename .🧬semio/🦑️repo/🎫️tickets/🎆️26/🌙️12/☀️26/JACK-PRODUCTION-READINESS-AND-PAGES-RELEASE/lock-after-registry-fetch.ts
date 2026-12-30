import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, relative } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { stageCargoOwnRunV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🦀️cargo/🟦️.ts";

const cwd = process.cwd();
const stage = relative(cwd, join(import.meta.dirname, "🗑️generated", "lz"));
const fetchId = "20261229T120943630Z-58693-tvwdu8";
const record = join(cwd, ".cache", "f", "runs", fetchId, "run.json");
const expected = "repo stage cargo " + stage + " --store=isolated --configuration=prototype -- fetch --manifest-path ✏️s/Cargo.toml";
const signal = new AbortController();
const cancel = () => signal.abort();
process.once("SIGINT", cancel);
process.once("SIGTERM", cancel);
try {
  console.log("Waiting for the managed dependency fetch " + fetchId + ".");
  for (;;) {
    const run = JSON.parse(await readFile(record, "utf8"));
    assert.equal(run.id, fetchId);
    assert.equal(run.command, Buffer.from(expected).subarray(0, 200).toString());
    if (run.state !== "running") {
      assert.equal(run.state, "finished", fetchId);
      assert.equal(run.exitCode, 0, fetchId);
      break;
    }
    process.kill(run.pid, 0);
    await delay(15_000, undefined, { signal: signal.signal });
  }
  const lock = Bun.spawn(["repo", "stage", "lock", stage], {
    cwd, env: stageCargoOwnRunV1(process.env), signal: signal.signal,
    stdin: "ignore", stdout: "inherit", stderr: "inherit",
  });
  assert.equal(await lock.exited, 0, "Canonical Cargo lock regeneration did not pass");
} finally {
  process.removeListener("SIGINT", cancel);
  process.removeListener("SIGTERM", cancel);
}
