import { createHash } from "node:crypto";
import { writeFileSync } from "node:fs";
import { isAbsolute, join, relative, sep } from "node:path";
import { validateJsonSchemaSubset } from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { withRepositoryCacheStoreV1 } from "../../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import { artifactsStorageSchema, stageRepositoryArtifacts, withArtifactDestinationTaskV1, withArtifactScratchV1, withRepositoryArtifactDestinationV1, withRepositoryArtifactGroupTaskV1, withRepositoryArtifactGroupV1, withRepositoryArtifactTaskV1, withRepositoryArtifactV1 } from "../../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import { readRetainedComponentModelV1 } from "../../../../📦️model/👓️reading/🟦️.ts";
import { requirePublishedComponentModelV1, type PublishedComponentModelV1 } from "../../../../📦️model/🟦️.ts";
import modelSchema from "../../../../📦️model/🧬️schema/🔣️.json" with { type: "json" };
import { componentBrowserProductsRootV1, type ComponentModuleWorkV1 } from "../../../../🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts";
import { verifyInspectedBrowserReceiptV1 } from "../../../../🌐️browser-bundle/🏗️materialization/🧾️browser-receipt/🟦️.ts";
import { readArtifactBytesV1 } from "../../../../🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import { componentModuleOwnerV1 } from "../../../../📇️registry/📦️deployment/🟦️.ts";
import { COMPONENT_RECEIPT_FILE, encodeComponentReceiptV1 } from "../../../../🖨️describe/🏷️component-receipt/🟦️.ts";
import { COMPONENT_SOURCES_FILE } from "../../../../🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import type { DescriptorEmitterPinV1 } from "../../../../🖨️describe/🛠️emitter/📋️contract/🟦️.ts";
import { requirePreparedComponentCutV1, requirePreparedComponentCutPlanV1 } from "../✅️held/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

const maxReceiptBytes = 16 * 1024 * 1024;
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const pinEqual = (left: DescriptorEmitterPinV1 | undefined, right: DescriptorEmitterPinV1 | undefined) =>
  left === undefined ? right === undefined : right !== undefined && ["version", "mode", "platform", "binarySha256", "receiptSha256", "indexSha256"].every(key => left[key as keyof DescriptorEmitterPinV1] === right[key as keyof DescriptorEmitterPinV1]);

/** 🧩️ Selects per-component completion for the authenticated Sourcing group or an independent singleton. */
export function preparedBrowserCompletionEnabledV1(variant:string,passes:number,packages:number,jobs:number,dependencies:number):boolean{
 return variant==="sourcing"||(passes===1&&packages===1&&jobs===0&&dependencies===0);
}

/** 🏁️ Publishes a completion only while the exact owned model, browser and receipt remain retained. */
export async function publishPreparedBrowserCompletionV1(work: ComponentModuleWorkV1, model: PublishedComponentModelV1, expectedPin: DescriptorEmitterPinV1 | undefined): Promise<void> {
  requirePublishedComponentModelV1(model, work.control);
  if (!work.preparedCut || !work.target.directoryName) throw Error("Prepared browser component required");
  const cut = requirePreparedComponentCutV1(work.preparedCut, work.invocation, work.control);
  const plan = requirePreparedComponentCutPlanV1(work.preparedCut, work.invocation, work.control, new Set([work.target.pluginId]));
  if (plan.passes.length !== 1 || plan.passes[0]?.packages.length !== 1 || plan.passes[0].packages[0]?.name !== work.target.packageName || (plan.jobs?.length ?? 0) !== 0 || Object.values(plan.stageAfter ?? {}).some(rows => rows.length !== 0)) throw Error("Exact prepared singleton declaration required");
  if (!pinEqual(model.emitterPin, expectedPin)) throw Error("Actual descriptor emitter selection differs");
  const mode = model.receipt.profile;
  if (mode !== "prototype") throw Error("Prototype browser completion required");
  const browserRoot = componentBrowserProductsRootV1(work), browserPath = join(browserRoot, work.target.directoryName);
  const byteReceiptPath = join(browserRoot, ".r", work.target.directoryName), completionPath = join(browserRoot, ".c", work.target.directoryName);
  const owner = componentModuleOwnerV1(work.target.cratePath), byteOwner = "browser-receipt:" + work.target.cratePath, completionOwner = "browser-completion:" + work.target.cratePath;
  const intent = { version: 1 as const, mode, pluginId: work.target.pluginId, cratePath: work.target.cratePath };
  const policy = artifactsStorageSchema.definitions.Protocol.const;
  await withRepositoryCacheStoreV1(work.repoRoot, "products", work.invocation, work.control, async (store, phase) => {
    const modelRequest = model.request;
    for (const input of [modelRequest.path, browserPath, byteReceiptPath]) {
      const inside = (parent: string, child: string) => {
        const distance = relative(parent, child);
        return distance === "" || !isAbsolute(distance) && distance !== ".." && !distance.startsWith(".." + sep);
      };
      if (inside(input, completionPath) || inside(completionPath, input)) throw Error("Completion and input artifact roots must be disjoint");
    }
    const requests = [modelRequest, { version: 1 as const, path: browserPath, owner, maximumBytes: policy.maximumOutputBytes, maximumFiles: policy.maximumFiles }, { version: 1 as const, path: byteReceiptPath, owner: byteOwner, maximumBytes: maxReceiptBytes, maximumFiles: 1 }];
    await withRepositoryArtifactGroupV1({ workspace: work.repoRoot, invocation: work.invocation, storage: store.storage, control: store.control, phaseControl: phase, requests, retainFileDigests: true }, group => withRepositoryArtifactGroupTaskV1(group, work.invocation, async held => {
      const modelArtifact = held.artifacts.find(row => row.path === modelRequest.path), browser = held.artifacts.find(row => row.path === browserPath), byteReceipt = held.artifacts.find(row => row.path === byteReceiptPath);
      if (!modelArtifact || !browser || !byteReceipt || byteReceipt.files.length !== 1 || byteReceipt.files[0] !== "receipt.json") throw Error("Complete owned browser evidence required");
      const actual = await readRetainedComponentModelV1(intent, modelArtifact);
      if (!pinEqual(actual.descriptorEmitter?.emitter, expectedPin) || encodeComponentReceiptV1(actual.receipt) !== encodeComponentReceiptV1(model.receipt)) throw Error("Retained model differs from completed model");
      const identity = { owner, plugin: work.target.pluginId, package: work.target.packageName, profile: mode, sourceTreeDigest: actual.receipt.sourceTreeDigest, provenanceSha256: actual.receipt.provenanceSha256, sourceCutDigest: cut.sourceDigest };
      const bytes = await readArtifactBytesV1(join(byteReceipt.path, "receipt.json"), maxReceiptBytes, held.control.signal);
      const browserReceipt: unknown = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
      const files = new Map(browser.files.map(name => [name, join(browser.path, name)]));
      if (!verifyInspectedBrowserReceiptV1(browser.files, browser.fileDigests, browser.fileBytes, browserReceipt, identity, held.control.signal)) throw Error("Retained browser byte receipt differs");
      for (const [browserName, modelName] of [[COMPONENT_RECEIPT_FILE, modelSchema.definitions.Protocol.const.receipt], [COMPONENT_SOURCES_FILE, modelSchema.definitions.Protocol.const.sources]] as const) {
        const source = files.get(browserName);
        if (!source || sha(await readArtifactBytesV1(source, maxReceiptBytes, held.control.signal)) !== sha(await readArtifactBytesV1(join(actual.root, modelName), maxReceiptBytes, held.control.signal))) throw Error("Browser and model evidence differ");
      }
      const proof = { version: 1 as const, sourceCutDigest: cut.sourceDigest, plugin: work.target.pluginId, cratePath: work.target.cratePath, package: work.target.packageName, profile: mode, modelGeneration: model.generation, emitterPin: expectedPin ?? null, browserReceiptSha256: sha(bytes) };
      if (validateJsonSchemaSubset(schema, proof).length) throw Error("Closed browser completion required");
      await held.recheck();
      requirePublishedComponentModelV1(model, held.control);
      requirePreparedComponentCutV1(work.preparedCut, work.invocation, held.control);
      await withArtifactScratchV1({ workspace: work.repoRoot, invocation: work.invocation, storage: store.storage, control: store.control, phaseControl: held.control, request: { version: 1, mode, owner: "browser/completion/" + work.target.pluginId } }, scratch => withArtifactDestinationTaskV1(scratch, work.invocation, async sink => {
        const path = join(sink.directory, "completion.json"), encoded = JSON.stringify(proof) + "\n";
        writeFileSync(path, encoded);
        await withRepositoryArtifactDestinationV1({ workspace: work.repoRoot, invocation: work.invocation, storage: store.storage, control: store.control, phaseControl: sink.control, directory: completionPath }, destination => stageRepositoryArtifacts(destination, completionOwner, new Map([["completion.json", path]])));
        await withRepositoryArtifactV1({ workspace: work.repoRoot, invocation: work.invocation, storage: store.storage, control: store.control, phaseControl: sink.control, request: { version: 1, path: completionPath, owner: completionOwner, maximumBytes: maxReceiptBytes, maximumFiles: 1 } }, reader => withRepositoryArtifactTaskV1(reader, work.invocation, async artifact => {
          if (artifact.files.length !== 1 || artifact.files[0] !== "completion.json" || new TextDecoder("utf-8", { fatal: true }).decode(await readArtifactBytesV1(join(artifact.path, "completion.json"), maxReceiptBytes, artifact.control.signal)) !== encoded) throw Error("Published browser completion differs");
          await artifact.recheck();
        }));
      }));
      await held.recheck();
      requirePublishedComponentModelV1(model, held.control);
      requirePreparedComponentCutV1(work.preparedCut, work.invocation, held.control);
    }));
  });
}
