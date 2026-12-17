/** 🎟️ Staged ordinary file selection, typed operation, and folder replacement custody. */
import { SelectedFileOperationsV1 } from "./selected-file-operation-candidate";
import { startedTypedOperationV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏁️operation-settle/🟦️.ts";
import { makeEffectDispatchOne, type EffectDispatchOne, type EffectInvocationSink } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔩️plumbing/🚀️effect-dispatch/🟦️.ts";

type Entry<Plugin> = { readonly plugin: Plugin; readonly session: { readonly instanceId: number }; readonly persistence: { published(): Promise<void> } };
export type SelectedFileOwnerV1<Plugin, E extends Entry<Plugin>> = { readonly key: string; readonly entry: E; readonly current: () => boolean };
export type SelectedFileRegistryV1<Plugin, E extends Entry<Plugin>> = SelectedFileOperationsV1<Plugin, SelectedFileOwnerV1<Plugin, E>>;

/** 📥️ Registers only an actual selected-file dispatch and its authentic typed response. */
export function selectedFileDispatchV1<Plugin, E extends Entry<Plugin>>(registry: SelectedFileRegistryV1<Plugin, E>, entries: Map<string, E>, plugin: Plugin, instance: number, current: () => boolean, args: Parameters<typeof makeEffectDispatchOne>): EffectDispatchOne {
  return async (action, payload) => {
    const matches = [...entries].filter(([, entry]) => entry.plugin === plugin && entry.session.instanceId === instance);
    const owner = matches.length === 1 ? { key: matches[0]![0], entry: matches[0]![1], current } : undefined;
    const lease = owner === undefined ? undefined : registry.begin(plugin, instance, owner, () => current() && entries.get(owner.key) === owner.entry);
    if (owner !== undefined && lease === undefined) throw new Error("selected-file.operation-capacity");
    const apply: EffectInvocationSink = async (response, target) => {
      const started = startedTypedOperationV1(response.output);
      lease?.finish(started === undefined ? undefined : { operation: started.operation, generation: started.generationValue });
      await args[2](response, target);
    };
    try { await makeEffectDispatchOne(args[0], args[1], apply, args[3], args[4], args[5])(action, payload); }
    finally { lease?.finish(); }
  };
}

/** 💾️ Schedules persistence after an exact load commits, without delaying its effect owner. */
export function scheduleSelectedReplacementV1<Plugin, E extends Entry<Plugin>>(registry: SelectedFileRegistryV1<Plugin, E>, entries: Map<string, E>, plugin: Plugin, instance: number, operation: { operation: bigint; generation: bigint } | undefined, loaded: boolean, current: () => boolean, fail: (key: string, entry: E, error: unknown) => void): Promise<void> {
  if (!loaded || operation === undefined || !current()) return Promise.resolve();
  return registry.claim(plugin, instance, operation).then(async owner => {
    if (owner === undefined || !current() || !owner.current() || entries.get(owner.key) !== owner.entry) return;
    try { await owner.entry.persistence.published(); } catch (error) { fail(owner.key, owner.entry, error); }
  });
}
