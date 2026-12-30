/** 🏁️ Stages the managed Layout browser session after the approved native release publishes. */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const [runId, cut, previousReceipt, ...rest] = process.argv.slice(2);
assert.ok(/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(runId ?? "") && cut && /^[a-f0-9]{64}$/u.test(previousReceipt ?? "") && !rest.length,
  "Pass the approved native run, source root and previous guest receipt hash");
const readJson = async path => JSON.parse(await readFile(path, "utf8"));
const runRecord = join(process.cwd(), ".cache/f/runs", runId, "run.json");
const controller = new AbortController();
const abort = () => controller.abort();
process.once("SIGTERM", abort);
process.once("SIGINT", abort);
try {
  while (true) {
    const run = await readJson(runRecord);
    assert.ok(run.id === runId && run.command.includes("stage-layout-catalog.ts publish-layout-release-component"), "Expected the approved Layout native release run");
    if (run.state === "finished" || run.state === "failed") {
      assert.equal(run.exitCode, 0, `Native Layout run ${runId} failed`);
      break;
    }
    assert.equal(run.state, "running");
    await delay(20_000, undefined, { signal: controller.signal });
  }
  const guest = ".cache/b/p/m/browser/release/modules/📏️layout";
  const receiptBytes = await readFile(join(guest, "🧾️receipt.json"));
  const sha = bytes => createHash("sha256").update(bytes).digest("hex");
  const receiptHash = sha(receiptBytes);
  const receipt = JSON.parse(receiptBytes);
  assert.notEqual(receiptHash, previousReceipt, "Expected a new Layout guest receipt");
  assert.equal(receipt.pluginId, "layout");
  assert.equal(receipt.profile, "release");
  const pin = await readJson(join(cut, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/📌️pin/🔣️.json"));
  const descriptor = await readJson(join(guest, "🔣️.json"));
  assert.equal(descriptor.executionProtocol.appChannelVersion, pin.channelVersion);
  const sources = await readJson(join(guest, "🧾️sources.json"));
  const blank = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/📄️blank/🗣️.dsl.semio";
  assert.equal(receipt.sourceTreeDigest, sources.sourceTreeDigest);
  assert.equal(new Map(sources.rows).get(blank), sha(await readFile(join(cut, blank))));
  console.log(`Released Layout guest ${receiptHash} on app channel ${pin.channelVersion}`);
  const stage = fileURLToPath(new URL("./stage-layout-catalog.ts", import.meta.url));
  await new Promise((resolve, reject) => {
    const child = spawn("repo", ["tools", "exec", "--light", "--language=en", "bun", "--", stage, "stage-layout-release-session"], {
      cwd: process.cwd(), stdio: "inherit", signal: controller.signal, env: { ...process.env, SEMIO_OFFLOAD: "never" },
    });
    child.once("error", reject);
    child.once("close", (code, signal) =>
      code === 0 ? resolve() : reject(new Error(`Layout session publisher ended with ${signal ?? code}`)));
  });
} finally {
  process.off("SIGTERM", abort);
  process.off("SIGINT", abort);
}
