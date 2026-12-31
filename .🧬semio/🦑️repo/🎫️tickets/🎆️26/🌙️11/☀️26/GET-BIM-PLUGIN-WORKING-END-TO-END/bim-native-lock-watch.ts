/** 🔒 Reviews native lock output only after its exact linked repository run succeeds. */
import assert from "node:assert/strict";
import { readFile as read } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

const [runId, stage, output, plan, parentPin, extra] = process.argv.slice(2);
const digest = /^[a-f0-9]{64}$/u;
assert.ok(!extra && /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(runId ?? "") && /^[a-z0-9-]{1,14}$/u.test(stage ?? "") &&
  /^[a-z0-9-]{1,14}$/u.test(output ?? "") && digest.test(plan ?? "") && digest.test(parentPin ?? ""), "Give a repo run, source and output stages, plan and frozen anchor pins");

const state = join(process.cwd(), ".cache", "f", "runs", runId!, "run.json");
const generated = join(import.meta.dirname, "🗑️generated");
const source = join(generated, output + "-source.json");
const controller = new AbortController();
const cancel = () => controller.abort(new Error("Native lock observation cancelled"));
process.once("SIGINT", cancel);
process.once("SIGTERM", cancel);
try {
  const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
  const receipt = await read(join(generated, stage === "am" ? "ame-source.json" : stage + "-source.json"));
  assert.equal(sha(receipt), parentPin, "Original frozen source receipt changed");
  const origin = JSON.parse(receipt.toString("utf8"));
  assert.equal(origin.stage, stage);
  assert.equal(origin.planPin, plan);
  let owner: number | undefined;
  console.log(JSON.stringify({ status: "observing-native-lock", runId, stage, output }));
  for (;;) {
    const run = JSON.parse((await read(state, { signal: controller.signal })).toString("utf8"));
    assert.ok(run.id === runId && Number.isSafeInteger(run.pid) && run.pid > 0 &&
      run.command.includes("bim-frozen-lock.ts " + stage + " " + output + " " + plan.slice(0, 12)), "Unexpected native lock run");
    owner ??= run.pid;
    assert.equal(run.pid, owner, "Native lock owner changed");
    if (run.state === "finished") break;
    assert.equal(run.state, "running", "Native lock run ended without verified output");
    try { process.kill(owner!, 0); } catch (error) {
      if ((error as NodeJS.ErrnoException).code === "ESRCH") {
        await delay(500, undefined, { signal: controller.signal });
        const last = JSON.parse((await read(state, { signal: controller.signal })).toString("utf8"));
        assert.equal(last.state, "finished", "Native lock owner exited without a success receipt");
        continue;
      }
      if ((error as NodeJS.ErrnoException).code !== "EPERM") throw error;
    }
    await delay(15000, undefined, { signal: controller.signal });
  }
  const bytes = await read(source, { signal: controller.signal });
  const result = JSON.parse(bytes.toString("utf8"));
  for (const field of ["schema", "stage", "snapshot", "sourceCut", "planPin", "closure"]) assert.equal(result[field], origin[field], "Result differs from original frozen " + field);
  assert.equal(result.output, output);
  await read(join(generated, output!, "stage.json"), { signal: controller.signal });
  const verifier = Bun.spawn(["repo","tools","exec","--light","bun","--", join(import.meta.dirname, "verify-batch-lock-1438.ts"),
    stage!, output!, plan!, "--frozen-base", source, sha(bytes)], { stdout: "inherit", stderr: "inherit", stdin: "ignore" });
  const terminate = () => verifier.kill();
  controller.signal.addEventListener("abort", terminate, { once: true });
  if (controller.signal.aborted) terminate();
  try { process.exitCode = await verifier.exited; }
  finally { controller.signal.removeEventListener("abort", terminate); }
} finally {
  process.off("SIGINT", cancel);
  process.off("SIGTERM", cancel);
}
