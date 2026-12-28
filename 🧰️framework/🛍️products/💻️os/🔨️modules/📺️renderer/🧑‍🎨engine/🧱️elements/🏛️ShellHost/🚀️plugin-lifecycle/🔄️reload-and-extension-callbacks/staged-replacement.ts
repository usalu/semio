import type { PluginModuleAcquired, PluginSource } from "@semio-tech/framework";
import { preparePluginModuleResilient } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import type { PluginWasmHandle } from "../../../🔌️PluginRuntime/🟦️.tsx";
import { capturePreparedPluginModuleBatchV1, type PreparedPluginModule } from "../../../🔌️PluginRuntime/🧩️module-loader/🟦️.ts";

/** 📦️ A prepared replacement owns its handle until publication or disposal. */
export interface StagedPluginReplacementV1 {
  readonly acquired: PluginModuleAcquired;
  readonly handle: PluginWasmHandle;
  dispose(): Promise<void>;
}

type StagedOwnerV1 = { prepared: PreparedPluginModule; isStaged(): boolean; markPublished(): void };
const stagedOwners = new WeakMap<StagedPluginReplacementV1, StagedOwnerV1>();

/** 🔁️ Claims the exact current activation predecessors for staged candidates. */
export function captureStagedPluginReplacementBatchV1(stages: readonly StagedPluginReplacementV1[], predecessors: readonly (PluginWasmHandle | undefined)[]): { publish(): void } {
  const owners = stages.map(stage => {
    const owner = stagedOwners.get(stage);
    if (!owner || !owner.isStaged()) throw new Error("plugin-replacement.not-staged");
    return owner;
  });
  const batch = capturePreparedPluginModuleBatchV1(owners.map(owner => owner.prepared), predecessors);
  return {
    publish() {
      if (owners.some(owner => !owner.isStaged())) throw new Error("plugin-replacement.not-staged");
      batch.publish();
      for (const owner of owners) owner.markPublished();
    },
  };
}

/** 🧩️ Acquires and prepares a replacement without publishing it. */
export async function stagePluginReplacementV1(source: Pick<PluginSource, "acquireModule">, pluginId: string, rebuiltAt: number | undefined, signal: AbortSignal, expectedModuleUrl?: string): Promise<StagedPluginReplacementV1> {
  const acquired = await source.acquireModule(pluginId, rebuiltAt, { signal, ...(expectedModuleUrl === undefined ? {} : { expectedModuleUrl }) });
  signal.throwIfAborted();
  const prepared = await preparePluginModuleResilient(pluginId, acquired.moduleUrl, signal);
  if (signal.aborted) {
    if (prepared) void prepared.handle.dispose().catch(error => console.warn(`hot-swap ${pluginId} candidate cleanup failed`, error));
    signal.throwIfAborted();
  }
  if (!prepared) throw new Error(`program ${pluginId} failed to reload`);
  let phase: "staged" | "published" | "disposed" = "staged";
  let disposal: Promise<void> | undefined;
  const stage: StagedPluginReplacementV1 = {
    acquired,
    handle: prepared.handle,
    dispose() {
      if (disposal) return disposal;
      if (phase !== "staged") return Promise.resolve();
      phase = "disposed";
      disposal = prepared.handle.dispose();
      return disposal;
    },
  };
  stagedOwners.set(stage, { prepared, isStaged: () => phase === "staged", markPublished: () => { phase = "published"; } });
  return stage;
}
