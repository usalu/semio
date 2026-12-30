import { join, posix } from "node:path";
import { builtPluginModulesRootIn } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/♻️activation/🟦️.ts";
import { componentModuleOwnerV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { publishCatalogFilesV1, renderCatalogFiles } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📽️projection/🟦️.ts";
import { catalogGeneratorDigestV1, catalogReceiptCurrentV1, readCatalogReceiptV1, recordingCatalogViewV1, writeCatalogReceiptV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🧾️catalog-receipt/🟦️.ts";
import { REGISTRY_DESCRIPTOR_MAX_BYTES } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🧬️schema/🟦️.ts";
import { readArtifactBytesV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import { artifactsStorageSchema, readNativeCallerAuthorityV1, sameCallerCheckoutV1, withArtifactDestinationTaskV1, withArtifactScratchV1, withRepositoryArtifactGroupTaskV1, withRepositoryArtifactGroupV1, type RepositoryArtifactRequestV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import { withRepositoryCacheStoreV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import type { RepositoryArtifactGroupV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/👓️reading/📚️group/🟦️.ts";
import type { ResourceLeaseControl } from "../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import type { ScriptInvocation } from "../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { normsCatalogDescriptorViewV1 } from "../🌳️descriptor-view/🟦️.ts";
import { verifyNormsCatalogBindingV1 } from "../🔐️binding/🟦️.ts";
import { withNormsReleaseSourceV1 } from "../📸️source/🟦️.ts";

type HeldNormsCatalog = Awaited<ReturnType<typeof verifyNormsCatalogBindingV1>> & Readonly<{ catalogRoot: string; moduleRoot: string; sourceRoot: string; requireSourceFiles: (paths: readonly string[]) => Promise<void>; signal: AbortSignal }>;
type ReleaseArtifactRequests = (paths: Readonly<{ moduleRoot: string; productsRoot: string }>) => readonly RepositoryArtifactRequestV1[];

/** 📤️ Holds the actual checkout and browser release while rendering and consuming the strict Norms catalog. */
export async function withNormsReleaseCatalogV1<T>(workspace: string, invocation: ScriptInvocation, control: ResourceLeaseControl, sourceCutDigest: string, consume: (catalog: HeldNormsCatalog, recheck: () => Promise<void>, artifacts: RepositoryArtifactGroupV1) => Promise<T>, releaseArtifacts?: ReleaseArtifactRequests): Promise<T> {
  const { codeRoot, original } = readNativeCallerAuthorityV1(invocation.capabilities);
  if (original.buildMode !== "release" || !sameCallerCheckoutV1(original, workspace)) throw Error("A release invocation in the Norms workspace is required");
  return withNormsReleaseSourceV1(workspace, sourceCutDigest, control.signal, async cut => {
    const { root: sourceRoot, publication, components: rows } = cut;
    const policy = artifactsStorageSchema.definitions.Protocol.const;
    if (catalogGeneratorDigestV1(sourceRoot) !== catalogGeneratorDigestV1(codeRoot)) throw Error("The Norms catalog requires a source cut captured with the running registry generator");
    const moduleRoot = builtPluginModulesRootIn(workspace, "release", { version: 1, sourceDigest: cut.digest });
    const requests = rows.flatMap(row => [
      { version: 1 as const, path: join(moduleRoot, row.directoryName), owner: componentModuleOwnerV1(row.cratePath), maximumBytes: policy.maximumOutputBytes, maximumFiles: policy.maximumFiles },
      { version: 1 as const, path: join(moduleRoot, ".r", row.directoryName), owner: `browser-receipt:${row.cratePath}`, maximumBytes: policy.maximumManifestBytes, maximumFiles: 1 },
    ]);
    return withRepositoryCacheStoreV1(workspace, "products", invocation, control, (store, phase) =>
      withArtifactScratchV1({ workspace, invocation, storage: store.storage, control: store.control, phaseControl: phase, request: { version: 1, mode: "release", owner: "norms:catalog" } }, scratch =>
        withArtifactDestinationTaskV1(scratch, invocation, sink =>
          withRepositoryArtifactGroupV1({ workspace, invocation, storage: store.storage, control: store.control, phaseControl: sink.control, requests: [...requests, ...(releaseArtifacts?.({ moduleRoot, productsRoot: store.root }) ?? [])] }, group =>
            withRepositoryArtifactGroupTaskV1(group, invocation, async held => {
          const descriptors = new Map<string, Uint8Array>();
          for (const row of rows) descriptors.set(posix.join(row.cratePath, "../..", "🔣️.json"), await readArtifactBytesV1(join(moduleRoot, row.directoryName, "🔣️.json"), REGISTRY_DESCRIPTOR_MAX_BYTES, held.control.signal));
          const source = normsCatalogDescriptorViewV1(sourceRoot, descriptors), view = recordingCatalogViewV1(source, sourceRoot);
          const { files } = renderCatalogFiles(sourceRoot, view.view, "refuse", publication);
          const catalogRoot = join(sink.directory, "catalog");
          publishCatalogFilesV1(catalogRoot, files);
          writeCatalogReceiptV1(sourceRoot, catalogRoot, view.observations());
          const verified = await verifyNormsCatalogBindingV1({ sourceRoot, catalogRoot, moduleRoot, descriptors, sourceCutDigest: cut.digest, signal: held.control.signal });
          const check = async () => {
            await held.recheck();
            if (!catalogReceiptCurrentV1(sourceRoot, catalogRoot, source) || readCatalogReceiptV1(sourceRoot, catalogRoot)?.outputs !== verified.catalogOutputsDigest) throw Error("The held Norms publication changed");
          };
          await check();
          const result = await consume({ ...verified, catalogRoot, moduleRoot, sourceRoot, requireSourceFiles: cut.requireFiles, signal: held.control.signal }, check, held);
          await check();
          return result;
        })))));
  });
}
