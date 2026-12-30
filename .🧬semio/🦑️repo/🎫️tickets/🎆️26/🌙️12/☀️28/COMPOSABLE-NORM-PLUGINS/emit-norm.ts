/** 🖨️ Runs the installed canonical emitter on fresh managed Cargo outputs. */
import { mkdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const [emitter, artifactDirectory, mode] = process.argv.slice(2);
if (!emitter || !artifactDirectory || (mode !== undefined && mode !== "--write"))
  throw Error("emit-norm requires an installed emitter and the directory of a successful Cargo build");

const pluginRoot = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin");
const { componentStageTargetV1, settleComponentDescriptorV1 } = await import(join(pluginRoot, "🖨️describe/🧩️component-stage/🟦️.ts"));
const { verifySemanticDescriptorPairBytesV1 } = await import(join(pluginRoot, "📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts"));
const site = JSON.parse(readFileSync(join(root, "🏢️semio-tech/📕️norms/📇️catalog/🔣️.json"), "utf8")) as {
  contributions: { packageRoots: string[] }[];
};
const expected = new Set(["norm-energy", "norm-eurocode", "norm-eurocode-ground", "norm-eurocode-materials", "norm-eurocode-structural", "norm-product-data"]);
const targets = site.contributions.flatMap(({ packageRoots }) => packageRoots)
  .map(owner => componentStageTargetV1(root, join(owner, "📦️packages/🦀️rust/Cargo.toml")));
if (targets.length !== expected.size || targets.some(({ pluginId }) => !expected.delete(pluginId))) throw Error("Unexpected Norm component selection");

const output = join(ticket, "🗑️generated");
const results = [];
for (const target of targets) {
  const wasm = resolve(artifactDirectory, target.packageName.replaceAll("-", "_") + ".wasm");
  const directory = join(output, target.pluginId);
  mkdirSync(directory, { recursive: true });
  const child = Bun.spawn([resolve(emitter), "describe", wasm, "--out", directory], {
    cwd: root, stdout: "inherit", stderr: "inherit",
  });
  if (await child.exited !== 0) throw Error(`The descriptor emitter failed for ${target.pluginId}`);
  const jsonBytes = readFileSync(join(directory, "🔣️.json"));
  const packBytes = readFileSync(join(directory, "🛂️.descriptor.semio"));
  const pair = verifySemanticDescriptorPairBytesV1(jsonBytes, packBytes);
  const { manifest } = JSON.parse(jsonBytes.toString("utf8"));
  if (pair.pluginId !== target.pluginId || pair.packageId !== target.packageId || pair.role !== "plugin"
    || !manifest.tags.includes("norm") || manifest.dependencies?.length)
    throw Error(`The emitted identity or group membership differs for ${target.pluginId}`);
  results.push({ target, directory, emission: { jsonBytes, packBytes } });
  console.log(`${target.pluginId} ${pair.semanticSha256}`);
}

if (mode === "--write") for (const { target, directory, emission } of results)
  settleComponentDescriptorV1(root, target, { directory, profile: "prototype" }, emission, "write");
