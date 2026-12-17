import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { componentStageTargetV1, settleComponentDescriptorV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧩️component-stage/🟦️.ts";
import { verifySemanticDescriptorPairBytesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";
import { DESCRIPTOR_JSON_FILENAME, DESCRIPTOR_PACK_FILENAME } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏗️component-build/🟦️.ts";

const root = resolve(import.meta.dir, "../../../../../../..");
const [input, priorPack, priorJson] = process.argv.slice(2);
assert.ok(input && priorPack && priorJson, "Specify the fresh descriptor directory and the expected existing pack and JSON hashes");
const directory = resolve(input);
const target = componentStageTargetV1(root, "🌎️hub/🧩️compositions/🏗️fem/🧩️component/📦️packages/🦀️rust/Cargo.toml");
const jsonBytes = readFileSync(join(directory, DESCRIPTOR_JSON_FILENAME));
const packBytes = readFileSync(join(directory, DESCRIPTOR_PACK_FILENAME));
const pair = verifySemanticDescriptorPairBytesV1(jsonBytes, packBytes);
assert.equal(pair.pluginId, target.pluginId);
assert.equal(pair.packageId, target.packageId);
assert.equal(pair.role, target.role);

const canonicalPack = join(target.ownerRoot, DESCRIPTOR_PACK_FILENAME);
const canonicalJson = join(target.ownerRoot, DESCRIPTOR_JSON_FILENAME);
const digest = (data: Uint8Array) => createHash("sha256").update(data).digest("hex");
const existingPack = readFileSync(canonicalPack);
const existingJson = readFileSync(canonicalJson);
if (!existingPack.equals(packBytes) || !existingJson.equals(jsonBytes)) {
  assert.equal(digest(existingPack), priorPack.toLowerCase(), "Existing FEM descriptor pack changed since inspection");
  assert.equal(digest(existingJson), priorJson.toLowerCase(), "Existing FEM descriptor JSON changed since inspection");
  const drift = settleComponentDescriptorV1(root, target, { profile: "prototype", directory }, { packBytes, jsonBytes }, "write");
  console.log(drift.join("\n"));
}
assert.ok(readFileSync(canonicalPack).equals(packBytes));
assert.ok(readFileSync(canonicalJson).equals(jsonBytes));
console.log(`FEM source descriptor ${pair.semanticSha256}`);
