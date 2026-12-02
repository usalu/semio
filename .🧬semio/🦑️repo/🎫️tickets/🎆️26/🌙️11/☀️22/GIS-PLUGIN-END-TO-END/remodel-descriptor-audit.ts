import { readFileSync } from "node:fs";
import { resolve } from "node:path";
const root = process.cwd();
const schemaRoot = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry";
const { decodeRegistryDescriptorV1 } = await import(resolve(root, schemaRoot, "🧬️schema/🟦️.ts"));
const bytes = readFileSync(resolve(root, "🌎️hub/🧩️compositions/📸️remodel/🧩️component/🔣️.json"));
const value = JSON.parse(bytes.toString("utf8"));
for (const [name, candidate] of [["committed", bytes], ["hypothetical label", new TextEncoder().encode(JSON.stringify({ ...value, manifest: { ...value.manifest, label: { native: { en: "Remodel", de: "Umbau" }, reuse: { en: "Remodel", de: "Umbau" } } } }))]] as const) {
  try { decodeRegistryDescriptorV1(candidate); console.log(`${name}: valid`); } catch (error) { console.log(`${name}: ${String(error)}`); }
}
const { decodeDescriptorPairBytesV1, validateSemanticCatalogDescriptorValue } = await import(resolve(root, schemaRoot, "✅️catalog-verification/🧬️descriptor-pair/🟦️.ts"));
const pack = readFileSync(resolve(root, "🌎️hub/🧩️compositions/📸️remodel/🧩️component/🛂️.descriptor.semio"));
try {
  const pair = decodeDescriptorPairBytesV1(bytes, pack);
  console.log(`committed pair: canonical and consistent (${pair.entry.pluginId})`);
  pair.record.manifest.label = { native: { en: "Remodel", de: "Umbau" }, reuse: { en: "Remodel", de: "Umbau" } };
  try { validateSemanticCatalogDescriptorValue(pair.entry, pair.record); console.log("hypothetical label: semantic catalog shape valid"); } catch (error) { console.log(`hypothetical label semantic shape: ${String(error)}`); }
} catch (error) { console.log(`committed pair: ${String(error)}`); }
