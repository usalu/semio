/** 🔍️ Checks the complete deployed Process3D closure against the serving instance. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { fileSha256, sha, verifyServedSha256 } from "./publication-assets";

const root = resolve(import.meta.dir, "../../../../../../..");
const os = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules");
const catalog = "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated";
const variant = "process3d";
const mode = "prototype";
const expected = ["process", "process-extension-concrete", "process-extension-metal", "process-extension-robotic", "process-extension-wood"];
const activation = "🧑‍💻dev/♻️activation";
const plugin = "🔌️plugin";
const descriptor = "🛂️.descriptor.semio";
const transpileReceipt = "🧾️transpile.json";
const load = (path: string) => import(pathToFileURL(join(os, path)).href);

type ActivationRow = { pluginId: string; artifactSha256: string };
type Deployment = { pluginId: string; directoryName: string; packageId: string; packageName: string; role: string };
type ReceiptIdentity = {
  identity: { plugin: string; package: string; profile: string; sourceTreeDigest: string; provenanceSha256: string; sourceCutDigest: string | null };
  files: { path: string; sha256: string; bytes: number }[];
};

export function requireActivationClosure(rows: readonly ActivationRow[]): Map<string, ActivationRow> {
  const ids = rows.map(row => row.pluginId).sort();
  assert.deepEqual(ids, expected, "Process3D activation omits or adds an authored component");
  return new Map(rows.map(row => [row.pluginId, row]));
}

function readData(path: string) {
  const bytes = readFileSync(path);
  return { path, sha256: sha(bytes), value: JSON.parse(bytes.toString("utf8")) };
}

export async function readProcessClosure(sourceRoot = root): Promise<Deployment[]> {
  const { readGeneratedCatalogProjection } = await load(plugin + "/📇️registry/📖️catalog-view/🟦️.ts");
  const { runtimeComponentClosure } = await import(pathToFileURL(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🕸️dependencies/🧩️runtime/🟨️.mjs")).href);
  const projection = readGeneratedCatalogProjection(join(sourceRoot, catalog));
  const app = projection.playgrounds.find((row: {variant: string}) => row.variant === variant);
  assert.equal(app?.pluginId, "process");
  assert.equal(app?.app, "s.process.process3d@1/*#editor");
  const ids = runtimeComponentClosure(projection.entries, [{ id: app.pluginId, appScoped: true }]);
  assert.deepEqual(ids, expected, "The production Process3D catalog closure changed");
  return ids.map((id: string) => projection.entries.find((row: Deployment) => row.pluginId === id));
}

type SourceCut = Readonly<{ version: 1; sourceDigest: string }>;

async function verifyPublication(sourceRoot: string, sourceCut?: SourceCut) {
  const base = new URL(process.env.PROCESS_URL ?? "http://127.0.0.1:6022/");
  assert.ok(base.protocol === "http:" && ["127.0.0.1", "localhost", "[::1]"].includes(base.hostname)
    && base.pathname === "/" && !base.username && !base.password && !base.search && !base.hash,
    "Supply the local root origin reported by the owned Process3D playground");
  const owners = await readProcessClosure(sourceRoot);
  const { ACTIVATION_RECEIPT_FILE, builtPluginModulesRootIn, developmentRuntimeRoot, parseActivationReceipt } = await load(activation + "/🟦️.ts");
  const { activationComponentDigestV1 } = await load(activation + "/🔖️identity/🟦️.ts");
  const { listServeInstancesV1, readServeInstanceLeaseV1, serveInstanceLayoutV1 } = await load(activation + "/🪪️instance/🟦️.ts");
  const { installedExtensionBytesMatchV1, matchesInstalledExtensionV1 } = await load(activation + "/📥️installation/🪪️readiness/🟦️.ts");
  const { EXTENSION_INSTALL_META } = await load(plugin + "/🏪️store/📥️installation/🟦️.ts");
  const { MODULE_BRIDGE_FILE, MODULE_EXTENSION_ROUTE, MODULE_PLUGIN_ROUTE } = await load(plugin + "/📇️registry/📦️deployment/🟦️.ts");
  const { COMPONENT_RECEIPT_FILE, readComponentReceiptV1 } = await load(plugin + "/🖨️describe/🏷️component-receipt/🟦️.ts");
  const { readComponentSourceVerdictV1 } = await load(plugin + "/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts");
  const { verifyBrowserReceiptV1 } = await load(plugin + "/🌐️browser-bundle/🏗️materialization/🧾️browser-receipt/🟦️.ts");
  const { artifactFiles } = await load(plugin + "/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts");

  const leases = listServeInstancesV1(root, mode, undefined, sourceCut).filter((row: {state: string; variant: string; origin: string}) => row.state === "serving" && row.variant === variant && row.origin === base.origin);
  assert.equal(leases.length, 1, "Expected exactly one serving Process3D instance for the selected source and port");
  const [lease] = leases;
  const instance = serveInstanceLayoutV1(root, lease.owner, variant, mode, sourceCut);
  assert.deepEqual(readServeInstanceLeaseV1(instance), lease);
  const active = readData(join(instance.activation, ACTIVATION_RECEIPT_FILE));
  const sharedRoot = developmentRuntimeRoot(root, variant, mode, "react", sourceCut);
  const shared = readData(join(sharedRoot, "activation", ACTIVATION_RECEIPT_FILE));
  const activeRows = requireActivationClosure(parseActivationReceipt(active.value).plugins);
  const sharedRows = requireActivationClosure(parseActivationReceipt(shared.value).plugins);
  for (const receipt of [active.value, shared.value]) {
    assert.equal(receipt.variant, variant);
    assert.equal(receipt.profile, mode);
  }
  const modules = builtPluginModulesRootIn(root, mode, sourceCut);
  const receipts = [active, shared];
  const components = [];
  for (const owner of owners) {
    const { pluginId, directoryName } = owner;
    const source = join(modules, directoryName);
    const deployed = join(instance.modules, directoryName);
    const inventory = readData(join(modules, ".r", directoryName, "receipt.json"));
    receipts.push(inventory);
    const proof = inventory.value as ReceiptIdentity;
    const receiptPath = join(source, COMPONENT_RECEIPT_FILE);
    const component = readComponentReceiptV1(receiptPath);
    assert.equal(component.pluginId, pluginId);
    assert.equal(component.packageId, owner.packageId);
    assert.equal(component.profile, mode);
    assert.equal(proof.identity.plugin, pluginId);
    assert.equal(proof.identity.package, owner.packageName);
    assert.equal(proof.identity.profile, mode);
    assert.equal(proof.identity.sourceTreeDigest, component.sourceTreeDigest);
    assert.equal(proof.identity.provenanceSha256, component.provenanceSha256);
    assert.equal(proof.identity.sourceCutDigest, sourceCut?.sourceDigest ?? null);
    const sourceVerdict = readComponentSourceVerdictV1(deployed, sourceRoot);
    assert.equal(sourceVerdict.kind, "current", `Unverified source for ${pluginId}: ${JSON.stringify(sourceVerdict)}`);
    const files = artifactFiles(deployed);
    assert.ok(files.delete(".semio-artifact.json"), `Managed artifact marker missing for ${pluginId}`);
    assert.ok(await verifyBrowserReceiptV1(files, proof, proof.identity), `Invalid production browser receipt for ${pluginId}`);
    assert.ok(proof.files.some(row => row.path.endsWith(".wasm")), `No WASM files for ${pluginId}`);
    assert.ok(files.has(MODULE_BRIDGE_FILE), `Bridge missing for ${pluginId}`);
    assert.equal(await fileSha256(join(source, descriptor)), component.semanticDescriptorSha256);
    assert.equal(readData(join(source, "🔣️.json")).value.manifest.pluginId, pluginId);
    const transpile = readData(join(source, transpileReceipt));
    receipts.push(transpile);
    const componentReceiptSha256 = await fileSha256(receiptPath);
    assert.equal(transpile.value.componentReceiptSha256, componentReceiptSha256);
    assert.equal(transpile.value.rawComponentSha256, component.wasmSha256);
    assert.equal(transpile.value.profile, mode);

    const instanceRow = activeRows.get(pluginId)!;
    assert.equal(await activationComponentDigestV1(deployed), instanceRow.artifactSha256,
      `Instance module differs from its activation receipt for ${pluginId}`);
    const url = (route: string, file: string) => new URL([route, directoryName, ...file.split("/")].map((part, index) => index ? encodeURIComponent(part) : part).join("/"), base);
    let installedSha256: string | undefined;
    if (owner.role === "extension") {
      const installed = join(instance.extensions, directoryName);
      const meta = readData(join(installed, EXTENSION_INSTALL_META));
      receipts.push(meta);
      const moduleUrl = `${MODULE_EXTENSION_ROUTE}/${directoryName}/${MODULE_BRIDGE_FILE}`;
      assert.equal(meta.value.extends, "process");
      assert.ok([instanceRow, sharedRows.get(pluginId)!].some(row =>
        matchesInstalledExtensionV1(meta.value, { ...row, directoryName, moduleUrl }, true)),
        `Installed extension does not name its activated package for ${pluginId}`);
      assert.ok(await installedExtensionBytesMatchV1(deployed, installed), `Installed extension bytes do not match ${pluginId}`);
      for (const row of proof.files) {
        const hash = row.path.endsWith(".js") ? await fileSha256(join(installed, row.path)) : row.sha256;
        await verifyServedSha256(url(MODULE_EXTENSION_ROUTE, row.path), hash);
      }
      installedSha256 = meta.sha256;
    } else {
      const bridge = proof.files.find(row => row.path === MODULE_BRIDGE_FILE)!;
      await verifyServedSha256(url(MODULE_PLUGIN_ROUTE, bridge.path), bridge.sha256);
    }
    components.push({ pluginId, directoryName, componentReceiptSha256, browserReceiptSha256: inventory.sha256,
      activationSha256: instanceRow.artifactSha256, semanticDescriptorSha256: component.semanticDescriptorSha256,
      sourceTreeDigest: component.sourceTreeDigest, wasmSha256: component.wasmSha256, installedSha256, files: proof.files.length });
  }
  for (const receipt of receipts) assert.equal(await fileSha256(receipt.path), receipt.sha256, `Publication changed during verification: ${receipt.path}`);
  assert.deepEqual(readServeInstanceLeaseV1(instance), lease, "The serving instance changed during verification");
  return { url: base.href, sourceCutDigest: sourceCut?.sourceDigest ?? null, activationSha256: active.sha256, sharedActivationSha256: shared.sha256, components };
}

async function verifySelectedSource() {
  const catalogOnly = process.argv.includes("--catalog-only");
  const sourceDigest = process.env.PROCESS_CUT_DIGEST;
  if (sourceDigest === undefined) return catalogOnly ? readProcessClosure() : verifyPublication(root);
  assert.match(sourceDigest, /^[a-f0-9]{64}$/, "Expected the exact retained source digest");
  const { checkoutSnapshotBaseV1, checkoutSnapshotIdV1, withExistingCheckoutSnapshotV1 } = await import(pathToFileURL(join(
    root, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts",
  )).href);
  const heldRoot = join(checkoutSnapshotBaseV1(root), checkoutSnapshotIdV1(sourceDigest));
  return withExistingCheckoutSnapshotV1(root, heldRoot, AbortSignal.timeout(600_000), async snapshot => {
    assert.equal(snapshot.digest, sourceDigest);
    return catalogOnly ? readProcessClosure(snapshot.root) : verifyPublication(snapshot.root, { version: 1, sourceDigest });
  });
}

if (import.meta.main) {
  console.log(JSON.stringify(await verifySelectedSource()));
}
