import { join, resolve } from "node:path";
import { mkdirSync, copyFileSync, writeFileSync } from "node:fs";

/** 🔬️ Prints the apps' presented artifact ids and declared kinds that a component's `describe()` returns, without the emitter's laws.
 * Usage: `bun probe-describe.ts <component wasm> <work directory inside the ticket generated folder>` from the workspace root. */
const root = process.cwd(), [wasm, work] = process.argv.slice(2) as [string, string];
const materialization = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization");
const { transpilePluginComponentModulesAsync, rewritePreview2ShimImports } = await import(join(materialization, "🟦️.ts"));
const { PLUGIN_DESCRIPTOR_PROBE_SOURCE, finalizePluginDescriptor } = await import(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🛂️descriptor/🟦️.ts"));
const vendor = join(root, ".cache/b/p/m/browser/prototype/modules/🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim");
const out = resolve(work, "out"), stripped = resolve(work, "component.wasm");
mkdirSync(out, { recursive: true });
if (Bun.spawnSync(["node", join(import.meta.dir, "strip-component-names.mjs"), wasm, stripped], { stdout: "inherit", stderr: "inherit" }).exitCode !== 0) throw new Error("strip failed");
await transpilePluginComponentModulesAsync(stripped, out, "probe_component", { repoRoot: root, mode: "prototype", environment: process.env, preview2VendorDir: vendor });
rewritePreview2ShimImports(join(out, "probe_component.js"), vendor);
const probe = Bun.spawnSync(["node", "--experimental-wasm-jspi", "--input-type=module", "--eval", PLUGIN_DESCRIPTOR_PROBE_SOURCE, join(out, "probe_component.js")], { cwd: root, stdout: "pipe", stderr: "inherit", maxBuffer: 256 * 1024 * 1024 });
if (probe.exitCode !== 0) throw new Error("probe failed");
const pair = finalizePluginDescriptor(Buffer.from(probe.stdout.toString().trim(), "base64"), "stdio-pdf");
writeFileSync(join(work, "describe.json"), pair.json);
const manifest = JSON.parse(pair.json).manifest;
console.log(JSON.stringify({ artifactKinds: manifest.artifactKinds, hosted: manifest.hostedArtifactKinds, apps: manifest.apps.map((app: any) => [app.id, app.io.artifact.id, app.io.artifactSchema, app.artifactKinds.map((kind: any) => kind.id)]) }, null, 1));
