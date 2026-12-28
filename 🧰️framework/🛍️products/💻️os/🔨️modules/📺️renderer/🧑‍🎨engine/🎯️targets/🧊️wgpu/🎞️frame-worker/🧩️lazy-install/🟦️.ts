/** 🧩️ The lazy half of the frame Worker's plugin mounting.
 *
 * 🐛️ `mountPluginHandles` eager-mounts exactly the boot plan's plugins and nothing afterwards, and the
 * wasm renderer cannot fetch a module itself — so the browser wgpu shell's `install_plugin` had no
 * module source at all and every cross-plugin open in the browser was refused before it began, while
 * the native shell already re-read its runtime manifest on demand. This is that missing source: ONE
 * plugin, on request, through the SAME `loadPluginModule` + `pluginHandleForBridge` pair the eager
 * mount uses, so the handle the shell admits is one shape, not two.
 *
 * ⏱️ Progress is reported per phase rather than as a fraction: a module load is one fetch+instantiate
 * whose only honest milestones are `resolving` (the catalog row), `loading` (the module itself) and
 * its settlement. The shell's own `ShellPluginInstall` phase machine consumes exactly these.
 *
 * 🛑️ Cancellation settles the caller immediately and aborts its operation; a later request waits
 * for the prior owner to finish cleanup before starting.
 */

/** 🧩️ What one lazy install reports as it runs — see this module's header for why these and not a
 * fraction. `mounted`/`cancelled`/`failed` are terminal. */
export type LazyPluginInstallPhase = "resolving" | "loading" | "mounted" | "cancelled" | "failed";

/** 🚪️ The door the frame Worker installs on its global as `semioWgpuInstallPlugin` /
 * `semioWgpuCancelPluginInstall`, and the shape this module's own tests drive directly. */
export type LazyPluginInstallDoor = {
  /** 📦️ Mounts `pluginId` and answers its bridge handle. Rejects with `plugin-install.*` for every
   * refusal, so a caller never has to tell a missing catalog row from a failed fetch by message shape. */
  install(pluginId: string, explicit?: boolean): Promise<unknown>;
  /** 🛑️ Withdraws an in-flight request. Answers whether one was actually withdrawn. */
  cancel(pluginId: string): boolean;
  /** 🔍️ The plugin ids with a request outstanding right now, in request order. */
  pending(): readonly string[];
};

export type LazyPluginInstallOptions = {
  /** 🗂️ The module url for a catalog row, or `undefined` for a plugin the catalog does not carry. */
  readonly moduleUrl: (pluginId: string, explicit: boolean) => { readonly url: string; readonly hubAuthority?: string } | undefined;
  /** 📦️ Loads the module and returns the handle the shell admits — the Worker passes
   * `pluginHandleForBridge(await loadPluginModule(...))`, wrapped in its own suspension monitor. */
  readonly mount: (pluginId: string, source: { readonly url: string; readonly hubAuthority?: string }, signal: AbortSignal, explicit: boolean) => Promise<unknown>;
  /** 📣️ Phase sink. Faults inside it are swallowed: reporting progress must never fail an install. */
  readonly progress?: (pluginId: string, phase: LazyPluginInstallPhase) => void;
};

/** 🧹️ Retires the mounted owner before removing its identity from both worker registries. */
export async function retirePluginOwner<T extends { dispose(): Promise<void> }>(pluginId: string, mounted: Map<string, T>, deferred: Map<string, T>): Promise<void> {
  const owner = mounted.get(pluginId);
  if (!owner) throw new Error(`plugin-unload.unavailable: ${pluginId}`);
  await owner.dispose();
  if (mounted.get(pluginId) === owner) mounted.delete(pluginId);
  if (deferred.get(pluginId) === owner) deferred.delete(pluginId);
}

/** 🔁️ Publishes one admitted handle to the mounted and deferred owner ledgers. */
export function replacePluginOwner<T>(pluginId: string, owner: T, mounted: Map<string, T>, deferred: Map<string, T>, activator: { markAdmitted(pluginId: string): boolean } | undefined): T | undefined {
  const previous = mounted.get(pluginId);
  const candidate = activator?.markAdmitted(pluginId) ?? false;
  mounted.set(pluginId, owner);
  if (candidate) deferred.set(pluginId, owner);
  return previous;
}

/** 🛑️ One withdrawable arm of the race below. The definite-assignment assertion is the honest
 * spelling: a `Promise` executor runs synchronously, so `reject` IS bound before this returns. */
function createWithdrawal(pluginId: string): { readonly promise: Promise<never>; readonly withdraw: () => void } {
  let reject!: (error: Error) => void;
  const promise = new Promise<never>((_, rejectPromise) => {
    reject = rejectPromise;
  });
  return { promise, withdraw: () => reject(new Error(`plugin-install.cancelled: ${pluginId}`)) };
}

/** 🛂️ Publishes a prepared owner only while its operation still owns the request. */
export async function publishLazyPrepared<T, R>(prepare: Promise<{ publish(): T; dispose(): Promise<void> }>, signal: AbortSignal, publish: (owner: T) => R, check?: () => void): Promise<R> {
  const prepared = await prepare;
  try {
    signal.throwIfAborted();
    check?.();
    return publish(prepared.publish());
  } catch (error) {
    await prepared.dispose();
    throw error;
  }
}

/** 🧩️ Builds one door over injected catalog and operation-scoped mount seams. */
export function createLazyPluginInstallDoor(options: LazyPluginInstallOptions): LazyPluginInstallDoor {
  const inFlight = new Map<string, { readonly settled: Promise<unknown>; withdraw: (() => void) | null }>();
  const tails = new Map<string, Promise<void>>();
  const report = (pluginId: string, phase: LazyPluginInstallPhase): void => {
    try { options.progress?.(pluginId, phase); } catch {}
  };
  const install = (pluginId: string, explicit = true): Promise<unknown> => {
    const existing = inFlight.get(pluginId);
    if (existing?.withdraw) return existing.settled;
    report(pluginId, "resolving");
    const source = options.moduleUrl(pluginId, explicit);
    if (!source) {
      report(pluginId, "failed");
      return Promise.reject(new Error(`plugin-install.unknown-plugin: ${pluginId}`));
    }
    const controller = new AbortController();
    const withdrawal = createWithdrawal(pluginId);
    report(pluginId, "loading");
    const run = () => { controller.signal.throwIfAborted(); return options.mount(pluginId, source, controller.signal, explicit); };
    const previous = tails.get(pluginId);
    let mounted: Promise<unknown>;
    try { mounted = previous ? previous.then(run) : Promise.resolve(run()); }
    catch (error) { mounted = Promise.reject(error); }
    const tail = mounted.then(() => {}, () => {});
    tails.set(pluginId, tail);
    void tail.then(() => { if (tails.get(pluginId) === tail) tails.delete(pluginId); });
    const settled = Promise.race([mounted, withdrawal.promise]).then(
      handle => {
        if (inFlight.get(pluginId)?.settled === settled) { inFlight.delete(pluginId); report(pluginId, "mounted"); }
        return handle;
      },
      (error: unknown) => {
        if (inFlight.get(pluginId)?.settled === settled) { inFlight.delete(pluginId); report(pluginId, controller.signal.aborted ? "cancelled" : "failed"); }
        throw error instanceof Error ? error : new Error(`plugin-install.failed: ${pluginId}: ${String(error)}`);
      },
    );
    const withdraw = () => { controller.abort(); withdrawal.withdraw(); };
    inFlight.set(pluginId, { settled, withdraw });
    return settled;
  };
  return {
    install,
    cancel: (pluginId) => {
      const entry = inFlight.get(pluginId);
      if (!entry?.withdraw) return false;
      const withdraw = entry.withdraw;
      entry.withdraw = null;
      withdraw();
      return true;
    },
    pending: () => [...inFlight].filter(([, entry]) => entry.withdraw !== null).map(([id]) => id),
  };
}
