/** 🧪️ Checks that the Draw component watcher reads the terminal marker appended after it starts. */
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "watch-"));
const log = join(folder, "build.log");
const baseline = "c".repeat(64);
const watcher = join(import.meta.dir, "run-draw-component-acceptance.ts");
try {
  await Bun.write(log, "Run watcher-test: waiting for capacity\n");
  await Bun.write(join(folder, "🧾️receipt.json"), JSON.stringify({ pluginId: "draw", profile: "prototype", wasmSha256: baseline }));
  const child = Bun.spawn([process.execPath, watcher, log, String(process.pid), baseline, folder], { stderr: "pipe", stdout: "ignore" });
  try {
    await delay(1000);
    assert.equal(child.exitCode, null, "The watcher must wait for the real terminal marker");
    await Bun.write(log, "Run watcher-test: waiting for capacity\n" + "x".repeat(70000) +
      "\nIterated draw; report fixture\nRun watcher-test ended with exit code 0: exact result\n");
    const result = await Promise.race([child.exited, delay(6500).then(() => null)]);
    assert.equal(result, 1, "The appended marker must lead to the old-receipt refusal");
    assert.match(await new Response(child.stderr).text(), /left the earlier Draw component in place/u);
  } finally {
    if (child.exitCode === null) child.kill("SIGTERM");
    await child.exited;
  }
} finally {
  await rm(folder, { recursive: true });
}
