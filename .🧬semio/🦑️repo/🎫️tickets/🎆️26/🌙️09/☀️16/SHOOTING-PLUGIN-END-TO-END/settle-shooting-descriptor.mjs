/** 🛂️ Settles the Shooting descriptor pair from a verified managed emitter output. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join, resolve} from "node:path";
import {pathToFileURL} from "node:url";

const workspace = process.cwd();
const generated = resolve(process.argv[2]);
const plugin = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
const open = path => import(pathToFileURL(join(workspace, plugin, path)).href);
const [{componentStageTargetV1, settleComponentDescriptorV1}, {verifySemanticDescriptorPairBytesV1}] = await Promise.all([
  open("🖨️describe/🧩️component-stage/🟦️.ts"),
  open("📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts"),
]);
const target = componentStageTargetV1(workspace, "🌎️hub/🧩️compositions/🎥️shooting/🧩️component/📦️packages/🦀️rust/Cargo.toml");
const copy = JSON.parse(readFileSync(join(generated, "d-in-receipt.json"), "utf8"));
const currentModel = join(workspace, ".cache/b/p/m/browser/prototype/component-models/b84891a5a8031bba4c6fd7d9");
const {generation} = JSON.parse(readFileSync(join(currentModel, "head.json"), "utf8"));
assert.match(generation, /^[a-f0-9]{24}$/u);
const current = JSON.parse(readFileSync(join(currentModel, generation, "🧾️receipt.json"), "utf8"));
const output = join(generated, "d");
const jsonName = "🔣️.json", packName = "🛂️.descriptor.semio";
const read = directory => ({jsonBytes: readFileSync(join(directory, jsonName)), packBytes: readFileSync(join(directory, packName))});
const emission = read(output);
const semantic = verifySemanticDescriptorPairBytesV1(emission.jsonBytes, emission.packBytes);
assert.equal(semantic.pluginId, target.pluginId);
assert.equal(semantic.packageId, target.packageId);
assert.equal(semantic.role, target.role);
for (const receipt of [copy, current]) {
  assert.equal(receipt.schema, "semio.plugin.component-receipt/v1");
  assert.equal(receipt.pluginId, target.pluginId);
  assert.equal(receipt.packageId, target.packageId);
  assert.equal(receipt.semanticDescriptorSha256, semantic.semanticSha256);
}
assert.equal(createHash("sha256").update(readFileSync(join(generated, "d-in.wasm"))).digest("hex"), copy.wasmSha256);
assert.deepEqual(read(join(currentModel, generation)), emission);

const before = read(target.ownerRoot);
const beforeHash = createHash("sha256").update(before.jsonBytes).update(before.packBytes).digest("hex");
if (process.argv[3] === "--write") {
  assert.equal(beforeHash, process.argv[4], "The authored pair changed after verification");
  settleComponentDescriptorV1(workspace, target, {profile:"prototype", directory:output}, emission, "write");
  assert.deepEqual(read(target.ownerRoot), emission);
}
console.log(JSON.stringify({pluginId:target.pluginId, owner:target.ownerRoot, semanticSha256:semantic.semanticSha256, beforeHash, written:process.argv[3] === "--write"}));
