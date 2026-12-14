import { createHash } from "node:crypto";
import { writeFileSync } from "node:fs";
import { join, posix, resolve } from "node:path";
import { artifactsStorageSchema, stageRepositoryArtifacts, withArtifactDestinationTaskV1, withArtifactScratchV1, withRepositoryArtifactDestinationV1, withRepositoryArtifactGroupTaskV1, withRepositoryArtifactGroupV1 } from "@semio-tech/repo-lib/artifacts";
import { withRepositoryCacheStoreV1 } from "@semio-tech/repo-lib/storage";
import type { ScriptInvocation } from "@semio-tech/process/routing";
import type { ResourceLeaseControl } from "@semio-tech/process/leases";
import { requirePreparedComponentCutDeclarationV1, requirePreparedComponentCutPlanV1, requirePreparedComponentCutV1, requirePreparedComponentFactoryRostersV1, type PreparedComponentCutV1 } from "../../../✅️held/🟦️.ts";
import { factoryBrowserLayoutV1 } from "../../../../../../🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts";
import modelSchema from "../../../../../../📦️model/🧬️schema/🔣️.json" with { type: "json" };
import { componentModelRequestV1 } from "../../../../../../📦️model/📋️contract/🟦️.ts";
import { readRetainedComponentModelV1 } from "../../../../../../📦️model/👓️reading/🟦️.ts";
import { componentModuleOwnerV1, MODULE_BRIDGE_FILE } from "../../../../../../📇️registry/📦️deployment/🟦️.ts";
import { componentStageTargetV1 } from "../../../../../../🖨️describe/🧩️component-stage/🟦️.ts";
import { combineComponentDescriptorPairsV1 } from "../../../../../../🖨️describe/🧩️merge/🧩️core/🟦️.ts";
import { COMPONENT_RECEIPT_FILE, encodeComponentReceiptV1 } from "../../../../../../🖨️describe/🏷️component-receipt/🟦️.ts";
import { COMPONENT_SOURCES_FILE } from "../../../../../../🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { CATALOG_DESCRIPTOR_MAX_BYTES } from "../../../../../../📇️registry/✅️catalog-verification/🟦️.ts";
import { verifyBrowserFactoryDescriptorV1 } from "../../../../../../📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";
import { readArtifactBytesV1 } from "../../../../../../🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import { captureBrowserReceiptV1, verifyInspectedBrowserReceiptV1 } from "../../../../../../🌐️browser-bundle/🏗️materialization/🧾️browser-receipt/🟦️.ts";
import { admitTranspileReceiptV1, verifyPublishedCoresV1 } from "../../../../../../🌐️browser-bundle/🏗️materialization/🧾️transpile-receipt/🟦️.ts";
import { browserFactoryReceiptFileV1, pluginComponentBridgeSource } from "../../../../../../🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts";
import { builtPluginModulesRootIn } from "../../../../../../../🧑‍💻dev/♻️activation/🟦️.ts";
import { sourceCutProductsRootV1 } from "../../../../../../../🧑‍💻dev/♻️activation/📂️paths/📸️source-cut/🟦️.ts";
import { browserComponentFactoriesV1, browserComponentProvenanceV1, requireBrowserComponentGroupV1, type BrowserComponentDeclarationV1, type BrowserComponentMemberV1 } from "../🟦️.ts";

type Factory = BrowserComponentDeclarationV1 & Readonly<{ apps: readonly string[]; modelGeneration: string; browserPath: string; byteReceiptPath: string }>;
type Root = Readonly<{ pluginId: string; packageId: string; packageName: string; cratePath: string; directoryName?: string }>;
type Publication = Readonly<{ workspace: string; invocation: ScriptInvocation; control: ResourceLeaseControl; preparedCut: PreparedComponentCutV1; rootTarget: Root; members: readonly Factory[] }>;
const receiptLimit = 16 * 1024 * 1024;
const hash = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");
const decode = (bytes: Uint8Array): unknown => JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
const descriptorFile = "🛂️.descriptor.semio";
const descriptorJson = "🔣️.json";
const transpileFile = "🧾️transpile.json";

/** 📦️ Publishes one complete group from its exact retained factory models and byte receipts. */
export async function publishPreparedBrowserGroupV1(input: Publication): Promise<void> {
  const { workspace, invocation, control, preparedCut, rootTarget, members } = input;
  const cut = requirePreparedComponentCutV1(preparedCut, invocation, control);
  const target = componentStageTargetV1(cut.sourceRoot, join(cut.sourceRoot, rootTarget.cratePath, "Cargo.toml"));
  if (!target.directoryName || target.directoryName !== rootTarget.directoryName || target.pluginId !== rootTarget.pluginId || target.packageId !== rootTarget.packageId || target.packageName !== rootTarget.packageName) throw Error("Exact held group catalog owner required");
  const selected = new Set([target.pluginId]);
  const [roster] = await requirePreparedComponentFactoryRostersV1(preparedCut, invocation, control, selected);
  if (!roster || roster.owner.manifest !== posix.join(target.cratePath, "Cargo.toml") || roster.owner.name !== target.packageName || roster.shards.length !== members.length || roster.shards.some((shard, index) => {
    const member = members[index];
    return !member || shard.package !== member.package || shard.manifest !== posix.join(member.cratePath, "Cargo.toml") || shard.component !== member.component || JSON.stringify(shard.apps) !== JSON.stringify(member.apps);
  })) throw Error("Exact source-authored browser factory roster required");
  const plan = requirePreparedComponentCutPlanV1(preparedCut, invocation, control, selected);
  if (plan.passes.length !== 1 || (plan.jobs?.length ?? 0) !== 0 || Object.values(plan.stageAfter ?? {}).some(rows => rows.length) || members.length < 2 || plan.passes[0]?.packages.length !== members.length) throw Error("Complete independent prepared browser group required");
  const profile = "prototype" as const;
  const cutIdentity = { version: 1 as const, sourceDigest: cut.sourceDigest };
  const modules = builtPluginModulesRootIn(workspace, profile, cutIdentity);
  const output = join(modules, target.directoryName);
  const bytePath = join(modules, ".r", target.directoryName);
  const completionPath = join(modules, ".c", target.directoryName);
  const owner = componentModuleOwnerV1(target.cratePath);
  const policy = artifactsStorageSchema.definitions.Protocol.const;
  const artifact = (path: string, owner: string, maximumBytes: number = policy.maximumOutputBytes, maximumFiles: number = policy.maximumFiles) => ({ version: 1 as const, path, owner, maximumBytes, maximumFiles });

  await withRepositoryCacheStoreV1(workspace, "products", invocation, control, async (store, phase) => {
    const products = sourceCutProductsRootV1(store.root, cutIdentity);
    const rows = members.map(member => {
      const manifest = join(workspace, member.cratePath, "Cargo.toml");
      if (!plan.passes[0]?.packages.some(row => row.name === member.package && resolve(row.manifest) === resolve(manifest))) throw Error("Undeclared browser group factory");
      requirePreparedComponentCutDeclarationV1(preparedCut, invocation, phase, manifest, member.package);
      const layout = factoryBrowserLayoutV1(modules, posix.join(member.cratePath, "Cargo.toml"));
      if (member.browserPath !== layout.directory || member.byteReceiptPath !== join(layout.receiptDirectory, "receipt.json")) throw Error("Exact cut-qualified browser factory artifact required");
      const intent = { version: 1 as const, mode: profile, pluginId: target.pluginId, cratePath: member.cratePath };
      return { member, intent, model: componentModelRequestV1(products, intent, member.modelGeneration), layout };
    });
    const requests = rows.flatMap(row => [row.model, artifact(row.layout.directory, row.layout.owner), artifact(row.layout.receiptDirectory, "browser-receipt:" + row.member.cratePath, receiptLimit, 1)]);
    await withRepositoryArtifactGroupV1({ workspace, invocation, storage: store.storage, control: store.control, phaseControl: phase, requests, retainFileDigests: true }, group => withRepositoryArtifactGroupTaskV1(group, invocation, async held => {
      const lookup = (path: string) => {
        const value = held.artifacts.find(row => row.path === path);
        if (!value) throw Error("Complete owned browser factory evidence required");
        return value;
      };
      const files = new Map<string, { path: string; sha256: string; size: number }>();
      const add = (name: string, path: string, sha256: string | undefined, size: number | undefined) => {
        if (!sha256 || size === undefined) throw Error("Physical browser factory file facts required");
        const old = files.get(name);
        if (old && (old.sha256 !== sha256 || old.size !== size)) throw Error("Conflicting browser factory file");
        files.set(name, { path, sha256, size });
      };
      const observed: BrowserComponentMemberV1[] = [];
      const pairs: { jsonBytes: Uint8Array; packBytes: Uint8Array }[] = [];
      const sourceDigests: string[] = [];
      for (const row of rows) {
        const { member } = row, model = await readRetainedComponentModelV1(row.intent, lookup(row.model.path)), browser = lookup(row.layout.directory), byteReceipt = lookup(row.layout.receiptDirectory);
        const read = (name: string, limit: number) => readArtifactBytesV1(join(browser.path, name), limit, held.control.signal);
        const rawReceipt = await read(COMPONENT_RECEIPT_FILE, receiptLimit), sourceReceipt = await read(COMPONENT_SOURCES_FILE, receiptLimit), transpileBytes = await read(transpileFile, receiptLimit);
        const transpile = admitTranspileReceiptV1(decode(transpileBytes));
        if (model.receipt.packageId !== target.packageId || hash(rawReceipt) !== hash(encodeComponentReceiptV1(model.receipt)) || hash(sourceReceipt) !== hash(await readArtifactBytesV1(join(model.root, modelSchema.definitions.Protocol.const.sources), receiptLimit, held.control.signal)) || transpile.componentReceiptSha256 !== hash(rawReceipt) || transpile.rawComponentSha256 !== model.receipt.wasmSha256) throw Error("Browser factory does not bind its retained model");
        const identity = { owner: row.layout.owner, plugin: target.pluginId, package: member.package, profile, sourceTreeDigest: model.receipt.sourceTreeDigest, provenanceSha256: model.receipt.provenanceSha256, sourceCutDigest: cut.sourceDigest };
        if (byteReceipt.files.length !== 1 || byteReceipt.files[0] !== "receipt.json" || !verifyInspectedBrowserReceiptV1(browser.files, browser.fileDigests, browser.fileBytes, decode(await readArtifactBytesV1(join(byteReceipt.path, "receipt.json"), receiptLimit, held.control.signal)), identity, held.control.signal)) throw Error("Browser factory byte receipt differs");
        const base = member.package.replaceAll("-", "_");
        if (transpile.profile !== profile || transpile.transpile.key.tools.base !== base || !browser.files.includes(base + ".js")) throw Error("Exact browser factory module required");
        verifyPublishedCoresV1(transpile, browser.files.filter(name => name.startsWith(base + ".core") && name.endsWith(".wasm")).map(path => ({ path, bytes: browser.fileBytes![path]!, sha256: browser.fileDigests![path]! })));
        const jsonBytes = await readArtifactBytesV1(model.descriptor, CATALOG_DESCRIPTOR_MAX_BYTES, held.control.signal);
        const packBytes = await readArtifactBytesV1(model.descriptorPack, CATALOG_DESCRIPTOR_MAX_BYTES, held.control.signal);
        verifyBrowserFactoryDescriptorV1(await read(descriptorJson, CATALOG_DESCRIPTOR_MAX_BYTES), packBytes, await read(descriptorFile, CATALOG_DESCRIPTOR_MAX_BYTES));
        pairs.push({ jsonBytes, packBytes });
        sourceDigests.push(model.receipt.sourceTreeDigest);
        observed.push({ component: member.component, package: member.package, cratePath: member.cratePath, modelGeneration: member.modelGeneration, componentReceiptSha256: hash(rawReceipt), transpileReceiptSha256: hash(transpileBytes) });
        const renamed = new Map<string, string>([[COMPONENT_RECEIPT_FILE, browserFactoryReceiptFileV1(base)], [COMPONENT_SOURCES_FILE, base + ".sources.json"], [transpileFile, base + ".transpile.json"]]);
        for (const name of browser.files) {
          if (name === descriptorFile || name === descriptorJson) continue;
          if (name === MODULE_BRIDGE_FILE) throw Error("Factory intermediate must have no plugin bridge");
          add(renamed.get(name) ?? name, join(browser.path, name), browser.fileDigests?.[name], browser.fileBytes?.[name]);
        }
      }
      const pair = combineComponentDescriptorPairsV1({ version: 1, pluginId: target.pluginId, packageId: target.packageId, mode: profile, shards: members.map(row => ({ package: row.package, manifest: posix.join(row.cratePath, "Cargo.toml"), component: row.component, apps: row.apps })) }, pairs);
      const descriptorSha256 = hash(pair.packBytes);
      const identity = { owner, plugin: target.pluginId, package: target.packageName, profile, sourceTreeDigest: hash(JSON.stringify(sourceDigests)), provenanceSha256: browserComponentProvenanceV1({ sourceCutDigest: cut.sourceDigest, plugin: target.pluginId, profile, descriptorSha256, members: observed }), sourceCutDigest: cut.sourceDigest };
      const payload = new Map([...files].map(([name, row]) => [name, row.path]));
      await withArtifactScratchV1({ workspace, invocation, storage: store.storage, control: store.control, phaseControl: held.control, request: { version: 1, mode: profile, owner: "browser/group/" + target.pluginId } }, scratch => withArtifactDestinationTaskV1(scratch, invocation, async sink => {
        const write = (name: string, bytes: Uint8Array | string) => {
          if (payload.has(name)) throw Error("Factory file collides with group publication metadata");
          const path = join(sink.directory, name);
          writeFileSync(path, bytes, { flag: "wx" });
          return path;
        };
        const factories = browserComponentFactoriesV1({ members: observed });
        payload.set(descriptorJson, write(descriptorJson, pair.jsonBytes));
        payload.set(descriptorFile, write(descriptorFile, pair.packBytes));
        payload.set(MODULE_BRIDGE_FILE, write(MODULE_BRIDGE_FILE, pluginComponentBridgeSource(factories[observed[0]!.component]!, factories, "per-factory")));
        const receipt = await captureBrowserReceiptV1(payload, identity, sink.control.signal);
        const byteData = JSON.stringify(receipt) + "\n";
        const expected = { sourceCutDigest: cut.sourceDigest, plugin: target.pluginId, profile, descriptorSha256, browserReceiptSha256: hash(byteData) };
        const proof = requireBrowserComponentGroupV1({ version: 1, ...expected, members: observed }, expected, members);
        const byteFile = write("receipt.json", byteData), complete = write("completion.json", JSON.stringify(proof) + "\n");
        const stage = (directory: string, owner: string, payload: ReadonlyMap<string, string>) => withRepositoryArtifactDestinationV1({ workspace, invocation, storage: store.storage, control: store.control, phaseControl: sink.control, directory }, destination => stageRepositoryArtifacts(destination, owner, payload));
        await held.recheck();
        requirePreparedComponentCutV1(preparedCut, invocation, sink.control);
        await stage(output, owner, payload);
        await stage(bytePath, "browser-receipt:" + target.cratePath, new Map([["receipt.json", byteFile]]));
        await withRepositoryArtifactGroupV1({ workspace, invocation, storage: store.storage, control: store.control, phaseControl: sink.control, requests: [artifact(output, owner), artifact(bytePath, "browser-receipt:" + target.cratePath, receiptLimit, 1)], retainFileDigests: true }, result => withRepositoryArtifactGroupTaskV1(result, invocation, async published => {
          const browser = published.artifacts.find(row => row.path === output), bytes = published.artifacts.find(row => row.path === bytePath);
          if (!browser || !bytes || bytes.files.length !== 1 || bytes.files[0] !== "receipt.json" || hash(await readArtifactBytesV1(join(bytes.path, "receipt.json"), receiptLimit, published.control.signal)) !== expected.browserReceiptSha256 || !verifyInspectedBrowserReceiptV1(browser.files, browser.fileDigests, browser.fileBytes, receipt, identity, published.control.signal)) throw Error("Published browser group differs from its byte receipt");
          await published.recheck();
          await held.recheck();
          requirePreparedComponentCutV1(preparedCut, invocation, published.control);
        }));
        await stage(completionPath, "browser-completion:" + target.cratePath, new Map([["completion.json", complete]]));
      }));
    }));
  });
}
