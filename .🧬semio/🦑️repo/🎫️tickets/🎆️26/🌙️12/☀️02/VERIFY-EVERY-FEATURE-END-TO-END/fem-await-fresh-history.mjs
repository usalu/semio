import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, writeFile } from "node:fs/promises";
import { relative } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const root = new URL("../../../../../../../", import.meta.url);
const packageRoot = new URL(".cache/b/p/m/browser/prototype/modules/🏗️fem/", root);
const receiptName = "🧾️receipt.json";
const coreName = "semio_hub_fem_component.core.wasm";
const variant = process.argv[2] ?? "fem2d";
assert.ok(variant === "fem2d" || variant === "fem3d");
const origin = "http://127.0.0.1:" + (variant === "fem2d" ? "6086" : "6087");
const servedRoot = origin + "/🔌️plugin-modules/🏗️fem/";
const blocked = new Set([
  "ab5449a29bb1148e044108270549516367b2ba755b08ae8d8bb5c5c4482d569c",
  "bb6167a461b5acafaca99ebb9bee2c1516c2c56c3a6e66245200e6b9481b93e2",
  "49268dfc353e974a919e0b1118b23c54b7fc87f092ccc78c69fdbdb8c6ceee28",
]);
const sha = /^[a-f0-9]{64}$/u;
const output = new URL("./🗑️generated/" + variant + "-history-fresh/", import.meta.url);
const evidence = new URL("./🗑️generated/" + variant + "-history-fresh-receipt.json", import.meta.url);
const scenario = relative(fileURLToPath(root), fileURLToPath(new URL("./" + variant + "-history-finalize-scenario.mjs", import.meta.url)));

async function digest(chunks) {
  const hash = createHash("sha256");
  let bytes = 0;
  for await (const chunk of chunks) { hash.update(chunk); bytes += chunk.byteLength; }
  return { sha256: hash.digest("hex"), bytes };
}

async function observe() {
  const receiptFile = new URL(receiptName, packageRoot);
  const raw = await readFile(receiptFile, "utf8");
  const receipt = JSON.parse(raw);
  if (receipt.schema !== "semio.plugin.component-receipt/v1" || receipt.pluginId !== "fem" || receipt.profile !== "prototype" || receipt.target !== "wasm32-wasip2" || !sha.test(receipt.wasmSha256) || !sha.test(receipt.semanticDescriptorSha256) || blocked.has(receipt.wasmSha256)) return null;
  const response = await fetch(servedRoot + receiptName, { signal: AbortSignal.timeout(10000), cache: "no-store" });
  if (!response.ok) return null;
  const served = await response.json();
  try { assert.deepStrictEqual(served, receipt); } catch { return null; }
  const file = Bun.file(new URL(coreName, packageRoot));
  if (!(await file.exists())) return null;
  const core = await digest(file.stream());
  if (!core.bytes || blocked.has(core.sha256)) return null;
  const coreResponse = await fetch(servedRoot + coreName, { signal: AbortSignal.timeout(120000), cache: "no-store" });
  if (!coreResponse.ok || !coreResponse.body) return null;
  const servedCore = await digest(coreResponse.body);
  if (core.sha256 !== servedCore.sha256 || core.bytes !== servedCore.bytes || await readFile(receiptFile, "utf8") !== raw) return null;
  return { receipt, receiptSha256: createHash("sha256").update(raw).digest("hex"), core, origin };
}

let last = "";
let publication;
for (;;) {
  try {
    publication = await observe();
    if (publication) break;
    if (last !== "waiting") { console.log("Waiting for a fresh issued FEM package served at " + origin); last = "waiting"; }
  } catch (error) {
    const state = String(error);
    if (state !== last) { console.log("Waiting for publication: " + state); last = state; }
  }
  await delay(5000);
}
await writeFile(evidence, JSON.stringify({ phase: "verified-before", ...publication }, null, 2));
console.log("Verified issued FEM package " + JSON.stringify(publication));
const args = ["./📜️script.ts", "dev", "time-travel", "--scenario", scenario, "--renderer", "react", "--serve", origin, "--locales", "en", "--only", variant === "fem2d" ? "24,9" : "24", "--out", fileURLToPath(output)];
console.log("Starting registered FEM History scenario on " + origin);
const child = Bun.spawn(["repo", ...args], { cwd: fileURLToPath(root), stdout: "inherit", stderr: "inherit", env: { ...process.env, SEMIO_BUILD_MODE: "prototype" } });
const exitCode = await child.exited;
const after = await observe().catch(() => null);
const same = after !== null && after.receiptSha256 === publication.receiptSha256 && after.core.sha256 === publication.core.sha256 && after.core.bytes === publication.core.bytes;
await writeFile(evidence, JSON.stringify({ phase: "complete", before: publication, after, same, exitCode }, null, 2));
console.log("FEM History scenario result " + JSON.stringify({ exitCode, same, wasmSha256: publication.receipt.wasmSha256, coreSha256: publication.core.sha256 }));
if (exitCode !== 0 || !same) process.exitCode = 1;
