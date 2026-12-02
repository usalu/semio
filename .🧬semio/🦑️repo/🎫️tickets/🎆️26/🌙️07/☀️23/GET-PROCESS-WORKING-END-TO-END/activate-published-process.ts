/** 🧩️ Installs the verified local Process browser publication into its prototype development runtime. */
import { cpSync, existsSync, lstatSync, readFileSync, readdirSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { fileSha256, sha, verifyServedSha256 } from "./publication-assets";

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
const processDirectory = "🏭️process";
const roboticDirectory = "🤖️process-extension-robotic";
const published = join(modules, roboticDirectory);
const installed = join(runtime, "extensions", roboticDirectory);
const receiptRoot = join(runtime, "activation");
const pluginId = "process-extension-robotic";
const prefix = `../..${MODULE_PLUGIN_ROUTE}/${PREVIEW2_VENDOR_RELATIVE}/`;

const identities = await Promise.all([processDirectory, roboticDirectory].map(async (name) => {
  const file = join(modules, name, COMPONENT_RECEIPT_FILE);
  return { pluginId: readComponentReceiptV1(file).pluginId, artifactSha256: await fileSha256(file) };
}));
const previous: Activation = readActivationReceipt(receiptRoot);
const next: Activation = nextActivationReceipt("process3d", "prototype", [
  ...previous.plugins.filter(row => !identities.some(identity => identity.pluginId === row.pluginId)),
  ...identities,
], previous);
const robotic = next.plugins.find(row => row.pluginId === pluginId);
if (!robotic) throw new Error("Missing robotic activation identity");

function files(directory: string, prefix = ""): string[] {
  return readdirSync(directory, { withFileTypes: true }).flatMap(entry => {
    const name = join(prefix, entry.name);
    if (entry.isFile()) return [name];
    if (entry.isDirectory()) return files(join(directory, entry.name), name);
    throw new Error(`Invalid publication entry ${name}`);
  });
}

if (process.argv[2] !== "--verify") {
  const incoming = `${installed}.stage-${process.pid}`, backup = `${installed}.backup-${process.pid}`;
  try {
    cpSync(published, incoming, { recursive: true, errorOnExist: true, force: false });
    for (const name of files(incoming).filter(name => name.endsWith(".js"))) {
      const path = join(incoming, name);
      writeFileSync(path, rewritePreview2ShimImportSource(readFileSync(path, "utf8"), prefix));
    }
    writeFileSync(join(incoming, EXTENSION_INSTALL_META), JSON.stringify({
      extensionId: pluginId, directoryName: roboticDirectory, version: "0.0.0-dev", label: pluginId, extends: "process",
      moduleUrl: `${MODULE_EXTENSION_ROUTE}/${roboticDirectory}/${MODULE_BRIDGE_FILE}`,
      packageHash: robotic.artifactSha256, installedAt: robotic.rebuiltAt,
    }) + "\n");
    if (existsSync(installed)) {
      if (!lstatSync(installed).isDirectory()) throw new Error("Invalid robotic install directory");
      renameSync(installed, backup);
    }
    try {
      renameSync(incoming, installed);
      publishActivationReceipt(receiptRoot, next);
    } catch (error) {
      if (!existsSync(incoming)) renameSync(installed, incoming);
      if (existsSync(backup)) renameSync(backup, installed);
      throw error;
    }
    rmSync(backup, { recursive: true, force: true });
  } finally {
    rmSync(incoming, { recursive: true, force: true });
  }
}

const recorded: Activation = readActivationReceipt(receiptRoot);
if (JSON.stringify(recorded) !== JSON.stringify(next) ||
    JSON.parse(readFileSync(join(installed, EXTENSION_INSTALL_META), "utf8")).packageHash !== robotic.artifactSha256) {
  throw new Error("Installed Process activation differs from the publication");
}
for (const name of files(published)) {
  const source = join(published, name);
  const expected = name.endsWith(".js") ? sha(rewritePreview2ShimImportSource(readFileSync(source, "utf8"), prefix)) : await fileSha256(source);
  if (await fileSha256(join(installed, name)) !== expected) throw new Error(`Installed robotic file differs from publication: ${name}`);
}

if (process.argv[2] === "--verify") {
  const preview = new URL(process.env.PROCESS_URL ?? "http://127.0.0.1:6022/");
  for (const [route, directory, servingRoot] of [
    [MODULE_PLUGIN_ROUTE, processDirectory, join(modules, processDirectory)],
    [MODULE_EXTENSION_ROUTE, roboticDirectory, installed],
  ]) {
    const receipt = readComponentReceiptV1(join(servingRoot, COMPONENT_RECEIPT_FILE));
    const activation = recorded.plugins.find(row => row.pluginId === receipt.pluginId);
    if (!activation) throw new Error(`Missing preview activation for ${receipt.pluginId}`);
    const scripts = readdirSync(servingRoot).filter(file => file.endsWith(".js"));
    for (const file of [COMPONENT_RECEIPT_FILE, "🛂️.descriptor.semio", ...scripts]) {
      const url = new URL(`${route}/${directory}/${file}`, preview);
      if (file.endsWith(".js")) url.searchParams.set("v", String(activation.rebuiltAt));
      await verifyServedSha256(url, await fileSha256(join(servingRoot, file)));
    }
  }
}
console.log("Process activation verified");
