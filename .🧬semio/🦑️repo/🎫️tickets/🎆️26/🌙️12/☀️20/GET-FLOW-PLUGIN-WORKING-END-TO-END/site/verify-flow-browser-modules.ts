import { createHash } from "node:crypto";
import { readdir, readFile, lstat } from "node:fs/promises";
import { isAbsolute, join, resolve } from "node:path";
import { parseComponentReceiptV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import { parseComponentSourcesV1, componentSourceVerdictV1, liveSourceSha256V1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { admitTranspileReceiptV1, selectedTranspileCoresV1, verifyPublishedCoresV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️transpile-receipt/🟦️.ts";
import roster from "../candidate-components.json" with { type: "json" };

const expected = roster.components.filter(row => row.pluginId === "flow" || row.pluginId.startsWith("flow-extension-"));
const extensions = "✏️s/🔌️plugins/🌊️flow/🧩️extensions";
const flowManifest = "🌎️hub/🧩️compositions/🌊️flow/🧩️component/📦️packages/🦀️rust/Cargo.toml";
const suffix = "🧩️component/📦️packages/🦀️rust/Cargo.toml";
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
function assert(condition: unknown, message: string): asserts condition {
  if (!condition) throw Error(message);
}

export async function authoredFlowOwnersV1(sourceRoot: string) {
  assert(isAbsolute(sourceRoot), "The pinned source root must be absolute");
  const paths = [flowManifest];
  for (const dir of await readdir(join(sourceRoot, extensions), { withFileTypes: true })) {
    if (dir.isDirectory()) paths.push(join(extensions, dir.name, suffix));
  }
  const owners = new Map<string, { manifest: string; base: string }>();
  for (const path of paths) {
    let text: string;
    try { text = await readFile(join(sourceRoot, path), "utf8"); }
    catch (error: any) { if (error.code === "ENOENT" && path !== flowManifest) continue; throw error; }
    const cargo: any = Bun.TOML.parse(text);
    const metadata = cargo.package?.metadata;
    const pkg = metadata?.component?.package;
    const row = expected.find(item => item.packageId === pkg);
    if (!row) continue;
    assert(metadata.semio?.["component-kind"] === row.role && metadata.semio?.["deployment-directory"] === row.directory,
      "Authored identity differs for " + row.pluginId);
    assert(typeof cargo.package.name === "string" && !owners.has(row.pluginId), "Invalid or duplicate owner for " + row.pluginId);
    const base = cargo.lib?.name ?? cargo.package.name.replaceAll("-", "_");
    assert(/^[a-zA-Z0-9_]+$/.test(base), "Invalid component base for " + row.pluginId);
    owners.set(row.pluginId, { manifest: path.split("\\").join("/"), base });
  }
  assert(expected.length === 10 && owners.size === expected.length, "Pinned source does not contain all ten distinct authored Flow owners");
  return owners;
}

async function indexedFile(root: string, name: string) {
  assert(typeof name === "string" && name.length > 0 && !name.includes("\\") &&
    !name.startsWith("/") && name.split("/").every(part => part && part !== "." && part !== ".."),
    "Unsafe indexed path: " + name);
  let current = root;
  for (const part of name.split("/")) {
    current = join(current, part);
    assert(!(await lstat(current)).isSymbolicLink(), "Symlink in indexed path: " + name);
  }
  assert((await lstat(current)).isFile(), "Indexed path is not a file: " + name);
  return Bun.file(current);
}

export async function verifyManagedFlowModuleV1(directory: string, row: typeof expected[number], owner: { manifest: string; base: string }, sourceRoot: string) {
  const read = async (name: string) => (await indexedFile(directory, name)).bytes();
  const receiptBytes = await read("🧾️receipt.json");
  const receipt = parseComponentReceiptV1(new TextDecoder().decode(receiptBytes));
  assert(receipt.profile === "release" && receipt.target === "wasm32-wasip2" &&
    receipt.pluginId === row.pluginId && receipt.packageId === row.packageId, "Receipt identity/profile/target mismatch");
  const [descriptorBytes, descriptorRaw, sourcesRaw, transpileRaw, indexRaw] = await Promise.all([
    read("🛂️.descriptor.semio"), read("🔣️.json"), read("🧾️sources.json"), read("🧾️transpile.json"), read(".semio-artifact.json")
  ]);
  const json = (bytes: Uint8Array) => JSON.parse(new TextDecoder().decode(bytes));
  const descriptor = json(descriptorRaw), sources = parseComponentSourcesV1(new TextDecoder().decode(sourcesRaw)), index = json(indexRaw);
  const transpile = admitTranspileReceiptV1(json(transpileRaw));
  assert(descriptor.packageId === row.packageId && descriptor.role === row.role && descriptor.manifest?.pluginId === row.pluginId && sha(descriptorBytes) === receipt.semanticDescriptorSha256,
    "Descriptor identity or digest mismatch");
  assert(sources.schema === "semio.plugin.component-sources/v1" && sources.sourceTreeDigest === receipt.sourceTreeDigest,
    "Captured source digest mismatch");
  const verdict = componentSourceVerdictV1(receipt.sourceTreeDigest, sources, path => liveSourceSha256V1(sourceRoot, path));
  assert(verdict.kind === "current", "Captured sources differ from pinned source root: " + JSON.stringify(verdict));
  assert(transpile.profile === "release" && transpile.componentReceiptSha256 === sha(receiptBytes) &&
    transpile.rawComponentSha256 === receipt.wasmSha256 && transpile.transpile.key.tools.base === owner.base,
    "Transpile receipt binding or component base mismatch");
  const required = ["🧾️receipt.json", "🛂️.descriptor.semio", "🔣️.json", "🧾️sources.json", "🧾️transpile.json", "🌉️bridge.js", owner.base + ".js"];
  assert(index.version === 1 && index.owner === owner.manifest + ":browser" && Array.isArray(index.files) &&
    index.files.every((x: unknown) => typeof x === "string") && new Set(index.files).size === index.files.length &&
    required.every(name => index.files.includes(name)), "Managed artifact index is incomplete or owner differs");
  const selected = selectedTranspileCoresV1(transpile);
  assert(selected.some(core => core.path === owner.base + ".core.wasm"), "Primary core is missing from transpile receipt");
  const coreNames = index.files.filter((name: string) => name.startsWith(owner.base + ".core") && name.endsWith(".wasm"));
  assert(coreNames.length === selected.length && selected.every(core => coreNames.includes(core.path)), "Indexed core coverage differs");
  for (const name of index.files) await indexedFile(directory, name);
  const published = [];
  for (const core of selected) {
    const file = await indexedFile(directory, core.path);
    assert(Buffer.from(await file.slice(0, 8).bytes()).toString("hex") === "0061736d01000000", "Invalid core header: " + core.path);
    const hash = createHash("sha256");
    for await (const chunk of file.stream()) hash.update(chunk);
    published.push({ path: core.path, bytes: file.size, sha256: hash.digest("hex") });
  }
  verifyPublishedCoresV1(transpile, published);
  return { pluginId: row.pluginId, directory, sourceTreeDigest: receipt.sourceTreeDigest,
    descriptorSha256: receipt.semanticDescriptorSha256, componentSha256: receipt.wasmSha256,
    receiptSha256: sha(receiptBytes), cores: published.length, linkedBytesChecked: false };
}

if (import.meta.main) {
  const [sourceRoot, suppliedModules] = process.argv.slice(2);
  if (!sourceRoot || process.argv.length > 4) throw Error("Usage: verify-flow-browser-modules.ts <absolute pinned source root> [absolute release modules root]");
  const modules = suppliedModules ?? resolve(".cache/b/p/m/browser/release/modules");
  if (!isAbsolute(modules)) throw Error("The release modules root must be absolute");
  const owners = await authoredFlowOwnersV1(sourceRoot);
  let failed = false;
  for (const row of expected) {
    try { console.log(JSON.stringify(await verifyManagedFlowModuleV1(join(modules, row.directory), row, owners.get(row.pluginId)!, sourceRoot))); }
    catch (error) { failed = true; console.error(JSON.stringify({ pluginId: row.pluginId, directory: join(modules, row.directory), error: String(error) })); }
  }
  if (failed) process.exitCode = 1;
}
