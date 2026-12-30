import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { verifyServedReceipt } from "./xlsx-release-receipt.ts";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";

const initial = '{"version":1,"files":{"index.html":"old"}}';
const expected = createHash("sha256").update(initial).digest("hex");
let phase = 0;
const seen: string[] = [];
const server = createServer((request, response) => {
  seen.push(request.url ?? "");
  if (phase === 1) return response.end('{"version":1,"files":{"index.html":"changed"}}');
  if (phase === 2) { response.statusCode = 404; return response.end(); }
  if (phase === 3) { response.writeHead(302, { location: "/receipt-copy" }); return response.end(); }
  return response.end(initial);
});
await new Promise<void>(resolve => server.listen(0, "127.0.0.1", resolve));
try {
  const url = `http://127.0.0.1:${(server.address() as AddressInfo).port}/candidate/?run=browser`;
  await verifyServedReceipt(url, expected);
  await assert.rejects(verifyServedReceipt(url, "bad pin"), /lowercase SHA-256/u);
  phase = 1;
  await assert.rejects(verifyServedReceipt(url, expected), /does not match the candidate/u);
  phase = 2;
  await assert.rejects(verifyServedReceipt(url, expected), /returned HTTP 404/u);
  phase = 3;
  await assert.rejects(verifyServedReceipt(url, expected), /fetch|redirect/u);
  assert.deepEqual(seen, Array(4).fill("/candidate/.semio-site.json"));
  console.log("5 live HTTP candidate receipt cases passed");
} finally {
  server.closeAllConnections();
  await new Promise<void>(resolve => server.close(() => resolve()));
}

const generated = join(import.meta.dir, "🗑️generated");
mkdirSync(generated, { recursive: true });
const folder = mkdtempSync(join(generated, "candidate-receipt-"));
const receipt = join(folder, ".semio-site.json");
writeFileSync(receipt, initial);
const child = Bun.spawn([process.execPath, join(import.meta.dir, "site-publisher-1224", "serve.ts"), folder, "0", join(folder, "requests.log")], { stdout: "pipe", stderr: "inherit" });
try {
  const started = await child.stdout.getReader().read();
  assert(started.value);
  const local = new TextDecoder().decode(started.value).trim();
  assert.match(local, /^http:\/\/127\.0\.0\.1:\d+\/$/u);
  const response = await fetch(new URL(".semio-site.json", local));
  assert.equal(response.headers.get("cache-control"), "no-store");
  assert.equal(response.headers.get("content-encoding"), null);
  await response.arrayBuffer();
  await verifyServedReceipt(local, expected);
  writeFileSync(receipt, "changed");
  await assert.rejects(verifyServedReceipt(local, expected), /does not match the candidate/u);
  console.log("Published candidate server exposes a changed receipt without a cached gzip body");
} finally {
  child.kill();
  await child.exited;
  rmSync(folder, { force: true, recursive: true });
}
