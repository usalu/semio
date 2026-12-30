import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { spawn } from "node:child_process";
import { createWriteStream } from "node:fs";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { finished } from "node:stream/promises";
import { setTimeout as delay } from "node:timers/promises";

const workspace = process.cwd();
const ticket = import.meta.dirname;
const generated = join(ticket, "🗑️generated");
const predecessors = ["20261228T025720971Z-18852-t8skif", "20261228T042130914Z-97122-oo9j9l"];

async function runRepo(args: string[], logName: string) {
  const log = createWriteStream(join(generated, logName), { flags: "wx" });
  const child = spawn("repo", args, { cwd: workspace, stdio: ["ignore", "pipe", "pipe"] });
  const interrupt = () => child.kill("SIGINT");
  const terminate = () => child.kill("SIGTERM");
  process.once("SIGINT", interrupt);
  process.once("SIGTERM", terminate);
  for (const stream of [child.stdout, child.stderr]) {
    stream.pipe(log, { end: false });
    stream.pipe(process.stdout, { end: false });
  }
  let exit;
  try {
    exit = await new Promise(resolve => {
      child.once("error", error => resolve({ error }));
      child.once("close", (code, signal) => resolve({ code, signal }));
    });
  } finally {
    process.removeListener("SIGINT", interrupt);
    process.removeListener("SIGTERM", terminate);
    log.end();
    await finished(log);
  }
  assert.deepEqual(exit, { code: 0, signal: null });
}

console.log("Waiting for the preview and source-proof landings " + predecessors.join(" "));
while (true) {
  const states = await Promise.all(predecessors.map(async id => {
    const run = JSON.parse(await readFile(join(workspace, ".cache", "f", "runs", id, "run.json"), "utf8"));
    assert.equal(run.id, id);
    assert.match(run.command, /^repo land /u);
    if (run.state === "finished") assert.equal(run.exitCode, 0, id + " failed");
    else assert.equal(run.state, "running");
    return run.state;
  }));
  if (states.every(state => state === "finished")) break;
  await delay(20_000);
}
await runRepo(["tools", "exec", "--light", "bun", "--", join(ticket, "successor-rebase.mjs"), "--write", "jy", "jx"], "jy-source-rebase.log");
await runRepo(["land", join(generated, "jy")], "jy-live-land.log");
const pins = JSON.parse(await readFile(join(ticket, "successor-rebase-pins.json"), "utf8")).stages.kx;
for (const [file, digest] of Object.entries(pins)) {
  if (!file.startsWith("tree/")) continue;
  const bytes = await readFile(join(workspace, file.slice("tree/".length)));
  assert.equal(createHash("sha256").update(bytes).digest("hex"), digest, file);
}
const metadata = JSON.parse(await readFile(join(generated, "kx", "stage.json"), "utf8"));
for (const file of metadata.deletes) {
  const error = (failure: unknown) => failure instanceof Error && "code" in failure && failure.code === "ENOENT";
  await assert.rejects(readFile(join(workspace, file)), error, file);
}
console.log("Live checkout matches all 54 tested release candidate files and three deletions.");
