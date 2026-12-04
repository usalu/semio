import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readdir } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { readActivationReceipt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import { activationFilesDigest } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔖️identity/🟦️.ts";
import { artifactFiles } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import { componentFileSha256 } from "./exact-component-input.mjs";

const [raw, sha256, stageName, requestedPort, variant = "wfc3d", existingStage, scenario = "solve"] = process.argv.slice(2);
const previouslyVerifiedStage = existingStage || undefined;
assert.ok(["bitmap", "grid2d", "wfc2d", "grid3d", "wfc3d"].includes(variant));
assert.ok(["solve", "archive", "trace", "cancel", "authored"].includes(scenario));
const port = Number(requestedPort);
assert.match(sha256 ?? "", /^[a-f0-9]{64}$/u);
assert.match(stageName ?? "", /^[a-z0-9-]+$/u);
if (previouslyVerifiedStage !== undefined) assert.match(previouslyVerifiedStage, /^[a-f0-9]{64}$/u);
assert.ok(Number.isInteger(port) && port > 1024 && port <= 65535);
const origin = new URL("http://127.0.0.1:" + port);
const directory = new URL("./🗑️generated/" + stageName + "/", import.meta.url);
const moduleStage = process.env.WFC_PREVIEW_MODULE_STAGE ?? stageName;
assert.match(moduleStage, /^[a-z0-9-]+$/u);
const moduleDirectory = new URL("./🗑️generated/" + moduleStage + "/modules/", import.meta.url);
const modules = new URL("./🀄️wfc/", moduleDirectory);
const tool = (name) => fileURLToPath(new URL(name, import.meta.url));

async function digest(stream) {
  const sha = createHash("sha256");
  let bytes = 0;
  for await (const chunk of stream) {
    sha.update(chunk);
    bytes += chunk.byteLength;
  }
  return {bytes, sha256: sha.digest("hex")};
}

const original = Bun.file(raw);
const input = await digest(original.stream());
assert.equal(input.sha256, sha256, "The raw component differs from the selected build");
assert.ok(input.bytes > 0);
const env = {
  ...process.env,
  SEMIO_BUILD_MODE: "prototype",
  SEMIO_PLUGIN: variant,
  VITE_SEMIO_PLUGIN: variant,
  WFC_PREVIEW_VARIANT: variant,
  SEMIO_RENDERER: "react",
  VITE_SEMIO_RENDERER: "react",
  SEMIO_VITE_HMR: "0",
  WFC_PREVIEW_DIRECTORY: stageName,
  WFC_BROWSER_RUN: stageName + "-" + scenario + (previouslyVerifiedStage === undefined ? "" : "-" + port),
};
const bun = (...args) => Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", ...args],
  {stdout: "inherit", stderr: "inherit", env});
const stage = tool("./wfc-browser-preview.ts");
if (moduleStage !== stageName) {
  assert.ok(previouslyVerifiedStage, "A shared module stage requires an independently observed identity");
  if (!await Bun.file(new URL("component-materialization.json", directory)).exists()) assert.equal(await bun(stage, raw, sha256, previouslyVerifiedStage).exited, 0, "WFC variant session staging failed");
} else if (previouslyVerifiedStage === undefined) {
  const emitter = process.env.WFC_DESCRIPTOR_EMITTER;
  const emitterSha = process.env.WFC_DESCRIPTOR_EMITTER_SHA256;
  assert.ok(emitter, "Provide the pinned WFC descriptor emitter path");
  assert.match(emitterSha ?? "", /^[a-f0-9]{64}$/u, "Provide the pinned descriptor emitter SHA-256");
  const sharedDescriptor = process.env.WFC_DESCRIPTOR_DIRECTORY;
  const descriptor = sharedDescriptor ?? stageName + "-descriptor";
  assert.match(descriptor, /^[a-z0-9-]+$/u);
  if (sharedDescriptor === undefined) {
    assert.equal(await bun(tool("./describe-exact-component.mjs"), emitter, raw, sha256, descriptor, emitterSha).exited, 0, "WFC component description failed");
  } else {
    const emitted = await Bun.file(new URL("./🗑️generated/" + descriptor + "/component-input.json", import.meta.url)).json();
    assert.equal(emitted.component, sha256, "The shared descriptor names a different raw component");
    assert.equal(emitted.emitterSha256, emitterSha, "The shared descriptor names a different emitter");
    assert.equal(await componentFileSha256(emitter), emitterSha, "The pinned descriptor emitter changed");
  }
  assert.equal(await bun(stage, raw, descriptor).exited, 0, "WFC component staging failed");
}
assert.deepEqual(await digest(original.stream()), input, "The raw component changed during staging");
const activation = readActivationReceipt(fileURLToPath(new URL("activation/", directory)));
assert.equal(activation.variant, variant);
assert.equal(activation.profile, "prototype");
assert.deepEqual(activation.plugins.map(plugin => plugin.pluginId), ["wfc"]);
const staged = await activationFilesDigest(artifactFiles(resolve(fileURLToPath(moduleDirectory))));
const materialized = await Bun.file(new URL("component-materialization.json", directory)).json();
assert.deepEqual(materialized, {
  componentSha256: input.sha256,
  descriptorSha256: await componentFileSha256(fileURLToPath(new URL("🛂️.descriptor.semio", modules))),
  artifactSha256: staged,
}, "WFC stage does not bind the component, descriptor, and activation inventory");
assert.equal(staged, activation.plugins[0].artifactSha256, "The staged bytes no longer match their activation receipt");
if (previouslyVerifiedStage !== undefined) assert.equal(staged, previouslyVerifiedStage, "The staged bytes differ from the previously observed publication");

const files = (await readdir(modules)).filter(name => /^semio_hub_wfc_component\.core\d*\.wasm$/u.test(name)).sort();
assert.ok(files.includes("semio_hub_wfc_component.core.wasm"), "The primary WFC Wasm core is absent");
const cores = await Promise.all(files.map(async name => ({name, ...await digest(Bun.file(new URL(name, modules)).stream())})));
const serve = Bun.spawn(["repo", "tools", "exec", "--light", "vite", "--", "--mode", "prototype",
  "--config", stage, "--configLoader", "native", "--host", origin.hostname, "--port", String(port), "--strictPort",
  "--clearScreen", "false"], {stdout: "inherit", stderr: "inherit", env});

async function verifyCores() {
  for (const {name, ...expected} of cores) {
    const response = await fetch(new URL("/🔌️plugin-modules/🀄️wfc/" + name, origin), {signal: AbortSignal.timeout(90_000)});
    assert.equal(response.status, 200);
    assert.match(response.headers.get("content-type") ?? "", /^application\/wasm\b/u);
    assert.ok(response.body);
    assert.deepEqual(await digest(response.body), expected, "The preview sent a different core for " + name);
  }
}

try {
  const deadline = performance.now() + 180_000;
  let ready = false;
  while (!ready && serve.exitCode === null && performance.now() < deadline) {
    ready = await fetch(origin, {signal: AbortSignal.timeout(3000)}).then(response => response.ok, () => false);
    if (!ready) await Bun.sleep(1000);
  }
  assert.ok(ready, "The isolated WFC preview did not start");
  if (process.env.WFC_EXPECT_REFRESH_HANDOFF === "1") {
    const hostModule = fileURLToPath(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts", import.meta.url));
    const sourcePath = "/@fs/" + hostModule.replaceAll("\\", "/").replace(/^\/+/, "");
    const source = await fetch(new URL(sourcePath, origin), { signal: AbortSignal.timeout(60000) });
    assert.equal(source.status, 200);
    const delivered = await source.text();
    assert.match(delivered, /if\s*\(needsDrain\)\s*void\s+drainTypedOperations\(instanceId\)/u);
  }
  await verifyCores();
  const checks = scenario === "trace" ? ["trace"] : scenario === "archive" || scenario === "cancel" || scenario === "authored" ? [scenario] : ["solve", "viewer"];
  const outcomes = {};
  for (const check of checks) outcomes[check] = await bun(tool(check === "trace" ? "./wfc-admission-guest-ledger.mjs" : "./wfc-browser-" + check + ".mjs"), origin.href).exited;
  await verifyCores();
  const evidence = {variant, input, staged, descriptor: materialized.descriptorSha256, cores, origin: origin.href, ...outcomes};
  const evidenceFile = previouslyVerifiedStage === undefined ? "browser-artifact-evidence.json" : "browser-artifact-evidence-" + port + ".json";
  await Bun.write(new URL(evidenceFile, directory), JSON.stringify(evidence, null, 2));
  console.log(JSON.stringify(evidence));
  for (const check of checks) assert.equal(outcomes[check], 0, "WFC " + check + " browser replay failed");
} finally {
  if (serve.exitCode === null) serve.kill();
  await serve.exited;
}
