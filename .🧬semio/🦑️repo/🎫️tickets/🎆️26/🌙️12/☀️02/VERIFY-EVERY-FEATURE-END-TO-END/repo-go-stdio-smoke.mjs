import assert from "node:assert/strict";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";
import { Readable } from "node:stream";
import fixture from "./repo-go-stdio-fixture.json";

const binary = fileURLToPath(new URL("./🗑️generated/repo-owner-smoke.go.exe", import.meta.url));
const root = fileURLToPath(new URL("../../../../../../../", import.meta.url));
const report = new URL("./🗑️generated/repo-go-stdio-smoke.json", import.meta.url);
const child = Bun.spawn([binary, "--repo", root, "mcp"], { cwd: root, stdin: "pipe", stdout: "pipe", stderr: "pipe" });
const errors = new Response(child.stderr).text();
const lines = createInterface({ input: Readable.fromWeb(child.stdout) })[Symbol.asyncIterator]();
const deadline = setTimeout(() => child.kill(), 35000);
const transcript = [];
let nextId = 0;

const send = message => {
  child.stdin.write(JSON.stringify({ jsonrpc: "2.0", ...message }) + "\n");
  child.stdin.flush();
};
async function request(method, params = {}) {
  const id = ++nextId;
  send({ id, method, params });
  const reply = await lines.next();
  assert.ok(!reply.done, "the native process closed before answering " + method + "\n" + await (reply.done ? errors : Promise.resolve("")));
  const payload = JSON.parse(reply.value);
  assert.equal(payload.jsonrpc, "2.0");
  assert.equal(payload.id, id);
  assert.equal(payload.error, undefined);
  transcript.push({ method, payload });
  return payload.result;
}
try {
  const initialized = await request("initialize", {
    protocolVersion: fixture.protocol,
    capabilities: {},
    clientInfo: { name: "repository-stdio-verification", version: "1" },
  });
  assert.equal(initialized.protocolVersion, fixture.protocol);
  assert.ok(initialized.serverInfo.name);
  send({ method: "notifications/initialized" });
  for (const { method, params, list } of fixture.requests) {
    const result = await request(method, params);
    assert.ok(Array.isArray(result[list]), method);
  }
  assert.ok(transcript[1].payload.result.tools.length > 0);
  child.stdin.end();
  assert.equal(await child.exited, 0, await errors);
  await Bun.write(report, JSON.stringify(transcript, null, 2));
  console.log(initialized.serverInfo.name, transcript[1].payload.result.tools.length, transcript[2].payload.result.resources.length);
} finally {
  clearTimeout(deadline);
  if (child.exitCode === null) child.kill();
  await child.exited;
}
