import { resolve, relative } from "node:path";
import { pathToFileURL } from "node:url";
import { isDeepStrictEqual } from "node:util";

const [mode, workspace, targetRoot, staged, installed, linked] = Bun.argv.slice(2);
if (mode !== "--check" && mode !== "--write") throw Error("Choose --check or --write");
const base = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
const loadTool = (path: string) => import(pathToFileURL(resolve(workspace, base, path)).href);
const { componentStageTargetV1, settleComponentDescriptorV1 } = await loadTool("🖨️describe/🧩️component-stage/🟦️.ts");
const { verifySemanticDescriptorPairBytesV1 } = await loadTool("📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts");

const jsonName = "🔣️.json", packName = "🛂️.descriptor.semio";
const sha = (bytes: Uint8Array) => new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
const bytes = (directory: string, name: string) => Bun.file(resolve(directory, name)).bytes();
const hashFile = async (path: string) => {
  const hasher = new Bun.CryptoHasher("sha256");
  for await (const chunk of Bun.file(path).stream()) hasher.update(chunk);
  return hasher.digest("hex");
};
const [jsonBytes, packBytes, installJson, installPack, receipt, sources] = await Promise.all([
  bytes(staged, jsonName), bytes(staged, packName), bytes(installed, jsonName), bytes(installed, packName),
  Bun.file(resolve(installed, "🧾️receipt.json")).json(), Bun.file(resolve(installed, "🧾️sources.json")).json(),
]);
const pair = verifySemanticDescriptorPairBytesV1(jsonBytes, packBytes);
if (receipt.schema !== "semio.plugin.component-receipt/v1" || sources.sourceTreeDigest !== receipt.sourceTreeDigest ||
    receipt.profile !== "prototype" || receipt.target !== "wasm32-wasip2" || receipt.pluginId !== "bim" ||
    pair.pluginId !== receipt.pluginId || pair.packageId !== receipt.packageId ||
    pair.semanticSha256 !== receipt.semanticDescriptorSha256 || sha(packBytes) !== sha(installPack) ||
    sha(jsonBytes) !== sha(installJson)) throw Error("Staged pair, installed pair and model receipt disagree");
const modelHashes = [];
for (const path of [linked, resolve(staged, "component.wasm"), resolve(installed, "📦️component.wasm")]) {
  if (Bun.file(path).size !== receipt.wasmBytes) throw Error("BIM model length changed at " + path);
  modelHashes.push(await hashFile(path));
}
if (!modelHashes.every(hash => hash === receipt.wasmSha256)) throw Error("BIM linked and installed file hashes differ");

const schemaIndex = "🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index.json";
let liveFindings: string[] = [];
for (let offset = 0; offset < sources.rows.length; offset += 16) {
  await Promise.all(sources.rows.slice(offset, offset + 16).map(async ([path, hash]: [string, string]) => {
    if (sha(await bytes(targetRoot, path)) !== hash) throw Error("Canonical snapshot source changed: " + path);
    if (sha(await bytes(workspace, path)) !== hash) liveFindings.push(path);
  }));
}
if (liveFindings.some(path => path !== schemaIndex)) throw Error("Live BIM build inputs changed: " + liveFindings.join(", "));
if (liveFindings.length) {
  const [before, after] = await Promise.all([Bun.file(resolve(targetRoot, schemaIndex)).json(), Bun.file(resolve(workspace, schemaIndex)).json()]);
  const added = new Set([
    "🏢️semio-tech/🎡️play/🔨️modules/🎯️selection",
    "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev",
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library",
  ]);
  if (!isDeepStrictEqual(Object.fromEntries(Object.entries(before).filter(([key]) => key !== "roots")),
      Object.fromEntries(Object.entries(after).filter(([key]) => key !== "roots")))) throw Error("Schema index structure changed");
  const roots = structuredClone(after.roots);
  delete roots[[...added][0]];
  delete roots[[...added][1]]?.["semio.os.dev.testing.journeys.receipts.v1"];
  delete roots[[...added][2]]?.["schema://repo.cargo/ManifestGateV1"];
  if (!isDeepStrictEqual(roots, before.roots)) throw Error("A recorded schema lookup changed");
}
const manifest = "🌎️hub/🧩️compositions/🏙️bim/🧩️component/📦️packages/🦀️rust/Cargo.toml";
const target = componentStageTargetV1(workspace, manifest);
if (target.pluginId !== pair.pluginId || target.packageId !== pair.packageId || target.role !== pair.role) throw Error("Generated pair names a different owner");
const old = [sha(await bytes(target.ownerRoot, jsonName)), sha(await bytes(target.ownerRoot, packName))];
let rewritten = 0;
if (mode === "--write") {
  rewritten = settleComponentDescriptorV1(workspace, target, { profile: receipt.profile, directory: staged }, { jsonBytes, packBytes }, "write").length;
  const [actualJson, actualPack] = await Promise.all([bytes(target.ownerRoot, jsonName), bytes(target.ownerRoot, packName)]);
  verifySemanticDescriptorPairBytesV1(actualJson, actualPack);
  if (sha(actualJson) !== sha(jsonBytes) || sha(actualPack) !== sha(packBytes)) throw Error("Canonical pair was replaced");
}
console.log(JSON.stringify({ mode, owner: relative(workspace, target.ownerRoot), old, jsonSha256: sha(jsonBytes),
  packedSha256: sha(packBytes), wasmSha256: receipt.wasmSha256, sources: sources.rows.length, liveFindings, rewritten }));
