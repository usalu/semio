import { createHash } from "node:crypto";
import { createReadStream, readFileSync } from "node:fs";
import { join, resolve } from "node:path";

const [cutArg, stageArg, expectedSha] = process.argv.slice(2);
if (!cutArg || !stageArg || !/^[a-f0-9]{64}$/.test(expectedSha ?? "")) throw new Error("Expected a held source, a standard staged artifact, and its SHA-256");
const root = process.cwd(), cut = resolve(cutArg), stage = resolve(stageArg);
const plugin = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
const { componentStageTargetV1, settleComponentDescriptorV1 } = await import(join(cut, plugin, "🖨️describe/🧩️component-stage/🟦️.ts"));
const { verifySemanticDescriptorPairBytesV1 } = await import(join(cut, plugin, "📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts"));
const owner = "🌎️hub/🧩️compositions/🖍️draw/🧩️component";
const jsonName = "🔣️.json", packName = "🛂️.descriptor.semio";
const digest = createHash("sha256");
for await (const bytes of createReadStream(join(stage, "component.wasm"))) digest.update(bytes);
if (digest.digest("hex") !== expectedSha) throw new Error("Staged component digest changed");

const target = componentStageTargetV1(root, join(owner, "📦️packages", "🦀️rust", "Cargo.toml"));
const jsonBytes = readFileSync(join(stage, jsonName)), packBytes = readFileSync(join(stage, packName));
const pair = verifySemanticDescriptorPairBytesV1(jsonBytes, packBytes);
if (pair.pluginId !== "draw" || pair.packageId !== target.packageId || pair.role !== target.role) throw new Error("Unexpected staged Draw descriptor identity");

const originals = [jsonName, packName].map(name => readFileSync(join(cut, owner, name)));
const live = [jsonName, packName].map(name => readFileSync(join(root, owner, name)));
if (live[0].equals(jsonBytes) && live[1].equals(packBytes)) {
  console.log("Authored Draw descriptor pair already matches the staged emission");
} else {
  if (!live.every((bytes, index) => bytes.equals(originals[index]))) throw new Error("Authored descriptor changed after the held source was captured");
  const changes = settleComponentDescriptorV1(root, target, { profile: "prototype", directory: stage }, { jsonBytes, packBytes }, "write");
  if (!readFileSync(join(root, owner, jsonName)).equals(jsonBytes) || !readFileSync(join(root, owner, packName)).equals(packBytes)) throw new Error("Authored pair did not settle to the verified emission");
  console.log(JSON.stringify({ plugin: pair.pluginId, semanticSha256: pair.semanticSha256, changes }));
}
