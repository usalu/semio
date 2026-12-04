import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { cp, mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { readActivationReceipt, nextActivationReceipt, publishActivationReceipt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import { activationFilesDigest } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔖️identity/🟦️.ts";
import { artifactFiles } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import { finalizePluginDescriptor } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🛂️descriptor/🟦️.ts";
import { monolithicComponentTable, pluginComponentBridgeSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts";

const generated = resolve(fileURLToPath(new URL("./🗑️generated/", import.meta.url)));
const packName = "🛂️.descriptor.semio";
const jsonName = "🔣️.json";
const [packBytes, descriptorJson] = await Promise.all([
  readFile(join(generated, "wfc-exact-descriptor", packName)),
  readFile(join(generated, "wfc-exact-descriptor", jsonName), "utf8"),
]);
const descriptor = finalizePluginDescriptor(packBytes, "wfc");
const parsed = JSON.parse(descriptor.json);
assert.deepEqual(JSON.parse(descriptorJson), parsed);
const digest = data => createHash("sha256").update(data).digest("hex");
const priorStage = "b23b8caf7a377eb5b94198129b73dd4cb7ea485801ab6271ca838176f680e28c";
const expectedCore = "f44cc4c05ba5f713b5dd51360ba7cc0b2b398faa64a8dcd43de1295bc826f055";
const component = "semio_hub_wfc_component";

for (const dimension of ["2d", "3d"]) {
  const variant = "wfc" + dimension;
  const editor = parsed.manifest.apps.find(app => app.id === "s.wfc." + variant + "@1/*#editor");
  assert.ok(editor?.commands?.some(command => command.id === "pin-slot"), "exact component must declare Pin Slot as an app command");
  assert.ok(!editor.windowKinds.some(window => window.actions?.some(action => action.id === "pin-slot")));
  const previous = join(generated, "wfc-grant-" + dimension);
  const oldActivation = readActivationReceipt(join(previous, "activation"));
  assert.equal(oldActivation.variant, variant);
  assert.equal(oldActivation.plugins.find(plugin => plugin.pluginId === "wfc")?.artifactSha256, priorStage);
  assert.equal(await activationFilesDigest(artifactFiles(join(previous, "modules"))), priorStage);

  const stage = "wfc-arc-" + dimension;
  const destination = join(generated, stage);
  const modules = join(destination, "modules");
  const module = join(modules, "🀄️wfc");
  await mkdir(destination);
  await Promise.all([
    cp(join(previous, "modules"), modules, { recursive: true, errorOnExist: true, force: false }),
    cp(join(previous, "extensions"), join(destination, "extensions"), { recursive: true, errorOnExist: true, force: false }),
    cp(join(previous, "session.ts"), join(destination, "session.ts"), { errorOnExist: true, force: false }),
  ]);
  assert.equal(digest(await readFile(join(module, component + ".core.wasm"))), expectedCore);
  await Promise.all([
    writeFile(join(module, packName), descriptor.pack),
    writeFile(join(module, jsonName), descriptor.json),
    writeFile(join(module, "🌉️bridge.js"), pluginComponentBridgeSource(component, monolithicComponentTable(parsed, component))),
  ]);
  const artifactSha256 = await activationFilesDigest(artifactFiles(modules));
  assert.notEqual(artifactSha256, priorStage);
  publishActivationReceipt(join(destination, "activation"), nextActivationReceipt(variant, "prototype", [{ pluginId: "wfc", artifactSha256 }]));
  console.log(JSON.stringify({ stage, variant, artifactSha256, descriptorSha256: digest(descriptor.pack), expectedCore }));
}
