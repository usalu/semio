interface PreparedPluginReplacement {
  readonly generationId: string;
  readonly generationSource?: "hub" | "store" | "local";
  readonly bridge: unknown;
  readonly dependencies?: readonly string[];
  dispose(): Promise<void>;
}

interface PluginReplacementPorts<Handle, Candidate extends PreparedPluginReplacement> {
  admit?(pluginId: string): void;
  bindCancellation?(cancel: () => void): void;
  protect?(pluginIds: readonly string[]): void;
  prepare(pluginId: string, signal: AbortSignal): Promise<Candidate>;
  publishBatch(ordered: readonly { id: string; replacement: Candidate }[], removals: readonly string[]): readonly Handle[];
  remove?(pluginId: string): Handle | undefined;
  deadline?(): AbortSignal;
  progress?(complete: number, total: number): void;
  replace(pluginId: string, handle: Handle): Handle | undefined;
  dispose(handle: Handle): Promise<void>;
  reserveRetirement?(): DetachedPluginRetirement;
  release(): void;
  report(error: unknown): void;
}

/** 🔐️ Reserves selected and required owners without allowing an in-flight retirement to enter the reload closure. */
export function reservePluginReloadOwners<Handle>(
  ids: readonly string[], owned: Set<string>, busy: Set<string>,
  captured: ReadonlyMap<string, Handle>, current: ReadonlyMap<string, Handle>,
  dependencies: (handle: Handle) => readonly string[],
): void {
  const pending = new Set(ids);
  for (const id of pending) {
    if (owned.has(id)) continue;
    const owner = current.get(id);
    if (busy.has(id) || owner !== captured.get(id)) throw new Error(`plugin-reload.owner-changed: ${id}`);
    if (owned.size >= 4096) throw new Error("plugin-reload.closure-too-large");
    owned.add(id);
    busy.add(id);
    if (owner !== undefined) for (const dependency of dependencies(owner)) pending.add(dependency);
  }
}

/** 🛡️ Keeps retained and outside residents and their selected prerequisite closure. */
export function planScopedRetirementSelection(selected: readonly string[], retained: readonly string[], graph: readonly (readonly [string, readonly string[]])[], outsideResidents: readonly string[]): readonly string[] {
  const edges = new Map(graph), protectedIds = new Set<string>();
  const pending = [...retained, ...outsideResidents];
  while (pending.length) {
    const id = pending.pop()!;
    if (protectedIds.has(id)) continue;
    protectedIds.add(id);
    pending.push(...(edges.get(id) ?? []));
  }
  return selected.filter(id => !protectedIds.has(id));
}

/** 🛑️ Atomically withdraws exact resident owners and suppresses trusted absent participants. */
export function retirePluginSelection<Handle extends { dispose(): Promise<void> }>(
  ids: readonly string[], absent: readonly string[], ports: {
    owner(id: string): Handle | undefined;
    known(id: string): boolean;
    pending(id: string): boolean;
    check(id: string, owner: Handle): void;
    reserve(): DetachedPluginRetirement;
    publish(owners: readonly Handle[]): void;
    withdraw(id: string, owner: Handle): void;
    suppress(id: string, owner: Handle | undefined): void;
  },
): string[] {
  const selected = [...ids, ...absent];
  if (!selected.length || selected.length > 4096 || new Set(selected).size !== selected.length || selected.some(id => typeof id !== "string" || !id || id.length > 256)) throw new Error("plugin-unload.invalid-selection");
  const owners = ids.map(id => {
    if (ports.pending(id)) throw new Error(`plugin-unload.installing: ${id}`);
    const owner = ports.owner(id);
    if (!owner) throw new Error(`plugin-unload.unavailable: ${id}`);
    ports.check(id, owner);
    return owner;
  });
  for (const id of absent) {
    if (ports.pending(id)) throw new Error(`plugin-unload.installing: ${id}`);
    if (ports.owner(id) || !ports.known(id)) throw new Error(`plugin-unload.unavailable: ${id}`);
  }
  const reservations: DetachedPluginRetirement[] = [];
  try {
    for (const _ of owners) reservations.push(ports.reserve());
    if (owners.length) ports.publish(owners);
  } catch (error) {
    for (const reservation of reservations) reservation.release();
    throw error;
  }
  for (let index = 0; index < ids.length; index++) ports.withdraw(ids[index]!, owners[index]!);
  for (let index = 0; index < selected.length; index++) ports.suppress(selected[index]!, owners[index]);
  for (let index = 0; index < owners.length; index++) reservations[index]!.retire(() => owners[index]!.dispose());
  return selected;
}

/** 🧰️ Stages every candidate before exposing bridges for shell admission and a synchronous group commit. */
export async function stagePluginReplacements<Handle, Candidate extends PreparedPluginReplacement>(
  ids: readonly string[],
  ports: PluginReplacementPorts<Handle, Candidate>,
  signal: AbortSignal,
  resident: ReadonlySet<string> = new Set(),
  delta?: { readonly removals: readonly string[]; readonly allowPartial?: boolean; readonly allowFailures?: boolean; readonly allowFailure?: (id: string, error: unknown) => boolean },
) {
  const pending: { id: string; replacement: Candidate; retirement: DetachedPluginRetirement | undefined }[] = [];
  const dispose = (retirement: DetachedPluginRetirement | undefined, close: () => Promise<void>) => {
    if (retirement) retirement.retire(close);
    else void close().catch(ports.report);
  };
  const removals = delta?.removals ?? [];
  const failures: { id: string; error: string }[] = [];
  const removalRetirements = new Map<string, DetachedPluginRetirement | undefined>();
  let settled = false;
  let hubGeneration: string | undefined;
  const cancel = (): void => {
    if (settled) return;
    settled = true;
    ports.release();
    for (const { replacement, retirement } of pending) dispose(retirement, () => replacement.dispose());
    for (const retirement of removalRetirements.values()) retirement?.release();
  };
  ports.bindCancellation?.(cancel);
  try {
    const queue = [...ids].sort();
    const queued = new Set(queue);
    if ((!queue.length && !removals.length) || queued.size !== queue.length || queue.length + removals.length > 4096 || new Set(removals).size !== removals.length || removals.some(id => !id || queued.has(id)) || (removals.length && !ports.remove)) throw new Error("plugin-reload.invalid-selection");
    for (const id of removals) removalRetirements.set(id, ports.reserveRetirement?.());
    ports.protect?.([...queue, ...removals]);
    ports.progress?.(0, queue.length);
    for (let index = 0; index < queue.length; index++) {
      const id = queue[index]!;
      const candidateSignal = ports.deadline ? AbortSignal.any([signal, ports.deadline()]) : signal;
      candidateSignal.throwIfAborted();
      try { ports.admit?.(id); }
      catch (error) {
        if (!delta?.allowFailures || signal.aborted || delta.allowFailure && !delta.allowFailure(id, error)) throw error;
        failures.push({ id, error: error instanceof Error ? error.message : String(error) });
        ports.progress?.(index + 1, queue.length);
        continue;
      }
      const retirement = ports.reserveRetirement?.();
      let preparation: Promise<Candidate>;
      try { preparation = ports.prepare(id, candidateSignal); }
      catch (error) {
        retirement?.release();
        if (!delta?.allowFailures || signal.aborted || delta.allowFailure && !delta.allowFailure(id, error)) throw error;
        failures.push({ id, error: error instanceof Error ? error.message : String(error) });
        ports.progress?.(index + 1, queue.length);
        continue;
      }
      let onAbort: (() => void) | undefined;
      const stopped = new Promise<never>((_, reject) => {
        onAbort = () => reject(candidateSignal.reason);
        candidateSignal.addEventListener("abort", onAbort, { once: true });
        if (candidateSignal.aborted) onAbort();
      });
      let replacement: Candidate;
      try {
        replacement = await Promise.race([preparation, stopped]);
      } catch (error) {
        void preparation.then(late => dispose(retirement, () => late.dispose()), () => retirement?.release());
        if (!delta?.allowFailures || signal.aborted || delta.allowFailure && !delta.allowFailure(id, error)) throw error;
        failures.push({ id, error: error instanceof Error ? error.message : String(error) });
        ports.progress?.(index + 1, queue.length);
        continue;
      } finally {
        if (onAbort) candidateSignal.removeEventListener("abort", onAbort);
      }
      pending.push({ id, replacement, retirement });
      if ((replacement.generationSource ?? "hub") === "hub") {
        if (hubGeneration !== undefined && replacement.generationId !== hubGeneration) throw new Error("plugin-reload.hub-generation-changed");
        hubGeneration = replacement.generationId;
      }
      const dependencies = replacement.dependencies ?? [];
      ports.protect?.(dependencies);
      for (const dependency of [...dependencies].sort()) {
        if (resident.has(dependency) || queued.has(dependency)) continue;
        if (queue.length >= 4096) throw new Error("plugin-reload.closure-too-large");
        queued.add(dependency);
        queue.push(dependency);
      }
      ports.progress?.(pending.length, queue.length);
    }
    signal.throwIfAborted();
  } catch (error) {
    cancel();
    throw error;
  }
  return {
    ids: pending.map(({ id }) => id),
    generations: pending.map(({ replacement }) => replacement.generationId),
    sources: pending.map(({ replacement }) => replacement.generationSource ?? "hub"),
    bridges: pending.map(({ replacement }) => replacement.bridge),
    removals,
    failures,
    cancel,
    commit(order: readonly string[] = pending.map(({ id }) => id), removed: readonly string[] = removals): void {
      signal.throwIfAborted();
      if (settled) throw new Error("plugin-reload.replacement-settled");
      const replacements = new Map(pending.map(item => [item.id, item]));
      if ((!delta?.allowPartial && (order.length !== pending.length || removed.length !== removals.length)) || (!order.length && !removed.length) || new Set(order).size !== order.length || new Set(removed).size !== removed.length || order.some(id => !replacements.has(id)) || removed.some(id => !removalRetirements.has(id))) throw new Error("plugin-reload.invalid-publication-order");
      const ordered = order.map(id => replacements.get(id)!);
      if (delta?.allowPartial) {
        const selected = new Set(order);
        for (const { replacement } of ordered) for (const dependency of replacement.dependencies ?? []) {
          if (!resident.has(dependency) && !selected.has(dependency)) throw new Error(`plugin-reload.incomplete-subset: ${dependency}`);
        }
      }
      let handles: readonly Handle[];
      try { handles = ports.publishBatch(ordered, removed); }
      catch (error) { cancel(); throw error; }
      const predecessors: { handle: Handle; retirement: DetachedPluginRetirement | undefined }[] = [];
      for (let index = 0; index < ordered.length; index++) {
        const { id, retirement } = ordered[index]!;
        const previous = ports.replace(id, handles[index]!);
        if (previous !== undefined) predecessors.push({ handle: previous, retirement });
        else retirement?.release();
      }
      for (const id of removed) {
        const previous = ports.remove!(id);
        const retirement = removalRetirements.get(id);
        if (previous !== undefined) predecessors.push({ handle: previous, retirement });
        else retirement?.release();
      }
      const chosen = new Set(order), withdrawn = new Set(removed);
      for (const { id, replacement, retirement } of pending) if (!chosen.has(id)) dispose(retirement, () => replacement.dispose());
      for (const [id, retirement] of removalRetirements) if (!withdrawn.has(id)) retirement?.release();
      settled = true;
      ports.release();
      for (const { handle, retirement } of predecessors) dispose(retirement, () => ports.dispose(handle));
    },
  };
}
import type { DetachedPluginRetirement } from "../../../🧱️elements/🔌️PluginRuntime/🪢️handle-scope/detached-retirement.ts";

