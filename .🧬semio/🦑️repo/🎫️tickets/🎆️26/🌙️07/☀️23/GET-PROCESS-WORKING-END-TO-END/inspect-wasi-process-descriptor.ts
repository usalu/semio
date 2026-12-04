/** 🧬️ Reads the descriptor from the already staged Process browser component. */
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { fileSha256, sha } from "./publication-assets";

const [snapshot, staged, output] = process.argv.slice(2);
if (!snapshot || !staged || !output) throw new Error("Specify source snapshot, staged component, and output directory");
const snapshotAvailable = existsSync(snapshot);
const source = snapshotAvailable ? snapshot : resolve(import.meta.dir, "../../../../../../..");

const helper = resolve(source, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🛂️descriptor/🟦️.ts");
const { PLUGIN_DESCRIPTOR_PROBE_SOURCE, finalizePluginDescriptor } = await import(pathToFileURL(helper).href);
const retained = resolve(output, "../full-d1204-process-rejected-v4");
const retainedInventoryHash = "c6fa572b59d9c83729dba17605b7a0592b81c8ed570287844affef58bae719dc";
const vendorInventoryHash = "fa63200dfb0ac422989108a610ef75ba0878e55057a962f642ce256351cb7899";
const retainedComponent = resolve(retained, "component");
const retainedVendor = resolve(retained, "🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim");
function inventory(path: string, hash: string): [string, string][] {
  const bytes = readFileSync(path);
  if (sha(bytes) !== hash) throw new Error(`The retained Process probe inventory changed: ${path}`);
  return Object.entries(JSON.parse(bytes.toString("utf8")) as Record<string, string>);
}
const retainedFiles = inventory(`${retained}.inventory.json`, retainedInventoryHash);
const vendorFiles = inventory(`${retained}.vendor.json`, vendorInventoryHash);
const verifyRetained = async () => {
  for (const [directory, files] of [[retainedComponent, retainedFiles], [retainedVendor, vendorFiles]] as const) {
    for (const [file, hash] of files) {
      if (await fileSha256(resolve(directory, file)) !== hash) throw new Error(`The retained Process bundle differs from ${staged}: ${file}`);
    }
  }
};
await verifyRetained();
const entry = resolve(retainedComponent, "semio_hub_process_component.js");
const core = resolve(retainedComponent, "semio_hub_process_component.core.wasm");
const entryHash = await fileSha256(entry);
const coreHash = await fileSha256(core);
if (entryHash !== "d3887c1bfeaa44fe0e914840851d0e91a8f4e6d99ddc1b06fa267bf2be6735f8" || coreHash !== "c2c4180a59f0bcc1725d22319afe263903ff30fa2811c8945e5b4159ac825d08") throw new Error("The rejected Process bundle no longer matches the staged inputs");
const probe = spawnSync("node", ["--experimental-wasm-jspi", "--input-type=module", "--eval", PLUGIN_DESCRIPTOR_PROBE_SOURCE, entry], { encoding: "utf8", maxBuffer: 8 << 20 });
if (probe.status !== 0) throw new Error(probe.error?.message ?? probe.stderr);
const { pack, json } = finalizePluginDescriptor(Buffer.from(probe.stdout.trim(), "base64"), "process");
const descriptorHash = sha(pack);
if (descriptorHash !== "fc5ed43ed129441379a411ce7ca334bbfb489fa0309310bec841549e2c25320e") throw new Error(`The staged descriptor changed to ${descriptorHash}`);
if (entryHash !== await fileSha256(entry) || coreHash !== await fileSha256(core)) throw new Error("The staged bundle changed during the probe");
await verifyRetained();
const baseline = resolve(output, "../process-descriptor-before-fault-notice.semio");
const canonical = readFileSync(existsSync(baseline) ? baseline : resolve(source, "🌎️hub/🧩️compositions/🏭️process/🧩️component/🛂️.descriptor.semio"));
const canonicalHash = sha(canonical);
if (canonicalHash !== "43374e7e061bc78d95c40af570c98559ca9cf19592df346b2aec2fa4572ad046") throw new Error(`The held descriptor changed to ${canonicalHash}`);

const differences: { path: string; canonical: unknown; browser: unknown }[] = [];
function compare(canonical: unknown, browser: unknown, path: string): void {
  if (Object.is(canonical, browser)) return;
  if (canonical && browser && typeof canonical === "object" && typeof browser === "object" && Array.isArray(canonical) === Array.isArray(browser)) {
    const left = canonical as Record<string, unknown>, right = browser as Record<string, unknown>;
    for (const key of new Set([...Object.keys(left), ...Object.keys(right)])) {
      compare(left[key], right[key], path + "/" + key.replaceAll("~", "~0").replaceAll("/", "~1"));
    }
  } else differences.push({ path, canonical, browser });
}
compare(JSON.parse(finalizePluginDescriptor(canonical, "process").json), JSON.parse(json), "");
mkdirSync(output, { recursive: false });
writeFileSync(resolve(output, "browser.semio"), pack);
writeFileSync(resolve(output, "browser.json"), json);
writeFileSync(resolve(output, "differences.json"), JSON.stringify(differences, null, 2));
writeFileSync(resolve(output, "identity.json"), JSON.stringify({ descriptorDecoderSource: snapshotAvailable ? "held-snapshot" : "live-workspace", entryHash, coreHash, retainedInventoryHash, vendorInventoryHash, canonicalHash, descriptorHash, differences: differences.length }, null, 2));
