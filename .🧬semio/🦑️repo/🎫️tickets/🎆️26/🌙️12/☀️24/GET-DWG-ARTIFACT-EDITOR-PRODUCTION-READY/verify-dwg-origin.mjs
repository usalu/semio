import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdir, mkdtemp, readFile } from "node:fs/promises";
import { dirname, join, relative } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { dwgVerifierEnvironment, verifyDwgFixtures } from "./verify-dwg-fixtures.mjs";
import { writeVisualReceipt } from "./dwg-visual-retention.mjs";

const origin = new URL(process.argv[2]);
assert.ok(origin.protocol === "http:" && ["localhost", "127.0.0.1"].includes(origin.hostname));
const [receiptPath, nonce] = process.argv.slice(4);
assert.ok((receiptPath === undefined && nonce === undefined) || (receiptPath && nonce && process.argv.length === 6), "Visual receipt path and nonce must be supplied together");
const waitSeconds = Number(process.argv[3] ?? 1800);
assert.ok(Number.isInteger(waitSeconds) && waitSeconds > 0 && waitSeconds <= 7200);
const deadline = Date.now() + waitSeconds * 1000;
const ticket = dirname(fileURLToPath(import.meta.url));
const generated = join(ticket, "🗑️generated");
const stop = new AbortController();
const interrupt = () => stop.abort(new Error("Native DWG verification cancelled"));
process.once("SIGINT", interrupt);
process.once("SIGTERM", interrupt);
try {
  while (true) {
    const reachable = await fetch(origin, { redirect: "error", signal: AbortSignal.any([stop.signal, AbortSignal.timeout(2000)]) })
      .then(async response => {
        await response.body?.cancel();
        return response.ok;
      })
      .catch(() => false);
    stop.signal.throwIfAborted();
    if (reachable) break;
    assert.ok(Date.now() < deadline, "DWG origin has yet to become reachable");
    await pause(5000, undefined, { signal: stop.signal });
  }

  await mkdir(generated, { recursive: true });
  const handoff = await mkdtemp(join(generated, "native-browser-"));
  const env = dwgVerifierEnvironment(handoff, origin.origin);
  const runRepo = args => new Promise((resolve, reject) => {
    const child = spawn("repo", args, { env, stdio: "inherit", signal: stop.signal, killSignal: "SIGINT" });
    let failure;
    child.once("error", error => { failure = error; });
    child.once("close", (code, signal) => failure !== undefined ? reject(failure) : code === 0 ? resolve() : reject(new Error("repo ended with " + (signal ?? code))));
  });
  await verifyDwgFixtures({
    runRepo,
    readArtifact: name => readFile(join(handoff, name)),
    visualRoundTrip: async () => {
      stop.signal.throwIfAborted();
      if (receiptPath) await writeVisualReceipt({receiptPath,nonce,origin:origin.origin});
      console.log("Chromium reopened the native DWG it saved. Drawing and screenshot in " + relative(process.cwd(), handoff));
    },
    proof: () => console.log("DWG browser proof passed at " + origin.origin + ". Independent native verification passed for drawings in " + relative(process.cwd(), handoff)),
  });
} finally {
  process.removeListener("SIGINT", interrupt);
  process.removeListener("SIGTERM", interrupt);
}
