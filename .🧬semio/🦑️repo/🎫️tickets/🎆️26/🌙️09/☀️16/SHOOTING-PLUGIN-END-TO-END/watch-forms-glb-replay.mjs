/** 🧭️ Starts the real Forms GLB replay only for its still-live managed playground owner. */
import assert from "node:assert/strict";
import { createWriteStream, readFileSync } from "node:fs";
import { spawn } from "node:child_process";
import { join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

const ticket = import.meta.dir, generated = join(ticket, "🗑️generated");
const launch = process.env.SEMIO_FORMS_LAUNCH_NAME ?? "projection-forms-retained";
const log = join(generated, launch + ".log");
const owner = Number(readFileSync(join(generated, launch + ".pid"), "utf8").trim());
assert.ok(Number.isSafeInteger(owner) && owner > 0);
const alive = () => { try { process.kill(owner, 0); return true; } catch { return false; } };
let origin;
while (!origin) {
  const text = readFileSync(log, "utf8");
  const match = /\[dev\] serving forms for agent .*? at (https?:\/\/[^\s]+)/u.exec(text);
  if (!alive()) {
    console.error("Forms owner exited before a fresh listener was available. Managed launcher output follows:\n" + text.slice(-12000));
    process.exit(1);
  }
  if (match) origin = new URL(match[1]);
  else await delay(2500);
}
origin.searchParams.set("plugin", "forms");
origin.searchParams.set("example", "demo");
console.log(`Forms owner ${owner} announced ${origin.href}`);
const output = createWriteStream(join(generated, "forms-certified-glb-replay.log"));
const child = spawn(process.env.SEMIO_REPO_BINARY ?? "repo", ["--language=en", "tools", "exec", "--light", "bun", "--", join(ticket, "playbook-certified-glb-replay.mjs")], {
  cwd: resolve(process.cwd()), env: { ...process.env, SEMIO_PLAYBOOK_URL: origin.href }, stdio: ["ignore", "pipe", "pipe"],
});
child.stdout.pipe(output, { end: false });
child.stderr.pipe(output, { end: false });
let closed = false;
const completion = new Promise((resolve, reject) => {
  child.once("error", reject);
  child.once("close", (status, signal) => { closed = true; resolve({ status, signal }); });
});
while (!closed) {
  await Promise.race([completion, delay(2500)]);
  if (!closed && !alive()) {
    console.error("Forms owner exited during replay; terminating the dependent probe.");
    child.kill();
  }
}
const result = await completion;
await new Promise(resolve => output.end(resolve));
console.log(`Forms GLB replay exited ${result.signal ?? result.status}; log: ${join(generated, "forms-certified-glb-replay.log")}`);
if (result.status !== 0) process.exitCode = 1;
