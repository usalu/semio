import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { spawn } from "node:child_process";
import { createWriteStream } from "node:fs";
import { readFile, readdir } from "node:fs/promises";
import { join, relative } from "node:path";
import { finished } from "node:stream/promises";
import { setTimeout as delay } from "node:timers/promises";

const workspace = process.cwd();
const generated = join(import.meta.dirname, "🗑️generated");
const stage = join(generated, "ka");
const runId = "20261228T042130914Z-97122-oo9j9l";
const runFile = join(workspace, ".cache", "f", "runs", runId, "run.json");
const hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const tree = join(stage, "tree");
const stageDigest = "0b7dc178f8021edda6740b6b4cb4023434d484526be1b159ad7328556ff24a59";
const kaManifest = await readFile(join(stage, "stage.json"));
assert.equal(hash(kaManifest), stageDigest);
const files = (await readdir(tree, { recursive: true, withFileTypes: true }))
  .filter(entry => entry.isFile())
  .map(entry => relative(tree, join(entry.parentPath, entry.name)));
assert.equal(files.length, 5);
const kxPins = JSON.parse(await readFile(join(import.meta.dirname, "successor-rebase-pins.json"), "utf8")).stages.kx;
const pins = await Promise.all(files.map(async file => {
  const sha = hash(await readFile(join(tree, file)));
  assert.equal(sha, kxPins["tree/" + file], file);
  return [file, sha] as const;
}));
const verifyLive = async () => {
  assert.equal(hash(await readFile(join(stage, "stage.json"))), stageDigest);
  for (const [file, digest] of pins) {
    assert.equal(hash(await readFile(join(tree, file))), digest, "staged " + file);
    assert.equal(hash(await readFile(join(workspace, file))), digest, "live " + file);
  }
};

console.log("Waiting for the local-site source-proof landing " + runId);
while (true) {
  const run = JSON.parse(await readFile(runFile, "utf8"));
  assert.equal(run.id, runId);
  assert.match(run.command, /^repo land /u);
  if (run.state === "finished") {
    assert.equal(run.exitCode, 0, "Local-site source-proof landing failed");
    break;
  }
  assert.equal(run.state, "running");
  await delay(20_000);
}
await verifyLive();
const log = createWriteStream(join(generated, "flow-after-source-proof.log"), { flags: "wx" });
const child = spawn("repo", ["run", "semio-framework-os-flow-browser-package:wasm:release", "--output=stream"], {
  cwd: workspace, stdio: ["ignore", "pipe", "pipe"],
});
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
await verifyLive();
assert.deepEqual(exit, { code: 0, signal: null });
console.log("Flow release producer exited successfully with the exact source-proof inputs still live.");
