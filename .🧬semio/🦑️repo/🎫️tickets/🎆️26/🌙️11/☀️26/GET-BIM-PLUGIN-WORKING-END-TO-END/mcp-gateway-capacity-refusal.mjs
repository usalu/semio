import assert from "node:assert/strict";
import { once } from "node:events";
import { createInterface } from "node:readline";
import { PassThrough } from "node:stream";
import { setImmediate, setTimeout } from "node:timers/promises";
import { join } from "node:path";
import { spawn } from "node:child_process";
import { pathToFileURL } from "node:url";

const { serveWarmMcpGateway } = await import(pathToFileURL(join(
  process.cwd(),
  "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🚪️gateway/🟦️.ts",
)).href);
const peer = "const rl=require('node:readline').createInterface({input:process.stdin});rl.on('line',line=>{const frame=JSON.parse(line);if(frame.id!==undefined)console.log(JSON.stringify({jsonrpc:'2.0',id:frame.id,result:{origin:'serving',pid:process.pid}}));});";
const input = new PassThrough();
const output = new PassThrough();
const lines = createInterface({ input: output });
const spawned = [];
const settled = [];
const release = Promise.withResolvers();
const refused = Promise.withResolvers();
let stageCalls = 0;
let changeChecks = 0;
let refusedChild;
const served = serveWarmMcpGateway({
  async stage(_progress, signal, serving) {
    stageCalls++;
    serving();
    await release.promise;
    refusedChild = spawn(process.execPath, ["-e", "process.exit(75)"], { stdio: "ignore", signal });
    const [code, termination] = await once(refusedChild, "close");
    assert.equal(termination, null);
    refused.resolve(code);
    return code;
  },
  changed() {
    changeChecks++;
    return true;
  },
  command: () => process.execPath,
  args: ["-e", peer],
  cwd: process.cwd(),
  env: process.env,
  input,
  output,
  onChildBegin: () => ({ id: Symbol("serving process") }),
  onChildSpawn: (token, pid) => spawned.push({ token, pid }),
  onChildSettled: token => settled.push(token),
});

const call = async (id, method, params) => {
  const reply = once(lines, "line", { signal: AbortSignal.timeout(2500) });
  input.write(JSON.stringify({ jsonrpc: "2.0", id, method, params }) + "\n");
  const [line] = await reply;
  const frame = JSON.parse(line);
  assert.equal(frame.id, id);
  assert.equal(frame.jsonrpc, "2.0");
  assert.equal(frame.result.origin, "serving");
  return frame.result.pid;
};

let before;
let after;
let exit;
try {
  before = await call(1, "server/discover", {});
  assert.equal(before, spawned[0].pid);
  assert.equal(settled.length, 0);
  release.resolve();
  const timeout = setTimeout(2500, "staging did not report a status", { ref: false });
  assert.equal(await Promise.race([refused.promise, timeout]), 75);
  await setImmediate();
  after = await call(2, "tools/call", { name: "test" });
  assert.equal(after, before);
  assert.notEqual(after, refusedChild.pid);
  assert.equal(stageCalls, 1);
  assert.equal(changeChecks, 0);
  assert.equal(spawned.length, 1);
  assert.equal(settled.length, 0);
} finally {
  release.resolve();
  input.end();
  exit = await served;
  lines.close();
}
assert.deepEqual(settled, [spawned[0].token]);
assert.equal(exit, 0);
console.log(JSON.stringify({ before, after, refusedPid: refusedChild.pid, refusal: 75, stageCalls, changeChecks, spawned: spawned.length, settled: settled.length, exit }));
