import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, relative } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { stageCargoOwnRunV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🦀️cargo/🟦️.ts";

const cwd = process.cwd();
const stage = relative(cwd, join(import.meta.dirname, "🗑️generated", "lz"));
const metadataId = "20261229T131802657Z-33163-i66oxc";
const record = join(cwd, ".cache", "f", "runs", metadataId, "run.json");
const scope = relative(cwd,import.meta.dirname);
const expected = "repo tools exec --light bun -- --preload ./" + join(scope,"mq-overlay-preload.ts") + " " + join(scope,"resolve-jack-registry-on-held-stage.ts");
const signal = new AbortController();
const cancel = () => signal.abort();
process.once("SIGINT", cancel);
process.once("SIGTERM", cancel);
try {
  console.log("Waiting for the managed registry resolution " + metadataId + ".");
  for (;;) {
    const run = JSON.parse(await readFile(record, "utf8"));
    assert.equal(run.id, metadataId);
    assert.equal(run.command, new TextDecoder().decode(Buffer.from(expected).subarray(0,200),{stream:true}));
    if (run.state !== "running") {
      assert.equal(run.state, "finished", metadataId);
      assert.equal(run.exitCode, 0, metadataId);
      const output = await readFile(join(cwd,".cache","f","runs",metadataId,"output.log"),"utf8");
      assert(output.split("\n").includes("The managed registry resolution passed on the exact staged Jack sources."));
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
