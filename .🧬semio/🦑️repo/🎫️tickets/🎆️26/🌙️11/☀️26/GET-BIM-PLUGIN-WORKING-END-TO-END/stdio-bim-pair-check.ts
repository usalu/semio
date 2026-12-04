import { createHash } from "node:crypto";
import { createReadStream, readFileSync } from "node:fs";
import { resolve, join } from "node:path";
import { pathToFileURL } from "node:url";

const root = process.cwd();
const owner = resolve(root, "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim");
const fixture = JSON.parse(readFileSync(join(owner, "🧪️tests/🗂️registered-surfaces/🔣️.json"), "utf8"));
const verifier = await import(pathToFileURL(resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts")).href);
const key = (row: any) => JSON.stringify([row.id, row.schema, row.owner]);
function checkRows(rows: any) {
  if (!Array.isArray(rows) || rows.length !== 4 || new Set(rows.map(key)).size !== 4 || JSON.stringify(rows.map(key).sort()) !== JSON.stringify(fixture.hostedArtifactKinds.map(key).sort())) throw Error("descriptor hosted kind identities do not match the four-kind fixture");
}
const args = process.argv.slice(2);
if (args.length === 1 && args[0] === "--self-test") {
  const { encodePackValue } = await import(pathToFileURL(resolve(root, "🧰️framework/🔨️modules/🎁️packs/🟦️.ts")).href);
  const value = JSON.parse(readFileSync(join(owner, "🧩️component/🔣️.json"), "utf8"));
  value.manifest.hostedArtifactKinds = structuredClone(fixture.hostedArtifactKinds);
  const bytes = Buffer.from(JSON.stringify(value)), packed = encodePackValue(value);
  verifier.verifySemanticDescriptorPairBytesV1(bytes, packed); checkRows(value.manifest.hostedArtifactKinds);
  for (const bad of [value.manifest.hostedArtifactKinds.slice(1), [value.manifest.hostedArtifactKinds[0], ...value.manifest.hostedArtifactKinds.slice(0, 3)]]) {
    let rejected = false; try { checkRows(bad); } catch { rejected = true; } if (!rejected) throw Error("invalid hosted kinds accepted");
  }
  let rejected = false; try { verifier.verifySemanticDescriptorPairBytesV1(Buffer.from(JSON.stringify({ ...value, packageId: "wrong" })), packed); } catch { rejected = true; } if (!rejected) throw Error("mismatched pair accepted");
  console.log("synthetic canonical pair accepted; missing, duplicate and mismatched cases rejected"); process.exit(0);
}
if (args.length !== 0 && (args.length !== 4 || args[0] !== "--artifact" || args[2] !== "--source-digest" || !/^[0-9a-f]{64}$/.test(args[3]))) throw Error("usage: stdio-bim-pair-check.ts [--artifact <model-artifact-dir> --source-digest <sha256>]");
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const ownerDir = join(owner, "🧩️component");
const json = readFileSync(join(ownerDir, "🔣️.json"));
const pack = readFileSync(join(ownerDir, "🛂️.descriptor.semio"));
const pair = verifier.verifySemanticDescriptorPairBytesV1(json, pack);
if (pair.pluginId !== "stdio-bim") throw Error("descriptor plugin identity is not stdio-bim");
const rows = JSON.parse(json.toString("utf8")).manifest.hostedArtifactKinds;
checkRows(rows);
let artifact: unknown = null;
if (args.length) {
  const dir = resolve(args[1]);
  const receipt = JSON.parse(readFileSync(join(dir, "🧾️receipt.json"), "utf8"));
  if (receipt.schema !== "semio.plugin.component-receipt/v1" || receipt.pluginId !== "stdio-bim" || receipt.semanticDescriptorSha256 !== sha(pack) || receipt.sourceTreeDigest !== args[3]) throw Error("model receipt identity, semantic digest or source digest differs");
  if (!readFileSync(join(dir, "🔣️.json")).equals(json) || !readFileSync(join(dir, "🛂️.descriptor.semio")).equals(pack)) throw Error("committed pair differs from selected model artifact");
  const hash = createHash("sha256"); let size = 0;
  for await (const chunk of createReadStream(join(dir, "📦️component.wasm"))) { hash.update(chunk); size += chunk.length; }
  if (size !== receipt.wasmBytes || hash.digest("hex") !== receipt.wasmSha256) throw Error("model Wasm differs from receipt");
  artifact = { sourceTreeDigest: receipt.sourceTreeDigest, wasmSha256: receipt.wasmSha256, wasmBytes: size };
}
if (!readFileSync(join(ownerDir, "🔣️.json")).equals(json) || !readFileSync(join(ownerDir, "🛂️.descriptor.semio")).equals(pack)) throw Error("descriptor pair changed while being checked");
console.log(JSON.stringify({ pluginId: pair.pluginId, jsonSha256: sha(json), packSha256: sha(pack), hostedKinds: rows.length, artifact }));
