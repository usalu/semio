/** 🛑️ Keeps explicit plugin retirement intent for the lifetime of one frame Worker. */
export class ManualPluginSuppression {
  private readonly suppressed = new Set<string>();
  private readonly hubSuppressed = new Map<string, Set<string>>();

  retiredFromHub(authority: string, pluginId: string): void {
    if (!/^[a-f0-9]{32}$/u.test(authority)) throw new Error("plugin-suppression.invalid-authority");
    const ids = this.hubSuppressed.get(authority) ?? new Set<string>();
    ids.add(pluginId);
    this.hubSuppressed.set(authority, ids);
  }
  suppressedFromHub(authority: string | null | undefined, pluginId: string): boolean { return authority != null && this.hubSuppressed.get(authority)?.has(pluginId) === true; }
  committedFromHub(authority: string, pluginId: string): void { const ids = this.hubSuppressed.get(authority); ids?.delete(pluginId); if (ids?.size === 0) this.hubSuppressed.delete(authority); }

  retired(pluginId: string): void { this.suppressed.add(pluginId); }
  contains(pluginId: string): boolean { return this.suppressed.has(pluginId); }
  allows(pluginId: string, explicit: boolean): boolean { return explicit || !this.suppressed.has(pluginId); }
  requireSelected(pluginId: string, selected: ReadonlySet<string>): void { if (this.suppressed.has(pluginId) && !selected.has(pluginId)) throw new Error(`plugin-install.suppressed-prerequisite: ${pluginId}`); }
  committed(pluginId: string, explicit: boolean): void { if (explicit) this.suppressed.delete(pluginId); }
}

type PreparedOwner<T> = Readonly<{ handle: T; publish(): T; dispose(): Promise<void> }>;
type PendingOwner<T> = { prepared: PreparedOwner<T>; signal: AbortSignal; commit: (owner: T) => void; bridge: unknown; abort: () => void };

/** 🔗️ Prepares a candidate only after each required owner is ready. */
export async function prepareWithRequiredOwners<T, D>(preparation: Promise<PreparedOwner<T>>, signal: AbortSignal, dependencies: (owner: T) => readonly D[], ensure: (dependency: D, signal: AbortSignal) => Promise<void>): Promise<PreparedOwner<T>> {
  const prepared = await preparation;
  try {
    signal.throwIfAborted();
    for (const dependency of dependencies(prepared.handle)) { signal.throwIfAborted(); await ensure(dependency, signal); }
    signal.throwIfAborted();
    return prepared;
  } catch (error) { await prepared.dispose(); throw error; }
}

/** 🪢️ Holds a suppressed explicit install until the shell admits its bridge. */
export class SuppressedPluginInstalls<T> {
  private readonly pending = new Map<string, PendingOwner<T>>();
  private readonly issued = new WeakSet<object>();
  private readonly report: (error: unknown) => void;
  constructor(report: (error: unknown) => void) { this.report = report; }
  has(pluginId: string): boolean { return this.pending.has(pluginId); }
  owns(bridge: unknown): boolean { return typeof bridge === "object" && bridge !== null && this.issued.has(bridge); }
  busy(): boolean { return this.pending.size !== 0; }
  withdraw(pluginId: string): boolean {
    const held = this.pending.get(pluginId);
    return held ? (this.settle(pluginId, held.bridge, false), true) : false;
  }
  async stage<R>(pluginId: string, preparation: Promise<PreparedOwner<T>>, signal: AbortSignal, bridge: (owner: T) => R, commit: (owner: T) => void): Promise<R> {
    const prepared = await preparation;
    try {
      signal.throwIfAborted();
      if (this.pending.has(pluginId)) throw new Error(`plugin-install.pending: ${pluginId}`);
      const handle = bridge(prepared.handle);
      if (typeof handle !== "object" || handle === null) throw new Error("plugin-install.invalid-bridge");
      this.issued.add(handle);
      const held: PendingOwner<T> = { prepared, signal, commit, bridge: handle, abort: () => {
        if (this.pending.get(pluginId) !== held) return;
        this.pending.delete(pluginId);
        void prepared.dispose().catch(this.report);
      } };
      this.pending.set(pluginId, held);
      signal.addEventListener("abort", held.abort, { once: true });
      return handle;
    } catch (error) { await prepared.dispose(); throw error; }
  }
  settle(pluginId: string, bridge: unknown, accept: boolean): boolean {
    const held = this.pending.get(pluginId);
    if (!held || held.bridge !== bridge) return false;
    this.pending.delete(pluginId);
    held.signal.removeEventListener("abort", held.abort);
    if (!accept || held.signal.aborted) { void held.prepared.dispose().catch(this.report); return false; }
    try { held.commit(held.prepared.publish()); return true; }
    catch (error) { void held.prepared.dispose().catch(this.report); throw error; }
  }
}
