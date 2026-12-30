import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createServer } from "node:http";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { readFile, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const [directory, expected, host, output] = process.argv.slice(2);
assert.ok(directory && expected && host && output);
assert.match(expected, /^[0-9a-f]{64}$/);
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
assert.equal(dirname(resolve(output)), resolve(generated), "output must be directly under ticket generated directory");
const root = resolve(directory);
const sha = value => createHash("sha256").update(value).digest("hex");
const manifest = await readFile(join(root, ".ifc-poc.json"));
assert.equal(sha(manifest), expected);
const files = new Map();
for (const row of JSON.parse(manifest).files) {
  assert.match(row.path, /^[a-zA-Z0-9._-]+$/);
  assert.ok(!files.has(row.path));
  const data = await readFile(join(root, row.path));
  assert.equal(data.length, row.bytes);
  assert.equal(sha(data), row.sha256);
  files.set(row.path, data);
}
assert.equal(files.size, 8);
const types = {
  "index.html": "text/html", "loader.js": "text/javascript", "app.js": "text/javascript",
  "edition-worker.js": "text/javascript", "wall.ifc": "application/x-ifc",
};
const vector = JSON.parse(await readFile(fileURLToPath(new URL("./ifc-document-name.json", import.meta.url)), "utf8"));
const server = createServer((request, response) => {
  const path = new URL(request.url, "http://localhost").pathname;
  if (path === "/proof-case.json") {
    response.writeHead(200, { "content-type": "application/json" }).end(JSON.stringify(vector));
    return;
  }
  const name = path === "/" ? "index.html" : path.slice(1);
  const body = files.get(name);
  if (!body || !types[name]) { response.writeHead(404).end(); return; }
  response.writeHead(200, { "content-type": types[name] }).end(body);
});
server.listen(0, "127.0.0.1");
await once(server, "listening");
let child;
let timedOut = false;
let timeout;
let escalation;
try {
  const probe = fileURLToPath(new URL("./ifc-system-webkit-probe.js", import.meta.url));
  child = spawn("repo", ["capacity", "run", "--memory=768", "--", resolve(host),
    `http://127.0.0.1:${server.address().port}/`, probe], { stdio: ["ignore", "pipe", "inherit"] });
  const cancel = () => {
    if (timedOut) return;
    timedOut = true;
    child.kill("SIGINT");
    escalation = setTimeout(() => child.kill("SIGKILL"), 5000);
  };
  timeout = setTimeout(cancel, 120000);
  let bytes = "";
  child.stdout.setEncoding("utf8");
  child.stdout.on("data", chunk => {
    bytes += chunk;
    if (bytes.length > 8000000) cancel();
  });
  const [code] = await once(child, "close");
  assert.equal(timedOut, false, "WK process exceeded its bound");
  assert.equal(code, 0);
  const line = bytes.split(/\r?\n/).find(value => value.startsWith("{") && value.includes("\"ok\""));
  assert.ok(line, "missing WK receipt");
  const receipt = JSON.parse(line);
  assert.equal(receipt.ok, true, receipt.error);
  assert.equal(receipt.entity, "16");
  assert.match(receipt.engine, /AppleWebKit/);
  assert.ok(receipt.pixels > 100, "preview has no drawn geometry");
  const baseline = files.get("wall.ifc").toString("utf8");
  const rows = baseline.split(/(?<=\n)/);
  const index = rows.findIndex(row => row.trimStart().startsWith("#16="));
  assert.ok(index >= 0 && rows[index].includes(vector.geometryName));
  rows[index] = rows[index].replace(vector.geometryName, vector.geometryEdit);
  assert.equal(receipt.ifc, rows.join(""), "unexpected exported STEP changes");
  assert.equal(sha(await readFile(join(root, ".ifc-poc.json"))), expected);
  await writeFile(resolve(output), receipt.ifc, { flag: "wx" });
  console.log(JSON.stringify({ manifest: expected, engine: receipt.engine, pixels: receipt.pixels,
    exportBytes: Buffer.byteLength(receipt.ifc), exportSha256: sha(receipt.ifc) }));
} finally {
  clearTimeout(timeout);
  clearTimeout(escalation);
  if (child && child.exitCode === null && child.signalCode === null) child.kill("SIGINT");
  server.closeAllConnections();
  await new Promise(resolve => server.close(resolve));
}
