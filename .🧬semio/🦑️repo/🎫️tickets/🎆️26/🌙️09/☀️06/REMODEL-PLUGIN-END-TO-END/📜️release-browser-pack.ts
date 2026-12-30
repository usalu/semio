/** 📦️ Applies the shared browser distribution pack to an isolated Remodel Pages candidate. */
import { resolve, sep } from "node:path";

const root = process.env.SEMIO_REMODEL_TICKET_SOURCE_ROOT ?? resolve(import.meta.dir, "../../../../../../..");
const { PACKED_SITE_POLICY_V1, packStaticSite } = await import(resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🟦️.ts"));

const candidate = process.argv[2];
if (process.argv.length !== 3 || !candidate) throw new Error("usage: release-browser-pack.ts <isolated Pages candidate>");
const directory = resolve(candidate);
const generated = resolve(import.meta.dir, "🗑️generated");
if (!directory.startsWith(generated + sep)) throw new Error("browser packing requires an isolated ticket output");
const worker = await Bun.file(resolve(directory, "🔌️plugin-modules/🧵️shard/🟨️shard-worker.js")).text();
if (!worker.includes("createPackedCoreLoaderV1") || !worker.includes("semio-packed:")) throw new Error("packed browser distribution requires the generated packed-core shard worker");
const files = await packStaticSite(directory);
const expectedCore = process.env.SEMIO_REMODEL_EXPECTED_CORE_SHA256;
if (expectedCore !== undefined) {
  const manifest: { files: Array<{ path: string; sha256: string }> } = await Bun.file(resolve(directory, PACKED_SITE_POLICY_V1.manifestFile)).json();
  const coreName = "🔌️plugin-modules/📸️remodel/semio_hub_remodel_component.core.wasm";
  const core = manifest.files.filter(({ path }) => path === coreName || path === coreName + ".gz.bin");
  if (!/^[0-9a-f]{64}$/.test(expectedCore) || core.length !== 1 || core[0].sha256 !== expectedCore) {
    throw new Error("packed Remodel core differs from the verified native release");
  }
}
console.log(`Packed browser distribution: ${files.length} files`);
