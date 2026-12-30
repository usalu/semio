import { spawn } from "node:child_process";
import { setTimeout as pause } from "node:timers/promises";
import assert from "node:assert/strict";

const [worker, testFile] = process.argv.slice(2);
assert.match(worker, /^g1-m[0-9]{2}$/u);
assert.ok(testFile);
const signal = new AbortController();
const interrupt = () => signal.abort(new Error("Native DWG worker request cancelled"));
process.once("SIGINT", interrupt);
process.once("SIGTERM", interrupt);

function repo(args, capture = false) {
  return new Promise((resolve, reject) => {
    const child = spawn("repo", args, { stdio: capture ? ["ignore", "pipe", "pipe"] : "inherit", signal: signal.signal, killSignal: "SIGINT" });
    let text = "";
    child.stdout?.on("data", data => { if (text.length < 4096) text += data; });
    child.stderr?.on("data", data => { if (text.length < 4096) text += data; });
    child.once("error", reject);
    child.once("close", (code, endedBy) => resolve({ code, endedBy, text: text.trim() }));
  });
}
try {
  const end = Date.now() + 15 * 60 * 1000;
  let previous = "";
  while (true) {
    const state = await repo(["fleet", "why-not-ready", worker], true);
    if (state.code === 0) break;
    if (state.text !== previous) console.log(state.text);
    previous = state.text;
    if (Date.now() >= end) throw new Error("The requested worker did not become ready");
    await pause(15000, undefined, { signal: signal.signal });
  }
  signal.signal.throwIfAborted();
  const result = await repo(["fleet", "run", "--on", worker, "--platform=darwin-arm64", "--memory=3072", "--headroom=4096", "--seconds=3600", "test-file", testFile]);
  if (result.code !== 0) throw new Error("Remote test ended with " + (result.endedBy ?? result.code));
} finally {
  process.removeListener("SIGINT", interrupt);
  process.removeListener("SIGTERM", interrupt);
}
