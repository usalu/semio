import { activationReceiptDeltaV1 } from "../🔖️receipt/🟦️.ts";
/** 🚀️ The runtime of the plugin activation Vite plugin: receipt observation, freshness reporting and lazy plugin materialization. The plugin shell loads it at server-configure time so the shell stays config-shaped. */
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { receiveScriptProcessInvocation, withHandledScriptInvocationSignalV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { enterScriptProcessServiceV1 } from "../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import { checkResourceLeaseControl } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { DEV_STREAM_ROUTES } from "@semio-tech/framework-os";
import type { PluginSourceEvent } from "@semio-tech/framework";
import { MODULE_BRIDGE_FILE } from "@semio-tech/plugin-registry/deployment";
import { readStagedSourceContentHash, resolveBootSourceContentHashes, SOURCE_FRESHNESS_COMPONENT_CONCURRENCY, mapBoundedV1, stagedModuleMtime, writeStagedSourceFreshness } from "@semio-tech/framework-plugin/build/freshness";
import { ACTIVATION_RECEIPT_FILE, activationSourceFreshnessDirectory, activationSourceFreshnessKey, nextActivationReceipt, observeActivationReceipts, publishActivationReceipt, readActivationReceipt, stagedModuleReportLines, stagedModuleVerdict, type ActivationReceipt, type StagedModuleFacts } from "../../../♻️activation/🟦️.ts";
import { stagedComponentFacts } from "../../../♻️activation/🔍️freshness/🟦️.ts";
import { readRequiredCatalogProjectionV1 } from "../../../../🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts";
import { runtimeComponentClosure } from "@semio-tech/repo-lib/inventory/tooling";
import { preparedComponentVerdict } from "../../../♻️activation/🟦️.ts";
import { activationComponentDigestV1 } from "../../../♻️activation/🔖️identity/🟦️.ts";
import { STREAM_MUX_BOUNDS_V1, type StreamMuxJobV1, type StreamMuxJsonV1 } from "@semio-tech/framework/io/stream-mux";
import { REPO_ROOT } from "../../🧭️repo-root/🟦️.ts";
import { devStreamMuxServer, type DevUpgradeServer } from "../../🔀️stream-mux-server/🟦️.ts";

import type { ActivationComponentSpec, ActivationVitePluginOptions } from "../🧬️options/🟦️.ts";
import type { BackboneServerRequest, BackboneServerResponse } from "../../🧱️backbone-vite-plugin/🟦️.ts";

/** 📥️ Filename owned by plugin store installation; inlined so the vite-plugin graph does not pull materialization. */
const EXTENSION_INSTALL_META = "📥️install.json";

type ServerInvocation = Parameters<Parameters<typeof receiveScriptProcessInvocation>[1]>[0];

/** 🖥️ The Vite dev-server surface the activation runtime reads. */
export type ActivationServer = {
  middlewares: { use: (handler: (req: BackboneServerRequest, res: BackboneServerResponse, next: () => void) => void) => void };
  httpServer?: (DevUpgradeServer & { listening: boolean; once: (event: "close" | "listening", listener: () => void) => unknown }) | null;
  ws?: { send: (message: { type: "full-reload" }) => void };
};

//#region 🔌️PluginActivationRuntime
/** 🔎️ Re-runs the staged-module freshness rule against the receipt the dev server just observed and
 * resolves to one `[stale]` line per component whose served bytes are behind — the live half of the serve-start
 * pass in `📜️script.ts`. A restage that lands while the server runs therefore retires its own warning
 * without a restart, and one that never lands keeps saying so. Asynchronous and bounded (the server keeps answering
 * while it walks); `signal` cancels a pass a newer receipt superseded. */
export async function reportActivationFreshness(receipt: ActivationReceipt, options: { readonly moduleRoot: string; readonly installRoot: string; readonly freshnessRoot?: string; readonly components: readonly ActivationComponentSpec[]; readonly signal?: AbortSignal }): Promise<readonly string[]> {
  const activatedRows = new Map(receipt.plugins.map((row) => [row.pluginId, row]));
  const facts = await mapBoundedV1(options.components, SOURCE_FRESHNESS_COMPONENT_CONCURRENCY, async (component): Promise<StagedModuleFacts> => {
    const moduleDirectory = join(options.moduleRoot, component.directoryName);
    const receiptRow = activatedRows.get(component.pluginId);
    const installedMeta = join(component.installDirectory ?? join(options.installRoot, component.directoryName), EXTENSION_INSTALL_META);
    let installedPackageHash: string | undefined;
    if (existsSync(installedMeta)) {
      try { installedPackageHash = JSON.parse(readFileSync(installedMeta, "utf8")).packageHash as string; } catch { installedPackageHash = undefined; }
    }
    const hashes = await resolveBootSourceContentHashes({
      sourceRoot: component.sourceRoot,
      moduleDirectory: options.freshnessRoot ? join(options.freshnessRoot, activationSourceFreshnessKey(component.pluginId)) : moduleDirectory,
      receiptSourceContentSha256: (receiptRow as { sourceContentSha256?: string } | undefined)?.sourceContentSha256,
      signal: options.signal,
    });
    return {
      pluginId: component.pluginId,
      role: component.role,
      activationTracked: true,
      stagedAtMs: stagedModuleMtime(moduleDirectory),
      newestSourcePath: hashes.newestSourcePath ? relative(REPO_ROOT, hashes.newestSourcePath).split(/[\\/]/).join("/") : undefined,
      sourceContentSha256: hashes.sourceContentSha256,
      stagedSourceContentSha256: hashes.stagedSourceContentSha256,
      receiptArtifactSha256: receiptRow?.artifactSha256,
      installedPackageHash,
    }
  }, options.signal);
  return stagedModuleReportLines(facts.map(stagedModuleVerdict), `repo run @semio-tech/framework-os-dev:activate-${receipt.variant}-react-${receipt.profile}`);
}

/** 📡️ Subscribes one dev server to activation receipts and lazy plugin materialization; the returned function releases every server-owned subscription. */
export function activateServer(server: ActivationServer, options: ActivationVitePluginOptions, publishStaleness: (lines: readonly string[]) => void): () => void {
  let dispose = (): void => {};
  const mux = devStreamMuxServer(server.httpServer);
  let previous: ActivationReceipt | undefined;
  const owned = new Map<string, string>();
  const identity = (row: ActivationReceipt["plugins"][number]): string => JSON.stringify([row.artifactSha256, row.sourceContentSha256, row.rebuiltAt]);
  const markOwned = (receipt: ActivationReceipt, id: string): void => { if (options.prefetchMissingComponents !== false) return; const row = receipt.plugins.find(item => item.pluginId === id); if (row) owned.set(id, identity(row)); };
  const send = (event: PluginSourceEvent): void => mux.publish(DEV_STREAM_ROUTES.pluginModules, "", event as unknown as StreamMuxJsonV1);
  let freshness: AbortController | null = null;
  const observer = observeActivationReceipts(options.receiptDirectory, (receipt) => {
    const apply = (): void => {
      freshness?.abort();
      const pass = (freshness = new AbortController());
      void reportActivationFreshness(receipt, { ...options, freshnessRoot: join(dirname(options.receiptDirectory), "🔖️"), signal: pass.signal }).then((lines) => {
        if (pass.signal.aborted) return;
        publishStaleness(lines);
        for (const line of lines) console.warn(line);
      }, (error: unknown) => {
        if (!pass.signal.aborted) console.warn(`[stale] freshness check unavailable: ${String(error)}`);
      });
      if (previous) {
        const delta = activationReceiptDeltaV1(previous.plugins.map(row => [row.pluginId, identity(row)]), receipt.plugins.map(row => [row.pluginId, identity(row)]), owned);
        if (delta.reload) server.ws?.send({ type: "full-reload" });
        for (const row of receipt.plugins) {
          if (delta.built.includes(row.pluginId)) send({ kind: "built", pluginId: row.pluginId, rebuiltAt: row.rebuiltAt });
          if (owned.get(row.pluginId) === identity(row)) owned.delete(row.pluginId);
        }
      }
      previous = receipt;
    };
    if (!server.httpServer?.listening) {
      previous = receipt;
      return;
    }
    if (previous === undefined) {
      previous = receipt;
      return;
    }
    apply();
  }, (error) => console.error("Activation receipt failed:", error));
  const unrouteWatch = mux.route(DEV_STREAM_ROUTES.pluginModules, {
    admit: (key) => key === "",
    snapshot: () => ({ kind: "snapshot", plugins: observer.snapshot().plugins.map(({ pluginId, rebuiltAt }) => ({ pluginId, rebuiltAt })) }),
    coalesce: (event) => String((event as { readonly pluginId?: StreamMuxJsonV1 }).pluginId ?? "snapshot"),
  });
  dispose = (): void => {
    freshness?.abort();
    observer.close();
    unrouteWatch();
  };
  server.httpServer?.once("close", dispose);

  const jobs = new Map<string, { readonly controller: AbortController; readonly promise: Promise<void>; readonly listeners: Set<(line: string) => void>; owners: number }>();
  let serverOwner: Promise<ServerInvocation> | undefined;
  let releaseServerOwner = (): void => {};
  /** 🪪️ Receives this process's one envelope for the server's whole lifetime as a declared service and lends every lazy build its own derived invocation and control beneath it. */
  const serverInvocation = (): Promise<ServerInvocation> => serverOwner ??= new Promise<ServerInvocation>((resolveOwner, rejectOwner) => {
    const leaveService = enterScriptProcessServiceV1();
    const closed = new Promise<void>((done) => { releaseServerOwner = done; });
    receiveScriptProcessInvocation(process.env, (original) => { resolveOwner(original); return closed; }).catch(rejectOwner).finally(leaveService);
  });
  const profile: "prototype" | "release" = /(?:^|\/)release(?:\/|$)/.test(options.moduleRoot.replaceAll("\\", "/")) ? "release" : "prototype";

  const publishOne = async (pluginId: string, signal: AbortSignal): Promise<void> => {
    const component = options.components.find((row) => row.pluginId === pluginId);
    if (!component) throw new Error(`Unknown plugin ${pluginId}`);
    if (options.instance) {
      const { stageServeInstanceComponentV1 } = await import("../../../♻️activation/🪪️instance/🟦️.ts");
      const sourceContentSha256 = await writeStagedSourceFreshness(activationSourceFreshnessDirectory(dirname(options.receiptDirectory), pluginId), component.sourceRoot, signal);
      await stageServeInstanceComponentV1(options.instance, { sourceModuleRoot: options.instance.sourceModuleRoot, pluginId, directoryName: component.directoryName, sourceContentSha256, signal, beforePublish: receipt => markOwned(receipt, pluginId) });
      return;
    }
    const moduleDirectory = join(options.moduleRoot, component.directoryName);
    if (!existsSync(join(moduleDirectory, MODULE_BRIDGE_FILE))) throw new Error(`Module still missing after materialize: ${pluginId}`);
    const sourceContentSha256 = await writeStagedSourceFreshness(activationSourceFreshnessDirectory(dirname(options.receiptDirectory), pluginId), component.sourceRoot, signal);
    const artifactSha256 = await activationComponentDigestV1(moduleDirectory, signal);
    const previous = existsSync(join(options.receiptDirectory, ACTIVATION_RECEIPT_FILE)) ? readActivationReceipt(options.receiptDirectory) : undefined;
    const completed = [
      ...(previous?.plugins.filter((row) => row.pluginId !== pluginId) ?? []).map((row) => ({ pluginId: row.pluginId, artifactSha256: row.artifactSha256, sourceContentSha256: (row as { sourceContentSha256?: string }).sourceContentSha256 })),
      { pluginId, artifactSha256, sourceContentSha256 },
    ];
    const variant = previous?.variant ?? process.env.SEMIO_PLUGIN ?? "s";
    const receiptProfile = previous?.profile ?? profile;
    const receipt = nextActivationReceipt(variant, receiptProfile, completed, previous);
    markOwned(receipt, pluginId);
    publishActivationReceipt(options.receiptDirectory, receipt);
  };

  const closureFor = (pluginId: string): readonly string[] => {
    const projection = readRequiredCatalogProjectionV1();
    const closure = runtimeComponentClosure(projection.entries, [{ id: pluginId, appScoped: true }]);
    if (!closure.length || closure.some((id) => !options.components.some((row) => row.pluginId === id && row.directoryName === projection.entries.find((entry) => entry.pluginId === id)?.directoryName))) throw new Error(`Incomplete activation closure for ${pluginId}`);
    return closure;
  };
  const prepared = (root: string, id: string): boolean => preparedComponentVerdict(stagedComponentFacts(root, id, options.replaySourceRoot), {}).kind === "prepared";
  const served = async (id: string): Promise<boolean> => {
    const component = options.components.find((row) => row.pluginId === id)!;
    if (!prepared(options.moduleRoot, id) || !existsSync(join(options.receiptDirectory, ACTIVATION_RECEIPT_FILE))) return false;
    const receipt = readActivationReceipt(options.receiptDirectory);
    if (options.instance && (receipt.variant !== options.instance.variant || receipt.profile !== options.instance.profile)) return false;
    const row = receipt.plugins.find((item) => item.pluginId === id);
    if (!row?.sourceContentSha256) return false;
    const freshnessDirectory = activationSourceFreshnessDirectory(dirname(options.receiptDirectory), id);
    if (readStagedSourceContentHash(freshnessDirectory) !== row.sourceContentSha256) return false;
    const hashes = await resolveBootSourceContentHashes({ sourceRoot: component.sourceRoot, moduleDirectory: freshnessDirectory, receiptSourceContentSha256: row.sourceContentSha256 });
    return hashes.sourceContentSha256 === row.sourceContentSha256 && await activationComponentDigestV1(join(options.moduleRoot, component.directoryName)) === row.artifactSha256;
  };
  const ready = async (pluginId: string): Promise<boolean> => (await Promise.all(closureFor(pluginId).map(served))).every(Boolean);

  const leaseMaterialization = (pluginId: string, line?: (text: string) => void): { readonly done: Promise<void>; release(): void } => {
    let job = jobs.get(pluginId);
    if (job === undefined) {
      const component = options.components.find((row) => row.pluginId === pluginId);
      if (!component) return { done: Promise.reject(new Error(`Unknown plugin ${pluginId}`)), release: () => undefined };
      const controller = new AbortController();
      const listeners = new Set<(text: string) => void>();
      const promise = (async () => {
        console.log(`[lazy-activate] build ${pluginId} through the build driver`);
        const { buildComponentClosureV1 } = await import("@semio-tech/framework-plugin/build/driver-stages");
        const {repositoryCargoNetworkV1}=await import("@semio-tech/repo-lib/cargo");
        const original=await serverInvocation();
        let failure:{readonly error:unknown}|undefined;
        const result=await withHandledScriptInvocationSignalV1(original,controller.signal,async child=>{
          try{
            const control=scriptCompilerAdmissionControlV1(child,"vite:lazy-activate:"+pluginId,0);
            const closure = closureFor(pluginId);
            const sourceRoot = options.instance?.sourceModuleRoot ?? options.moduleRoot;
            const missing = new Set(closure.filter((id) => !prepared(sourceRoot, id)));
            const servedRows = await Promise.all(closure.map(served));
            const publish = new Set(closure.filter((id, index) => missing.has(id) || !servedRows[index]));
            if (missing.size) await buildComponentClosureV1(REPO_ROOT,missing,{facet:"browser",invocation:child,control,network:repositoryCargoNetworkV1(child,REPO_ROOT),log:text=>{const trimmed=text.trim();if(trimmed)for(const listener of listeners)listener(trimmed.slice(0,STREAM_MUX_BOUNDS_V1.maxDetailLength));}});
            checkResourceLeaseControl(control);
            for (const id of closure) if (publish.has(id)) {
              if (!prepared(sourceRoot, id)) throw new Error(`Component still unprepared after materialize: ${id}`);
              await publishOne(id, control.signal);
            }
            checkResourceLeaseControl(control);
            if (options.prefetchMissingComponents !== false) {
              const rebuiltAt=readActivationReceipt(options.receiptDirectory).plugins.find((row)=>row.pluginId===pluginId)?.rebuiltAt??Date.now();
              send({kind:"built",pluginId,rebuiltAt});
            }
          }catch(error){
            if(controller.signal.aborted)throw error;
            failure={error};
          }
        });
        if(failure)throw failure.error;
        if(result.status==="cancelled"||controller.signal.aborted)throw new Error(`cancelled ${pluginId}`);
      })().finally(() => { jobs.delete(pluginId); });
      job = { controller, promise, listeners, owners: 0 };
      jobs.set(pluginId, job);
    }
    const held = job;
    held.owners += 1;
    if (line !== undefined) held.listeners.add(line);
    let released = false;
    return {
      done: held.promise,
      release: () => {
        if (released) return;
        released = true;
        held.owners -= 1;
        if (line !== undefined) held.listeners.delete(line);
        if (held.owners === 0 && jobs.get(pluginId) === held) held.controller.abort(new Error(`released ${pluginId}`));
      },
    };
  };

  const unrouteActivation = mux.route(DEV_STREAM_ROUTES.pluginActivation, {
    admit: (pluginId) => options.components.some((row) => row.pluginId === pluginId),
    run: async (pluginId: string, job: StreamMuxJobV1) => {
      const isReady = await ready(pluginId);
      job.signal.throwIfAborted();
      if (isReady) return;
      if (options.replaySourceRoot !== undefined) throw Error(`Replay component ${pluginId} is not ready`);
      await new Promise<void>((resolvePromise, reject) => {
        let lines = 0;
        const lease = leaseMaterialization(pluginId, (text) => job.progress((lines += 1), null, text));
        job.signal.addEventListener("abort", () => {
          lease.release();
          reject(job.signal.reason);
        }, { once: true });
        lease.done.then(
          () => {
            lease.release();
            resolvePromise();
          },
          (error: unknown) => {
            lease.release();
            reject(error);
          },
        );
      });
    },
  });

  const prefetch = (): void => {
    void (async () => {
      for (const row of [...options.components].sort((a, b) => (a.pluginId < b.pluginId ? -1 : 1))) {
        try {
          if (await ready(row.pluginId)) continue;
          const lease = leaseMaterialization(row.pluginId);
          try { await lease.done; } finally { lease.release(); }
        } catch (error) { console.warn(`[lazy-activate] prefetch ${row.pluginId}: ${String(error)}`); }
      }
    })();
  };
  if (options.replaySourceRoot === undefined && options.prefetchMissingComponents !== false) server.httpServer?.once("listening", prefetch);
  const priorDispose = dispose;
  dispose = (): void => {
    unrouteActivation();
    for (const job of jobs.values()) job.controller.abort(new Error("dev server closing"));
    jobs.clear();
    releaseServerOwner();
    priorDispose();
  };
  return () => dispose();
}
//#endregion 🔌️PluginActivationRuntime
