/** 🧾️ Verifies the mounted and activated component bytes at their ordinary browser URLs. */
import { createHash } from "node:crypto";
import { createReadStream, readdirSync } from "node:fs";
import { join } from "node:path";
import { parseLocalizedLabelV1 } from "../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🏷️localized-labels/🟦️.ts";
import { parseComponentReceiptV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import { verifySemanticDescriptorPairBytesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";

const strict = process.argv.includes("--require-current");
const origins = process.argv.slice(2).filter(arg => arg !== "--require-current");
if (!origins.length) origins.push("http://127.0.0.1:6119");
const packages = [
  { route: "/🔌️plugin-modules/🌊️flow/", core: "semio_hub_flow_component.core.wasm", owner: "flow", root: process.env.SEMIO_PROBE_FLOW_MODULE_DIR },
  { route: "/🔌️plugin-modules/🌀️procedural/", core: "semio_hub_procedural_component.core.wasm", owner: "procedural", root: process.env.SEMIO_PROBE_RUNTIME_DIR && join(process.env.SEMIO_PROBE_RUNTIME_DIR, "components", "🌀️procedural") },
  { route: "/🧩️extension-modules/🧊️flow-extension-brep/", core: "semio_s_plugin_flow_brep_component.core.wasm", owner: "flow-extension-brep", root: process.env.SEMIO_PROBE_BREP_MODULE_DIR },
  { route: "/🧩️extension-modules/🧮️flow-extension-math/", core: "semio_s_plugin_flow_math_component.core.wasm", owner: "flow-extension-math", root: process.env.SEMIO_PROBE_MATH_MODULE_DIR },
];
const results = [];

for (const origin of origins) {
  for (const { route, core, owner, root } of packages) {
    const descriptor = await fetch(new URL(route + "🔣️.json", origin), { signal: AbortSignal.timeout(10_000) });
    if (!descriptor.ok) throw Error(`${origin} ${owner} descriptor is unavailable`);
    const descriptorBytes = new Uint8Array(await descriptor.arrayBuffer());
    const document = JSON.parse(new TextDecoder().decode(descriptorBytes));
    const manifest = document.manifest;
    if (manifest?.pluginId !== owner) throw Error(`${origin} delivered an unexpected ${owner} descriptor`);
    results.push({ origin, owner, path: "🔣️.json", label: manifest.label });
    if (strict) {
      parseLocalizedLabelV1(manifest.label, owner + " manifest label");
      const [receiptResponse, packResponse] = await Promise.all(["🧾️receipt.json", "🛂️.descriptor.semio"].map(path =>
        fetch(new URL(route + path, origin), { signal: AbortSignal.timeout(10_000) })));
      if (!receiptResponse.ok || !packResponse.ok) throw Error(`${origin} ${owner} package receipt or descriptor pack is unavailable`);
      const receipt = parseComponentReceiptV1(await receiptResponse.text());
      const { semanticSha256: digest } = verifySemanticDescriptorPairBytesV1(descriptorBytes, new Uint8Array(await packResponse.arrayBuffer()));
      if (receipt.profile !== "prototype" || receipt.pluginId !== owner || receipt.packageId !== document.packageId || receipt.semanticDescriptorSha256 !== digest) {
        throw Error(`${origin} ${owner} receipt differs from the delivered prototype descriptor`);
      }
      results.push({ origin, owner, path: "🧾️receipt.json", componentSha256: receipt.wasmSha256, sourceTreeDigest: receipt.sourceTreeDigest, descriptorSha256: digest });
    }
    const base = core.slice(0, -".core.wasm".length);
    const extraCores = root ? readdirSync(root).filter(name => name.startsWith(base) && /^\.core[0-9]+\.wasm$/u.test(name.slice(base.length))).sort() : [];
    for (const path of ["🌉️bridge.js", base + ".js", core, ...extraCores]) {
      const response = await fetch(new URL(route + path, origin), { signal: AbortSignal.timeout(30_000) });
      const type = response.headers.get("content-type") ?? "";
      if (!response.ok || !response.body || !type.includes(path.endsWith(".wasm") ? "application/wasm" : "javascript")) {
        throw Error(`${origin} ${owner}/${path} returned ${response.status} ${type}`);
      }
      const hash = createHash("sha256");
      let bytes = 0;
      for await (const chunk of response.body) {
        hash.update(chunk);
        bytes += chunk.byteLength;
      }
      const digest = hash.digest("hex");
      if (root) {
        const staged = createHash("sha256");
        for await (const chunk of createReadStream(join(root, path))) staged.update(chunk);
        if (staged.digest("hex") !== digest) throw Error(`${origin} ${owner}/${path} differs from the selected staging directory`);
      }
      results.push({ origin, owner, path, bytes, sha256: digest });
    }
  }
}
console.log(JSON.stringify(results, null, 2));
