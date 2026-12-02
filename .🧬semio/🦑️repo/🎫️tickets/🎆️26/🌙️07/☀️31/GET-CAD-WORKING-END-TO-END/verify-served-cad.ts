import { createHash } from "node:crypto";
import { readdir } from "node:fs/promises";
import { join } from "node:path";
import { MODULE_PLUGIN_ROUTE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { fileSha256V1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts";

/** 🧾️ Verifies the exported component receipt and every transpiled core the browser can fetch. */
async function verifyServedCad(base: string, componentDigest: string, transpiled: string) {
  const moduleUrl = (file: string) => new URL(`${MODULE_PLUGIN_ROUTE}/📐️cad/${file}`, base);
  const request = async (file: string) => {
    const response = await fetch(moduleUrl(file), { redirect: "error", signal: AbortSignal.timeout(90_000) });
    if (!response.ok || response.body === null) throw new Error(`${file} returned HTTP ${response.status}`);
    return { response, body: response.body };
  };
  const receipt = await (await request("🧾️receipt.json")).response.json() as { pluginId?: string; wasmSha256?: string };
  if (receipt.pluginId !== "cad" || receipt.wasmSha256 !== componentDigest) throw new Error("served CAD receipt differs from the exported component");
  console.log(`Verified served CAD component receipt ${componentDigest}`);
  const cores = (await readdir(transpiled)).filter(file => /^semio_hub_cad_component\.core\d*\.wasm$/u.test(file)).sort();
  if (cores.length === 0) throw new Error("no transpiled CAD cores to verify");
  for (const file of cores) {
    const expected = await fileSha256V1(join(transpiled, file));
    const actual = createHash("sha256");
    for await (const chunk of (await request(file)).body) actual.update(chunk);
    const digest = actual.digest("hex");
    if (digest !== expected) throw new Error(`${file} differs from the transpiled output`);
    console.log(`Verified served CAD core ${file} ${digest}`);
  }
}

const [base, componentDigest, transpiled] = process.argv.slice(2);
if (!base || !componentDigest || !transpiled) throw new Error("provide the dev host URL, exported component digest and transpiler output directory");
await verifyServedCad(base, componentDigest, transpiled);
