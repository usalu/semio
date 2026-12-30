/** 👁️ Watches a known supervised Play launch and verifies Architect when it serves the expected endpoint. */
import assert from "node:assert/strict";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { setTimeout } from "node:timers/promises";

const ticket = dirname(fileURLToPath(import.meta.url));
const cwd = resolve(ticket, "../../../../../../..");
const [name, receipt, supervisorText, childText] = process.argv.slice(2);
assert.match(name ?? "", /^architect-(?:proof|single)-[a-z0-9-]+$/u);
assert.match(receipt ?? "", /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);
const supervisor = Number(supervisorText), owner = Number(childText);
assert.ok(Number.isSafeInteger(supervisor) && supervisor > 1 && Number.isSafeInteger(owner) && owner > 1);

const control = new AbortController();
process.once("SIGINT", () => control.abort());
process.once("SIGTERM", () => control.abort());
const deadline = Date.parse("2026-12-27T14:00:00+01:00");
const folderProof = name!.startsWith("architect-single-");
const url = folderProof ? "http://127.0.0.1:6034" : "http://127.0.0.1:6033";
const gateFile = folderProof ? "verify-programming-folder-proof.ts" : "verify-programming-live-proof.ts";
const environment = { ...process.env };
delete environment.SEMIO_HOST_CAPACITY;
delete environment.SEMIO_RUN_ID;
delete environment.SEMIO_RUN_DIRECTORY;

async function query<T>(args: readonly string[]): Promise<T | undefined> {
  const proc = Bun.spawn(["repo", ...args], { cwd, env: environment, stdout: "pipe", stderr: "ignore", signal: control.signal });
  const result = await new Response(proc.stdout).text();
  await proc.exited;
  try { return JSON.parse(result) as T; } catch { return undefined; }
}
type Status = { name?: string; phase?: string; supervisorPid?: number; childPid?: number; heartbeatAtMs?: number; firstFailure?: string; failure?: string };
let reported: string | undefined;
let lastObserved = Date.now();
for (;;) {
  control.signal.throwIfAborted();
  assert.ok(Date.now() < deadline, "The live Architect preview was not verified before 14:00.");
  const current = await query<Status>(["serve", "status", name!, "--json"]);
  if (current && current.name === name && current.supervisorPid && current.childPid) {
    assert.equal(current.supervisorPid, supervisor, "The supervised launch changed identity.");
    assert.equal(current.childPid, owner, "The supervised child changed identity.");
    const phase = current.phase;
    if (phase === "ready") break;
    if ((phase === "failed" || phase === "stopped") && current.failure !== "supervisor-lost") {
      throw new Error(current.firstFailure ?? current.failure ?? `Supervised preview ${phase}.`);
    }
    if ((phase === "building" || phase === "starting") && typeof current.heartbeatAtMs === "number") {
      lastObserved = Math.max(lastObserved, current.heartbeatAtMs);
      if (reported !== phase) console.log(`Architect preview ${name} is ${phase}.`);
      reported = phase;
    }
  }
  if (Date.now() - lastObserved > 60_000) {
    const run = await query<{ state?: string }>(["run-record", "show", receipt!, "--json"]);
    assert.equal(run?.state, "running", "The supervised Architect run lost its heartbeat and has ended.");
    assert.ok(Date.now() - lastObserved <= 180_000, "The supervised Architect run has no recent launch heartbeat.");
  }
  await setTimeout(5_000, undefined, { signal: control.signal });
}
const gate = Bun.spawn(["repo", "tools", "exec", "bun", "--", "run", join(ticket, gateFile), url], {
  cwd, env: environment, stdout: "inherit", stderr: "inherit", signal: control.signal,
});
assert.equal(await gate.exited, 0, "The supervised Architect preview did not pass the user workflow.");
console.log(`Architect live proof verified at ${url}/${folderProof ? "" : "#architect"}`);
