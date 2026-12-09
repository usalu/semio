import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import Ajv from "ajv";

const root = process.cwd();
const cut = "/Users/ueli/.lv/o/3f08/c/32e77b85f899";
const stage = ".cache/b/r/m/components/runs/wi9eoF9/w/31834dcb3d817526bae2fd5a";
const owner = "🌎️hub/🧩️compositions/📐️cad/🧩️component";
const plugin = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
const hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const fail = (message: string): never => { throw new Error(message); };
const roots = ["✏️s/🔌️plugins/📐️cad", "🌎️hub/🧩️compositions/📐️cad", "🧰️framework/🔨️modules/🛂️manifest", `${plugin}/🏗️builder`];
const reorder = "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/Cargo.toml";
for (const base of roots) {
  const collect = async (directory: string) => { const paths = new Set<string>(); for await (const path of new Bun.Glob("**/*.{rs,toml}").scan({ cwd: resolve(directory, base), onlyFiles: true })) paths.add(path); return paths; };
  const live = await collect(root), captured = await collect(cut);
  if (live.size !== captured.size || [...live].some(path => !captured.has(path))) fail(`source set changed: ${base}`);
  for (const path of live) {
    const relative = `${base}/${path}`, current = readFileSync(resolve(root, relative)), prior = readFileSync(resolve(cut, relative));
    if (current.equals(prior)) continue;
    if (relative !== reorder || current.toString().split("\n").sort().join("\n") !== prior.toString().split("\n").sort().join("\n")) fail(`source changed: ${relative}`);
  }
}
const marker = JSON.parse(readFileSync(resolve(root, stage, ".semio-artifact.json"), "utf8"));
if (marker.version !== 1 || marker.owner !== `${owner}/📦️packages/🦀️rust/Cargo.toml` || JSON.stringify(marker.files) !== JSON.stringify(["component.wasm"])) fail("artifact marker changed");
const jsonBytes = readFileSync(resolve(root, stage, "🔣️.json"));
const packBytes = readFileSync(resolve(root, stage, "🛂️.descriptor.semio"));
const oldJson = readFileSync(resolve(root, owner, "🔣️.json"));
const oldPack = readFileSync(resolve(root, owner, "🛂️.descriptor.semio"));
if (hash(oldJson) !== "d7927c013957adc65e7d1ddb9882c543e7b889c6048e4b90dc64fcfb5d117290" || hash(oldPack) !== "b95dd0e3b22f3068775682f46ab612739bfaed09f67a7ef02001e9f390acf306") fail("committed pair changed since inspection");
const schema = JSON.parse(readFileSync(resolve(root, plugin, "📇️registry/🛂️descriptor-verification/🧬️schema/🔣️.json"), "utf8"));
const validate = new Ajv({ strict: false, allErrors: true }).compile(schema);
if (!validate(JSON.parse(jsonBytes.toString("utf8")))) fail(`Ajv schema refusal: ${JSON.stringify(validate.errors)}`);
const { verifySemanticDescriptorPairBytesV1 } = await import(resolve(root, plugin, "📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts"));
const verified = verifySemanticDescriptorPairBytesV1(jsonBytes, packBytes);
if (verified.pluginId !== "cad" || verified.packageId !== "semio:cad" || verified.role !== "plugin") fail("descriptor identity mismatch");
const { componentStageTargetV1, settleComponentDescriptorV1 } = await import(resolve(root, plugin, "🖨️describe/🧩️component-stage/🟦️.ts"));
const target = componentStageTargetV1(root, `${owner}/📦️packages/🦀️rust/Cargo.toml`);
if (target.ownerRoot !== resolve(root, owner) || target.pluginId !== "cad") fail("owner discovery mismatch");
const drift = settleComponentDescriptorV1(root, target, { profile: "prototype", directory: resolve(root, stage) }, { jsonBytes, packBytes }, "write");
if (!readFileSync(resolve(root, owner, "🔣️.json")).equals(jsonBytes) || !readFileSync(resolve(root, owner, "🛂️.descriptor.semio")).equals(packBytes)) fail("published pair mismatch");
verifySemanticDescriptorPairBytesV1(readFileSync(resolve(root, owner, "🔣️.json")), readFileSync(resolve(root, owner, "🛂️.descriptor.semio")));
console.log(JSON.stringify({ pluginId: verified.pluginId, semanticSha256: verified.semanticSha256, jsonSha256: hash(jsonBytes), packSha256: hash(packBytes), driftCount: drift.length }));
