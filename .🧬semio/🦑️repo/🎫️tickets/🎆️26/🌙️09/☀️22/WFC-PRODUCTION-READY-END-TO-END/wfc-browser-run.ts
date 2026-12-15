import { createServer } from "vite";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readdir } from "node:fs/promises";
import { join, resolve } from "node:path";
import { readActivationReceipt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import { activationFilesDigest } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔖️identity/🟦️.ts";
import { runProbe } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧪️time-travel/🎪️run/🟦️.ts";
import { artifactFiles } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import { configure } from "@semio-tech/framework-time-travel-ts/testing/arguments";
import type { TimeTravelScenarioV1 } from "@semio-tech/framework-time-travel-ts/testing/scenario";
import { componentFileSha256 } from "../../../🌙️12/☀️02/VERIFY-EVERY-FEATURE-END-TO-END/exact-component-input.mjs";
import cases from "./wfc-browser-cases.json" with { type: "json" };
import { createWfcScenario } from "./wfc-browser-scenario.ts";
import { canvasWitnessSetting, setCanvasWitness } from "./wfc-commit-trace.ts";
import { runVariantIsolated } from "./wfc-variant-isolation.ts";
import { assertWfcMaterializedComponent, numberedWfcStageRevision, verifyWfcComponentReceipt } from "./wfc-component-receipt.ts";

const workspace = resolve(import.meta.dir, "../../../../../../..");
const stageName = process.env.WFC_BROWSER_STAGE ?? "wfc-browser";
assert.match(stageName, /^[a-z0-9-]+$/u);
const scratch = join(import.meta.dir, "🗑️generated", stageName);
const modules = join(scratch, "modules");
const selected = process.argv.slice(2);
const smoke = selected[0] === "--smoke" && selected.shift() !== undefined;
const archiveReplay = process.env.WFC_ARCHIVE_REPLAY;
assert.ok(!archiveReplay || (!smoke && selected.length === 1), "An archive replay needs one explicit variant");
const casesToRun = selected.length === 0 ? cases.variants : selected.map(variant => {
  const match = cases.variants.find(row => row.variant === variant);
  assert.ok(match, "Unknown WFC variant " + variant);
  return match;
});
const materialized = await Bun.file(join(scratch, "component-materialization.json")).json();
const revision = numberedWfcStageRevision(stageName);
if (revision) {
  const verified = await verifyWfcComponentReceipt(join(import.meta.dir, "🗑️generated"), revision);
  assertWfcMaterializedComponent(materialized.componentSha256, verified.artifact.sha256);
}
assert.equal(await activationFilesDigest(artifactFiles(modules)), materialized.artifactSha256);
const { moduleName, componentBase } = materialized;
assert.match(moduleName, /^(?!\.\.?$)[^/\\]+$/u);
assert.match(componentBase, /^[a-z0-9_]+$/u);
const directory = join(modules, moduleName);
const corePrefix = componentBase + ".core";
const coreFiles = (await readdir(directory)).filter(name => name.startsWith(corePrefix) && /^\d*\.wasm$/u.test(name.slice(corePrefix.length))).sort();
assert.ok(coreFiles.includes(corePrefix + ".wasm"));
const cores = await Promise.all(coreFiles.map(async name => ({ name, sha256: await componentFileSha256(join(directory, name)) })));
const cancellation = new AbortController();
process.once("SIGINT", () => cancellation.abort());
process.once("SIGTERM", () => cancellation.abort());

async function verifyServedCores(origin: string): Promise<void> {
  for (const { name, sha256 } of cores) {
    const url = new URL("/🔌️plugin-modules/" + encodeURIComponent(moduleName) + "/" + name, origin);
    const response = await fetch(url, { signal: AbortSignal.any([cancellation.signal, AbortSignal.timeout(90_000)]) });
    assert.equal(response.status, 200);
    assert.match(response.headers.get("content-type") ?? "", /^application\/wasm\b/u);
    assert.ok(response.body);
    const hash = createHash("sha256");
    for await (const chunk of response.body) hash.update(chunk);
    assert.equal(hash.digest("hex"), sha256, name);
  }
}

const configuredCanvasWitness = process.env.WFC_CANVAS_WITNESS;

for (const { variant, port } of casesToRun) {
  if (cancellation.signal.aborted) break;
  let server: Awaited<ReturnType<typeof createServer>> | undefined;
  await runVariantIsolated(async () => {
    setCanvasWitness(process.env, canvasWitnessSetting(variant, smoke, configuredCanvasWitness));
    const activation = readActivationReceipt(join(scratch, variant, "activation"));
    assert.equal(activation.variant, variant);
    assert.deepEqual(activation.plugins.map(plugin => [plugin.pluginId, plugin.artifactSha256]), [["wfc", materialized.artifactSha256]]);
    const origin = `http://127.0.0.1:${port}/`;
    Object.assign(process.env, { SEMIO_BUILD_MODE: "prototype", SEMIO_PLUGIN: variant, VITE_SEMIO_PLUGIN: variant, SEMIO_RENDERER: "react", VITE_SEMIO_RENDERER: "react", SEMIO_VITE_HMR: "0" });
    delete process.env.SEMIO_VITE_CACHE_DIRECTORY;
    server = await createServer({ mode: "prototype", configFile: join(import.meta.dir, "wfc-browser-local.ts"), configLoader: "native", server: { host: "127.0.0.1", port, strictPort: true } });
    await server.listen();
    const entry = await fetch(origin, { signal: AbortSignal.any([cancellation.signal, AbortSignal.timeout(30_000)]) });
    assert.equal(entry.status, 200, "The configured playground must serve its entry HTML");
    await entry.body?.cancel();
    await verifyServedCores(origin);
    const scenario = createWfcScenario(variant, smoke, archiveReplay !== undefined) as TimeTravelScenarioV1<object>;
    configure(["--universal", "--serve", origin, "--renderer", "react", "--locales", "en,de", "--only", archiveReplay ? "105,9" : smoke ? "104,9" : process.env.WFC_BROWSER_ONLY ?? "101,102,103,9"], join(scratch, variant, "evidence"), cancellation.signal, scenario);
    const result = await runProbe(workspace);
    await verifyServedCores(origin);
    console.log(JSON.stringify({ variant, result }));
    assert.ok(result.verdicts > 0 && result.failed === 0 && result.uncaught === 0 && result.hard === 0);
  }, async () => {
    try { await server?.close(); } finally { setCanvasWitness(process.env, configuredCanvasWitness); }
  }, error => {
    console.error(variant, error);
    process.exitCode = 1;
  });
}
process.exit(cancellation.signal.aborted ? 1 : process.exitCode ?? 0);
