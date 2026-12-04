import { createHash } from "node:crypto";
import { readFile, readdir } from "node:fs/promises";
import { join } from "node:path";
import { admitPublishedReferenceV1, type PublishedReferenceV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️reference/📋️contract/🟦️.ts";
import { MODULE_PLUGIN_ROUTE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { fileSha256V1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts";

const cadCore = /^semio_hub_cad_component\.core\d*\.wasm$/u;

type CoreReference = { path: string; sha256: string; bytes?: number };
type CadReference = { rawComponentSha256: string; componentReceiptSha256?: string; mode?: "prototype"; cores: readonly CoreReference[] };

async function readManagedReference(path: string): Promise<CadReference> {
  let value: PublishedReferenceV1;
  try {
    value = admitPublishedReferenceV1(JSON.parse(await readFile(path, "utf8")));
  } catch (cause) {
    throw new Error("invalid managed CAD reference", { cause });
  }
  if (value.pluginId !== "cad" || value.mode !== "prototype") throw new Error("invalid managed CAD reference selection");
  if (value.cores.some(core => !cadCore.test(core.path) || !Number.isSafeInteger(core.bytes) || core.bytes <= 0)) {
    throw new Error("invalid managed CAD core reference");
  }
  return { rawComponentSha256: value.rawComponentSha256, componentReceiptSha256: value.componentReceiptSha256, mode: value.mode, cores: value.cores };
}

async function readTranspilerReference(rawComponentSha256: string, transpiled: string): Promise<CadReference> {
  const names = (await readdir(transpiled)).filter(file => cadCore.test(file)).sort();
  if (!names.length) throw new Error("no transpiled CAD cores to verify");
  const cores: CoreReference[] = [];
  for (const path of names) cores.push({ path, sha256: await fileSha256V1(join(transpiled, path)) });
  return { rawComponentSha256, cores };
}

/** 🧾️ Compares the served receipt and each core with independently obtained bytes or published hashes. */
async function verifyServedCad(base: string, reference: CadReference) {
  const moduleUrl = (file: string) => new URL(`${MODULE_PLUGIN_ROUTE}/📐️cad/${file}`, base);
  const request = async (file: string) => {
    const response = await fetch(moduleUrl(file), { redirect: "error", signal: AbortSignal.timeout(90_000) });
    if (!response.ok || response.body === null) throw new Error(`${file} returned HTTP ${response.status}`);
    return { response, body: response.body };
  };
  const receiptBytes = new Uint8Array(await (await request("🧾️receipt.json")).response.arrayBuffer());
  if (reference.componentReceiptSha256 !== undefined
      && createHash("sha256").update(receiptBytes).digest("hex") !== reference.componentReceiptSha256) {
    throw new Error("served CAD receipt differs from the published component receipt");
  }
  const receipt = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(receiptBytes)) as { pluginId?: string; wasmSha256?: string; profile?: string };
  if (receipt.pluginId !== "cad" || receipt.wasmSha256 !== reference.rawComponentSha256
      || (reference.mode !== undefined && receipt.profile !== reference.mode)) {
    throw new Error("served CAD receipt differs from the exported component");
  }
  console.log(`Verified served CAD component receipt ${reference.rawComponentSha256}`);
  for (const core of reference.cores) {
    const actual = createHash("sha256");
    let bytes = 0;
    for await (const chunk of (await request(core.path)).body) {
      bytes += chunk.length;
      actual.update(chunk);
    }
    const digest = actual.digest("hex");
    if (digest !== core.sha256 || (core.bytes !== undefined && bytes !== core.bytes)) {
      throw new Error(`${core.path} differs from the expected core`);
    }
    console.log(`Verified served CAD core ${core.path} ${digest}`);
  }
}

const [base, digestOrMode, path, ...extra] = process.argv.slice(2);
if (!base || !digestOrMode || !path || extra.length) {
  throw new Error("provide the dev host URL and either --managed-reference FILE or the exported digest and transpiler output directory");
}
await verifyServedCad(base, digestOrMode === "--managed-reference"
  ? await readManagedReference(path)
  : await readTranspilerReference(digestOrMode, path));
