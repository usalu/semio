/** 🧩️ Installs the verified local Process browser publication into its prototype development runtime. */
import { cpSync, existsSync, lstatSync, readFileSync, readdirSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { spawnSync } from "node:child_process";
import { fileSha256, sha, verifyServedSha256 } from "./publication-assets";
import { processActivationIdentity } from "./process-activation-identity";
import components from "./process-acceptance-components.json";

const root = resolve(import.meta.dir, "../../../../../../..");
const framework = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules");
const plugin = join(framework, "🔌️plugin");
const load = (path: string) => pathToFileURL(path).href;
const { builtPluginModulesRootIn, developmentRuntimeRoot, nextActivationReceipt, publishActivationReceipt, readActivationReceipt } =
  await import(load(join(framework, "🧑‍💻dev/♻️activation/🟦️.ts")));
const { COMPONENT_RECEIPT_FILE, readComponentReceiptV1 } = await import(load(join(plugin, "🖨️describe/🏷️component-receipt/🟦️.ts")));
const { MODULE_BRIDGE_FILE, MODULE_EXTENSION_ROUTE, MODULE_PLUGIN_ROUTE } = await import(load(join(plugin, "📇️registry/📦️deployment/🟦️.ts")));
const { PREVIEW2_VENDOR_RELATIVE, rewritePreview2ShimImportSource } = await import(load(join(plugin, "🌐️browser-bundle/🕸️imports/🟦️.ts")));
const { EXTENSION_INSTALL_META } = await import(load(join(plugin, "🏪️store/📥️installation/🟦️.ts")));
type Activation = import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts").ActivationReceipt;

const modules = builtPluginModulesRootIn(root, "prototype");
const runtime = developmentRuntimeRoot(root, "process3d", "prototype", "react");
const receiptRoot = join(runtime, "activation");
const prefix = `../..${MODULE_PLUGIN_ROUTE}/${PREVIEW2_VENDOR_RELATIVE}/`;

for (const { pluginId } of components) {
  const verification = spawnSync(process.execPath, [join(import.meta.dir, "publish-hub.ts"), pluginId, "--verify"], { encoding: "utf8", env: process.env });
  if (verification.status !== 0) throw new Error(`Unverified ${pluginId} publication: ${verification.stderr}`);
}
const identities = await Promise.all(components.map(async component => {
  const identity = await processActivationIdentity(join(modules, component.directoryName));
  if (identity.pluginId !== component.pluginId) throw new Error(`Unexpected publication identity: ${component.directoryName}`);
  return identity;
}));
const previous: Activation = readActivationReceipt(receiptRoot);
const next: Activation = nextActivationReceipt("process3d", "prototype", [
  ...previous.plugins.filter(row => !identities.some(identity => identity.pluginId === row.pluginId)),
  ...identities,
], previous);

function files(directory: string, prefix = ""): string[] {
  return readdirSync(directory, { withFileTypes: true }).flatMap(entry => {
    const name = join(prefix, entry.name);
    if (entry.isFile()) return [name];
    if (entry.isDirectory()) return files(join(directory, entry.name), name);
    throw new Error(`Invalid publication entry ${name}`);
  });
}

async function verifyInstallation(pluginId: string, published: string, installed: string, artifactSha256: string): Promise<void> {
  if (JSON.parse(readFileSync(join(installed, EXTENSION_INSTALL_META), "utf8")).packageHash !== artifactSha256) throw new Error(`Installed extension identity differs: ${pluginId}`);
  const expectedFiles = files(published).sort(), installedFiles = files(installed).filter(name => name !== EXTENSION_INSTALL_META).sort();
  if (JSON.stringify(expectedFiles) !== JSON.stringify(installedFiles)) throw new Error(`Installed extension inventory differs: ${pluginId}`);
  for (const name of expectedFiles) {
    const source = join(published, name);
    const expected = name.endsWith(".js") ? sha(rewritePreview2ShimImportSource(readFileSync(source, "utf8"), prefix)) : await fileSha256(source);
    if (await fileSha256(join(installed, name)) !== expected) throw new Error(`Installed extension file differs from publication: ${pluginId}/${name}`);
  }
}

if (process.argv[2] !== "--verify" && process.argv[2] !== "--verify-local") {
  const staged = components.slice(1).map(component => ({ ...component,
    published: join(modules, component.directoryName), installed: join(runtime, "extensions", component.directoryName),
    identity: next.plugins.find(row => row.pluginId === component.pluginId)!,
  })).map(component => ({ ...component, incoming: `${component.installed}.stage-${process.pid}`, backup: `${component.installed}.backup-${process.pid}` }));
  const swapped: typeof staged = [];
  try {
    for (const component of staged) {
    const { published, installed, incoming, backup, identity, pluginId, directoryName } = component;
    cpSync(published, incoming, { recursive: true, errorOnExist: true, force: false });
    for (const name of files(incoming).filter(name => name.endsWith(".js"))) {
      const path = join(incoming, name);
      writeFileSync(path, rewritePreview2ShimImportSource(readFileSync(path, "utf8"), prefix));
    }
    writeFileSync(join(incoming, EXTENSION_INSTALL_META), JSON.stringify({
      extensionId: pluginId, directoryName, version: "0.0.0-dev", label: pluginId, extends: "process",
      moduleUrl: `${MODULE_EXTENSION_ROUTE}/${directoryName}/${MODULE_BRIDGE_FILE}`,
      packageHash: identity.artifactSha256, installedAt: identity.rebuiltAt,
    }) + "\n");
    await verifyInstallation(pluginId, published, incoming, identity.artifactSha256);
    }
    for (const component of staged) {
    const { installed, incoming, backup } = component;
    if (existsSync(installed)) {
      if (!lstatSync(installed).isDirectory()) throw new Error("Invalid extension install directory");
      renameSync(installed, backup);
    }
    try {
      renameSync(incoming, installed);
      swapped.push(component);
    } catch (error) {
      if (existsSync(backup)) renameSync(backup, installed);
      throw error;
    }
    }
    publishActivationReceipt(receiptRoot, next);
  } catch (error) {
    for (const { installed, backup } of swapped.reverse()) {
      rmSync(installed, { recursive: true, force: true });
      if (existsSync(backup)) renameSync(backup, installed);
    }
    throw error;
  } finally {
    for (const { incoming } of staged) rmSync(incoming, { recursive: true, force: true });
  }
  for (const { backup } of staged) rmSync(backup, { recursive: true, force: true });
}

const recorded: Activation = readActivationReceipt(receiptRoot);
if (JSON.stringify(recorded) !== JSON.stringify(next)) {
  throw new Error("Installed Process activation differs from the publication");
}
for (const { pluginId, directoryName } of components.slice(1)) {
  await verifyInstallation(pluginId, join(modules, directoryName), join(runtime, "extensions", directoryName), next.plugins.find(row => row.pluginId === pluginId)!.artifactSha256);
}

if (process.argv[2] === "--verify") {
  const preview = new URL(process.env.PROCESS_URL ?? "http://127.0.0.1:6022/");
  for (const { pluginId, directoryName: directory } of components) {
    const route = pluginId === "process" ? MODULE_PLUGIN_ROUTE : MODULE_EXTENSION_ROUTE;
    const servingRoot = pluginId === "process" ? join(modules, directory) : join(runtime, "extensions", directory);
    const receipt = readComponentReceiptV1(join(servingRoot, COMPONENT_RECEIPT_FILE));
    const activation = recorded.plugins.find(row => row.pluginId === receipt.pluginId);
    if (!activation) throw new Error(`Missing preview activation for ${receipt.pluginId}`);
    const bootFiles = readdirSync(servingRoot).filter(file => file.endsWith(".js") || file.endsWith(".wasm"));
    for (const file of [COMPONENT_RECEIPT_FILE, "🛂️.descriptor.semio", "🔣️.json", ...bootFiles]) {
      const url = new URL(`${route}/${directory}/${file}`, preview);
      if (file.endsWith(".js")) url.searchParams.set("v", String(activation.rebuiltAt));
      await verifyServedSha256(url, await fileSha256(join(servingRoot, file)));
    }
  }
}
console.log("Process activation verified");
