import { lstat, readFile } from "node:fs/promises";
import { basename, dirname, isAbsolute, join, resolve } from "node:path";
import { validateJsonSchemaSubset } from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { artifactsStorageSchema, readNativeCallerAuthorityV1, withRepositoryArtifactGroupTaskV1, withRepositoryArtifactGroupV1,sameCallerCheckoutV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import { repositoryCachePartitionDirectoryV1, withRepositoryCacheStoreV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import { requireIssuedResourceControlInvocationV1, type ScriptInvocation } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type { ResourceLeaseControl } from "@semio-tech/process/leases";
import { componentModelDirectoryKeyV1, componentModelLayoutV1, readComponentModelIntentV1 } from "../../../🔌️plugin/📦️packages/🦀️rust/📦️model/📋️contract/🟦️.ts";
import { resolveComponentModelRequestV1 } from "../../../🔌️plugin/📦️model/🧭️head/🟦️.ts";
import modelSchema from "../../../🔌️plugin/📦️model/🧬️schema/🔣️.json" with { type: "json" };
import { readRetainedComponentModelV1 } from "../../../🔌️plugin/📦️packages/🦀️rust/📦️model/👓️reading/🟦️.ts";
import { readNativeCatalogV1 } from "../../../🔌️plugin/📇️registry/📥️runtime/🟦️.ts";
import { assertComponentCheckoutProvenanceV1 } from "../../../🔌️plugin/📦️model/📸️provenance/🟦️.ts";
import { parseComponentSourcesV1 } from "../../../🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { readArtifactBytesV1 } from "../../../🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import { withExistingCheckoutSnapshotV1 } from "../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { requireHeldMcpCheckoutV1, type HeldMcpCheckoutV1 } from "../🏗️staging/mcp-checkout.ts";
import { mcpModelCopyStoreV1, type McpModelCopiesV1, type McpModelCopySourceV1 } from "./🔗️copies/🟦️.ts";
import schema from "./🔣️.json" with { type: "json" };

const policy = schema.definitions.Protocol.const, layoutPolicy = modelSchema.definitions.Layout.const;
type Mode = "prototype" | "release";
type ModelLocation = Readonly<{ pluginId: string; cratePath: string; root: string; preparedActor?: { imageSha256: string; imageBytes: number } }>;
type ModelManifest = Readonly<{ version: 1; mode: Mode; models: readonly ModelLocation[] }>;

/** 📋️ Admits only mode-bound model locations for the native child. */
export function encodeMcpComponentModelManifestV1(value: unknown): string {
  if (validateJsonSchemaSubset(schema, value).length) throw Error("Closed MCP component model manifest required");
  const manifest = value as ModelManifest;
  const seen = new Set<string>();
  for (const row of manifest.models) {
    const expected = join("browser", manifest.mode, layoutPolicy.directory, componentModelDirectoryKeyV1(row.cratePath));
    if (seen.has(row.pluginId) || !isAbsolute(row.root) || resolve(row.root) !== row.root || !dirname(row.root).endsWith(join("/", expected)) || !new RegExp(`^[a-f0-9]{${layoutPolicy.generationLength}}$`, "u").test(basename(row.root))) throw Error("Exact MCP component model location required");
    seen.add(row.pluginId);
  }
  const encoded = JSON.stringify(manifest);
  if (Buffer.byteLength(encoded) > policy.maximumBytes) throw Error("Finite MCP component model manifest required");
  return encoded;
}

/** 📦️ Verifies the selected catalog's installed component models and serves the native child from shared copies, so the product image is free while `body` runs; without room for the copies the image stays retained around `body`. */
export async function withMcpComponentEnvironmentV1<T>(workspace: string, invocation: ScriptInvocation, phase: ResourceLeaseControl, environment: NodeJS.ProcessEnv, body: (environment: NodeJS.ProcessEnv, control: ResourceLeaseControl) => Promise<T>, checkout?: HeldMcpCheckoutV1, observeHead?: (head: string) => void): Promise<T> {
  requireIssuedResourceControlInvocationV1(phase, invocation);
  const held = checkout === undefined ? undefined : requireHeldMcpCheckoutV1(checkout, invocation, phase);
  if (held && resolve(held.workspace) !== resolve(workspace)) throw Error("Exact held MCP component workspace required");
  const catalogRoot = environment.SEMIO_PLUGIN_CATALOG;
  const childEnvironment = { ...environment };
  delete childEnvironment[policy.environment];
  if (!catalogRoot) { const result = await body(childEnvironment, phase); if (checkout) requireHeldMcpCheckoutV1(checkout, invocation, phase); return result; }
  const authority = readNativeCallerAuthorityV1(invocation.capabilities);
  if (!sameCallerCheckoutV1(authority.original,workspace)) throw Error("Actual MCP component workspace required");
  const mode = authority.original.buildMode;
  const issuedRoot = resolve(authority.sourceRoot) === resolve(workspace) ? undefined : authority.sourceRoot;
  if (held && (held.mode !== mode || issuedRoot !== undefined && resolve(issuedRoot) !== resolve(held.sourceRoot))) throw Error("Exact held MCP component source required");
  const sourceRoot = held?.sourceRoot ?? issuedRoot;
  const admit = async (): Promise<T> => {
  const catalog = readNativeCatalogV1(JSON.parse(await readFile(join(catalogRoot, "🦀️catalog.json"), { encoding: "utf8", signal: phase.signal })));
  try {
    const partition = await lstat(repositoryCachePartitionDirectoryV1(workspace, "products"));
    if (!partition.isDirectory()) throw Error("Original MCP products partition directory required");
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
    phase.signal.throwIfAborted();
    observeHead?.(repositoryCachePartitionDirectoryV1(workspace, "products"));
    return body(childEnvironment, phase);
  }
  let storeOpened = false, copies: McpModelCopiesV1 | undefined;
  type Admitted = Readonly<{ value: T }> | "released";
  try {
  const admitted = await withRepositoryCacheStoreV1<Admitted>(workspace, "products", invocation, phase, async (store, control) => {
    storeOpened = true;
    const available: { intent: ReturnType<typeof readComponentModelIntentV1>; request: Awaited<ReturnType<typeof resolveComponentModelRequestV1>> }[] = [];
    for (const row of catalog.plugins) {
      control.signal.throwIfAborted();
      const intent = readComponentModelIntentV1({ version: 1, mode, pluginId: row.pluginId, cratePath: row.cratePath });
      try {
        observeHead?.(componentModelLayoutV1(store.root, intent).head);
        const request = await resolveComponentModelRequestV1(store.root, intent, control.signal);
        await lstat(request.path);
        available.push({ intent, request });
      } catch (error) {
        control.signal.throwIfAborted();
        if ((error as NodeJS.ErrnoException).code !== "ENOENT") {
          process.stderr.write(`[semio-os-mcp] component model head of ${intent.pluginId} withheld until republished: ${error instanceof Error ? error.message : String(error)}\n`);
        }
      }
    }
    if (!available.length) return "released";
    return withRepositoryArtifactGroupV1({ workspace, invocation, storage: store.storage, control: store.control, phaseControl: control, requests: available.map(row => row.request) }, group =>
      withRepositoryArtifactGroupTaskV1(group, invocation, async retained => {
        const byPath = new Map(retained.artifacts.map(artifact => [artifact.path, artifact]));
        const models: ModelLocation[] = [], sources: McpModelCopySourceV1[] = [];
        for (const { intent, request } of available) {
          const artifact = byPath.get(request.path);
          if (!artifact) throw Error("Retained MCP component model required");
          let model: Awaited<ReturnType<typeof readRetainedComponentModelV1>>;
          try {
            model = await readRetainedComponentModelV1(intent, artifact);
            if (sourceRoot !== undefined) {
              const bytes = await readArtifactBytesV1(join(model.root, modelSchema.definitions.Protocol.const.sources), artifactsStorageSchema.definitions.Protocol.const.maximumOutputBytes, retained.control.signal);
              const sources = parseComponentSourcesV1(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
              if (sources.sourceTreeDigest !== model.receipt.sourceTreeDigest) throw Error("Exact retained MCP model sources required");
              await assertComponentCheckoutProvenanceV1(sourceRoot, { sourceTreeDigest: sources.sourceTreeDigest, sources: sources.rows }, retained.control.signal);
              await model.recheck();
            }
          } catch (error) {
            retained.control.signal.throwIfAborted();
            process.stderr.write(`[semio-os-mcp] component model of ${intent.pluginId} withheld until republished: ${error instanceof Error ? error.message : String(error)}\n`);
            continue;
          }
          const { preparation } = model;
          const preparedActor = preparation ? { imageSha256: preparation.imageSha256, imageBytes: preparation.imageBytes } : undefined;
          models.push({ pluginId: intent.pluginId, cratePath: intent.cratePath, root: model.root, ...(preparedActor ? { preparedActor } : {}) });
          sources.push({ pluginId: intent.pluginId, root: model.root, files: artifact.files, recheck: model.recheck });
          await retained.control.publish({ resource: "mcp:component-models", mode: "shared", elapsedMs: 0 });
        }
        copies = await mcpModelCopyStoreV1().take(sources, retained.control);
        if (checkout) requireHeldMcpCheckoutV1(checkout, invocation, retained.control);
        childEnvironment[policy.environment] = encodeMcpComponentModelManifestV1({ version: 1, mode, models: copies ? models.map((model, index) => ({ ...model, root: copies!.roots[index]! })) : models });
        return copies ? "released" : { value: await body(childEnvironment, retained.control) };
      }));
  }).catch(async (error): Promise<Admitted> => {
    phase.signal.throwIfAborted();
    if (storeOpened || !environment.SEMIO_OS_MCP_BIN) throw error;
    process.stderr.write(`[semio-os-mcp] using the explicit native executable without component models: ${error instanceof Error ? error.message : String(error)}\n`);
    return { value: await body(childEnvironment, phase) };
  });
  return admitted === "released" ? await body(childEnvironment, phase) : admitted.value;
  } finally { await copies?.release(); }
  };
  const result = held || sourceRoot === undefined ? await admit() : await withExistingCheckoutSnapshotV1(workspace, sourceRoot, phase.signal, () => admit());
  if (checkout) requireHeldMcpCheckoutV1(checkout, invocation, phase);
  return result;
}
