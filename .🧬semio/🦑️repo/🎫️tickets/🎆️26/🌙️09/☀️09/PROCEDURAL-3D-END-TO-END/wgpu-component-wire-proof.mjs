/** 🧾️ Verifies the mounted and activated component bytes at their ordinary browser URLs. */
import { createHash } from "node:crypto";
import { createReadStream, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { parseLocalizedLabelV1 } from "../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🏷️localized-labels/🟦️.ts";
import { parseComponentReceiptV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import { verifySemanticDescriptorPairBytesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";

import { builtPluginModulesRootIn, developmentRuntimeRoot, readActivationReceipt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";

import { activationComponentDigestV1, activationFilesDigest } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔖️identity/🟦️.ts";
import { canonicalReactInput, canonicalReactLease, canonicalReactOrigin, canonicalInstalledBytes } from "./🔍️canonical-react-lease.mjs";
import { validateReactInstall } from "./🔍️watch-evidence.mjs";
import { requireCanonicalComponentActivation } from "./🔍️canonical-wgpu-identity.mjs";
import { verifyGeneration3dSourceCoverage, generation3dCatalogEvidence } from "./generation3d-source-proof.mjs";
import { artifactFiles } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import { PREVIEW2_VENDOR_RELATIVE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🕸️imports/🟦️.ts";
import { MODULE_SHARD_DIRECTORY } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { FONT_ASSET } from "../../../../../../../🧰️framework/🔨️modules/🖼️canvas/🔤️fonts/🟦️.ts";
import { sourceCutProductsRootV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📂️paths/📸️source-cut/🟦️.ts";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import { frameworkOsViteArtifactPathsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🟦️.ts";
import { MODULE_EXTENSION_ROUTE, MODULE_PLUGIN_ROUTE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts";


const args = process.argv.slice(2);
const activationOptions = args.filter(arg => arg.startsWith("--activated="));
const renderer = activationOptions[0]?.slice("--activated=".length);
if (activationOptions.length > 1 || (renderer !== undefined && renderer !== "react" && renderer !== "wgpu")) {
  throw Error("Expected one canonical activation mode: --activated=react or --activated=wgpu");
}
const strict = renderer !== undefined || args.includes("--require-current");
const cutOptions = args.filter(arg => arg.startsWith("--wgpu-cut="));
if (cutOptions.length > 1 || (cutOptions.length && (renderer !== "wgpu" || !/^[a-f0-9]{64}$/u.test(cutOptions[0].slice(11))))) throw Error("Exact WGPU source cut required");
const wgpuCut = cutOptions.length ? cutOptions[0].slice(11) : undefined;
const markerOptions = args.filter(arg => arg.startsWith("--react-marker="));
if ((renderer === "react" && markerOptions.length !== 1) || (renderer !== "react" && markerOptions.length)) throw Error("Canonical React requires one explicit run marker");
const origins = args.filter(arg => arg !== "--require-current" && !arg.startsWith("--activated=") && !arg.startsWith("--react-marker=") && !arg.startsWith("--wgpu-cut="));
if (!origins.length) origins.push("http://127.0.0.1:6119");
let packages = [
  { route: "/🔌️plugin-modules/🌊️flow/", core: "semio_hub_flow_component.core.wasm", owner: "flow", root: process.env.SEMIO_PROBE_FLOW_MODULE_DIR },
  { route: "/🔌️plugin-modules/🌀️procedural/", core: "semio_hub_procedural_component.core.wasm", owner: "procedural", root: process.env.SEMIO_PROBE_RUNTIME_DIR && join(process.env.SEMIO_PROBE_RUNTIME_DIR, "components", "🌀️procedural") },
  { route: "/🧩️extension-modules/🧊️flow-extension-brep/", core: "semio_s_plugin_flow_brep_component.core.wasm", owner: "flow-extension-brep", root: process.env.SEMIO_PROBE_BREP_MODULE_DIR },
  { route: "/🧩️extension-modules/🧮️flow-extension-math/", core: "semio_s_plugin_flow_math_component.core.wasm", owner: "flow-extension-math", root: process.env.SEMIO_PROBE_MATH_MODULE_DIR },
];
let reactSelected, catalogEvidence;
if (renderer) {
  const workspace = process.cwd();
  let reactMarker;
  if (renderer === "react") {
    reactMarker = JSON.parse(readFileSync(markerOptions[0].slice("--react-marker=".length), "utf8"));
    if (!reactMarker.selected || !reactMarker.input || reactMarker.firstComplete !== true || !Number.isFinite(reactMarker.deadline) || Date.now() > reactMarker.deadline) throw Error("Canonical React marker is incomplete or expired");
    const input=reactMarker.input, admitted=canonicalReactInput({SEMIO_PROBE_OWNER:input.owner,SEMIO_PROBE_SERVE_LOG:input.logPath,SEMIO_PROBE_SERVE_AFTER:String(input.notBefore),SEMIO_PROBE_SOURCE_CUT:input.cut});
    if(JSON.stringify(admitted)!==JSON.stringify(input))throw Error("Canonical React marker input differs");
    reactSelected = canonicalReactLease(workspace, reactMarker.input, reactMarker.selected);
    if (!reactSelected || origins.length !== 1 || origins[0] !== canonicalReactOrigin(reactSelected.lease)) throw Error("Canonical React origin differs from the leased instance");
  }
  const digest = wgpuCut ?? (reactMarker && reactMarker.input.cut !== "live" ? reactMarker.input.cut : undefined);
  const sourceCut = digest ? { version: 1, sourceDigest: digest } : undefined;
  const runtime = developmentRuntimeRoot(workspace, "generation3d", "prototype", renderer, sourceCut);
  const instance = renderer === "react" ? { moduleRoot: reactSelected.layout.modules, activationRoot: reactSelected.layout.activation, extensionsRoot: reactSelected.layout.extensions } : undefined;
  const modules = instance?.moduleRoot ?? builtPluginModulesRootIn(workspace, "prototype", sourceCut);
  const extensions = instance?.extensionsRoot ?? join(runtime, "extensions");
  const receipt = readActivationReceipt(instance?.activationRoot ?? join(runtime, "activation"));
  const sharedReceipt = renderer === "react" ? readActivationReceipt(join(runtime, "activation")) : receipt;
  if (receipt.variant !== "generation3d" || receipt.profile !== "prototype") throw Error("Unexpected canonical activation");
  catalogEvidence=await generation3dCatalogEvidence(workspace,digest ?? "live");
  const deployment = verifyGeneration3dSourceCoverage(catalogEvidence.sourceRoot, modules, receipt.plugins, catalogEvidence.projection);
  const activatedById = new Map(receipt.plugins.map(row => [row.pluginId, row]));
  let supportDigest;
  if (renderer === "wgpu") {
    const support = new Map();
    for (const directory of [PREVIEW2_VENDOR_RELATIVE, MODULE_SHARD_DIRECTORY]) for (const [name, path] of artifactFiles(join(modules, directory))) support.set(join(directory, name), path);
    const currentProducts = repositoryCachePartitionRootDataV1(workspace, "products");
    const products = sourceCut ? sourceCutProductsRootV1(currentProducts, sourceCut) : currentProducts;
    support.set(FONT_ASSET, join(frameworkOsViteArtifactPathsV1(products, "prototype").fonts, FONT_ASSET));
    supportDigest = await activationFilesDigest(support);
  }
  packages = [];
  for (const { pluginId: owner, directoryName, role } of deployment) {
    const activated = activatedById.get(owner);
    const isExtension = role === "extension";
    const route = `${isExtension ? MODULE_EXTENSION_ROUTE : MODULE_PLUGIN_ROUTE}/${directoryName}/`;
    const module = join(modules, directoryName);
    const root = isExtension ? join(extensions, directoryName) : module;
    const cores = readdirSync(module).filter(name => name.endsWith(".core.wasm"));
    if (cores.length !== 1) throw Error(`Expected one primary browser core for ${owner}`);
    const rawModule = module;
    const componentDigest = await activationComponentDigestV1(rawModule);
    requireCanonicalComponentActivation(renderer, owner, activated.artifactSha256, componentDigest, supportDigest);
    if (isExtension) {
      const install = JSON.parse(readFileSync(join(root, "📥️install.json"), "utf8"));
      const shared = sharedReceipt.plugins.find(plugin => plugin.pluginId === owner);
      const sourceActivation = renderer === "react" && install.packageHash !== activated.artifactSha256 ? shared : activated;
      if (renderer === "react") validateReactInstall(install, sourceActivation, owner, route);
      else if (!sourceActivation || install.extensionId !== owner || install.moduleUrl !== route + "🌉️bridge.js" ||
          install.packageHash !== sourceActivation.artifactSha256 || install.installedAt !== sourceActivation.rebuiltAt) {
        throw Error(`Canonical extension install differs from activation: ${owner}`);
      }
    }
    packages.push({ route, core: cores[0], owner, root, rawModule });
  }
}

const results = [];

for (const origin of origins) {
  for (const { route, core, owner, root, rawModule } of packages) {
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
      const receiptText = await receiptResponse.text();
      const pack = new Uint8Array(await packResponse.arrayBuffer());
      if (renderer) {
        for (const [name, bytes] of [["🔣️.json", descriptorBytes], ["🧾️receipt.json", receiptText], ["🛂️.descriptor.semio", pack]]) {
          if (!Buffer.from(bytes).equals(readFileSync(join(root, name))) || (rawModule && !Buffer.from(bytes).equals(readFileSync(join(rawModule, name))))) throw Error(`${origin} ${owner}/${name} differs from the activated package`);
        }
      }
      const receipt = parseComponentReceiptV1(receiptText);
      const { semanticSha256: digest } = verifySemanticDescriptorPairBytesV1(descriptorBytes, pack);
      if (receipt.profile !== "prototype" || receipt.pluginId !== owner || receipt.packageId !== document.packageId || receipt.semanticDescriptorSha256 !== digest) {
        throw Error(`${origin} ${owner} receipt differs from the delivered prototype descriptor`);
      }
      results.push({ origin, owner, path: "🧾️receipt.json", componentSha256: receipt.wasmSha256, sourceTreeDigest: receipt.sourceTreeDigest, descriptorSha256: digest });
    }
    const base = core.slice(0, -".core.wasm".length);
    const extraCores = root ? readdirSync(rawModule ?? root).filter(name => name.startsWith(base) && /^\.core[0-9]+\.wasm$/u.test(name.slice(base.length))).sort() : [];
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
        if (rawModule && rawModule !== root) {
          const owned = createHash("sha256");
          if (path.endsWith(".js")) owned.update(canonicalInstalledBytes(path, readFileSync(join(rawModule, path))));
          else for await (const chunk of createReadStream(join(rawModule, path))) owned.update(chunk);
          if (owned.digest("hex") !== digest) throw Error(`${origin} ${owner}/${path} differs from the activated component`);
        }
      }
      results.push({ origin, owner, path, bytes, sha256: digest });
    }
  }
}
if (reactSelected && !canonicalReactLease(process.cwd(), reactSelected.input, reactSelected)) throw Error("Canonical React lease vanished during wire proof");
if(catalogEvidence){const after=await generation3dCatalogEvidence(process.cwd(),catalogEvidence.cut);if(JSON.stringify(after.hashes)!==JSON.stringify(catalogEvidence.hashes))throw Error("Canonical catalog changed during wire proof");results.unshift({kind:"catalog",cut:catalogEvidence.cut,sha256:catalogEvidence.hashes});}
console.log(JSON.stringify(results, null, 2));
