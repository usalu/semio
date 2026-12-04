import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, writeFile } from "node:fs/promises";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const workspace = new URL("../../../../../../../", import.meta.url);
const packageRoot = new URL(".cache/b/p/m/browser/prototype/modules/🏗️fem/", workspace);
const receiptName = "🧾️receipt.json";
const receiptFile = new URL(receiptName, packageRoot);
const coreName = "semio_hub_fem_component.core.wasm";
const browserRoot = "/🔌️plugin-modules/🏗️fem/";
const origins = ["http://127.0.0.1:6125", "http://127.0.0.1:6127"];
const digestShape = /^[0-9a-f]{64}$/u;

async function digest(chunks) {
  const hash = createHash("sha256");
  let bytes = 0;
  for await (const chunk of chunks) {
    hash.update(chunk);
    bytes += chunk.byteLength;
  }
  return { sha256: hash.digest("hex"), bytes };
}

async function fromProxy(origin, issued, core) {
  const receiptResponse = await fetch(origin + browserRoot + receiptName, { signal: AbortSignal.timeout(10000) });
  if (!receiptResponse.ok) return false;
  const served = await receiptResponse.json();
  if (served?.wasmSha256 !== issued.wasmSha256 || served?.semanticDescriptorSha256 !== issued.semanticDescriptorSha256) return false;
  const response = await fetch(origin + browserRoot + coreName, { signal: AbortSignal.timeout(30000) });
  if (!response.ok || !response.body) return false;
  const servedCore = await digest(response.body);
  return servedCore.sha256 === core.sha256 && servedCore.bytes === core.bytes;
}

function readReceipt() {
  return readFile(receiptFile, "utf8").catch(error => {
    if (error.code === "ENOENT" || error.code === "EBUSY") return undefined;
    throw error;
  });
}

export async function awaitFemBrowserPublication(previous, waitMilliseconds) {
  assert.match(previous ?? "", digestShape);
  assert.ok(Number.isInteger(waitMilliseconds) && waitMilliseconds >= 1000 && waitMilliseconds <= 7_200_000);
  const stop = performance.now() + waitMilliseconds;
  do {
    const raw = await readReceipt();
    const receipt = raw && JSON.parse(raw);
    if (receipt?.schema === "semio.plugin.component-receipt/v1"
      && receipt.pluginId === "fem" && receipt.profile === "prototype" && receipt.target === "wasm32-wasip2"
      && digestShape.test(receipt.wasmSha256) && receipt.wasmSha256 !== previous
      && digestShape.test(receipt.semanticDescriptorSha256)) {
      const file = Bun.file(new URL(coreName, packageRoot));
      if (await file.exists()) {
        const core = await digest(file.stream());
        const served = await Promise.all(origins.map(origin => fromProxy(origin, receipt, core).catch(() => false)));
        if (await readReceipt() === raw && core.bytes > 0 && served.every(Boolean)) {
          const evidence = { receipt, core, origins };
          await writeFile(new URL("./🗑️generated/fem-browser-publication-ready.json", import.meta.url), JSON.stringify(evidence, null, 2));
          console.log(JSON.stringify({ wasmSha256: receipt.wasmSha256, core, origins }));
          return evidence;
        }
      }
    }
    await delay(Math.min(5000, Math.max(0, stop - performance.now())));
  } while (performance.now() < stop);
  throw new Error(`No new issued FEM browser package matched both proxies under ${fileURLToPath(packageRoot)}`);
}

if (import.meta.main) {
  const [previous, waitArgument = "900000"] = process.argv.slice(2);
  await awaitFemBrowserPublication(previous, Number(waitArgument));
}
