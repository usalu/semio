interface PreparedPluginReplacement<Handle, Bridge> {
  readonly generationId: string;
  readonly bridge: Bridge;
  readonly dependencies?: readonly string[];
  publish(): Handle;
  dispose(): Promise<void>;
}

interface PluginReplacementPorts<Handle, Bridge> {
  prepare(pluginId: string): Promise<PreparedPluginReplacement<Handle, Bridge>>;
  replace(pluginId: string, handle: Handle): Handle | undefined;
  dispose(handle: Handle): Promise<void>;
  release(): void;
  report(error: unknown): void;
}

/** 🧰️ Stages every candidate before exposing bridges for shell admission and a synchronous group commit. */
export async function stagePluginReplacements<Handle, Bridge>(
  ids: readonly string[],
  ports: PluginReplacementPorts<Handle, Bridge>,
  signal: AbortSignal,
  resident: ReadonlySet<string> = new Set(),
) {
  const pending: { id: string; replacement: PreparedPluginReplacement<Handle, Bridge> }[] = [];
  let settled = false;
  const cancel = (): void => {
    if (settled) return;
    settled = true;
    ports.release();
    for (const { replacement } of pending) void replacement.dispose().catch(ports.report);
  };
  try {
    const queue = [...ids].sort();
    const queued = new Set(queue);
    if (!queue.length || queued.size !== queue.length || queue.length > 4096) throw new Error("plugin-reload.invalid-selection");
    for (let index = 0; index < queue.length; index++) {
      const id = queue[index]!;
      signal.throwIfAborted();
      const preparation = ports.prepare(id);
      let onAbort: (() => void) | undefined;
      const stopped = new Promise<never>((_, reject) => {
        onAbort = () => reject(signal.reason);
        signal.addEventListener("abort", onAbort, { once: true });
      });
      let replacement: PreparedPluginReplacement<Handle, Bridge>;
      try {
        replacement = await Promise.race([preparation, stopped]);
      } catch (error) {
        void preparation.then(late => late.dispose().catch(ports.report), () => {});
        throw error;
      } finally {
        if (onAbort) signal.removeEventListener("abort", onAbort);
      }
      pending.push({ id, replacement });
      if (replacement.generationId !== pending[0]!.replacement.generationId) {
        throw new Error("plugin-reload.hub-generation-changed");
      }
      for (const dependency of [...(replacement.dependencies ?? [])].sort()) {
        if (resident.has(dependency) || queued.has(dependency)) continue;
        if (queue.length >= 4096) throw new Error("plugin-reload.closure-too-large");
        queued.add(dependency);
        queue.push(dependency);
      }
    }
    signal.throwIfAborted();
  } catch (error) {
    cancel();
    throw error;
  }
  return {
    ids: pending.map(({ id }) => id),
    generations: pending.map(({ replacement }) => replacement.generationId),
    bridges: pending.map(({ replacement }) => replacement.bridge),
    cancel,
    commit(order: readonly string[] = pending.map(({ id }) => id)): void {
      signal.throwIfAborted();
      if (settled) throw new Error("plugin-reload.replacement-settled");
      const replacements = new Map(pending.map(item => [item.id, item.replacement]));
      if (order.length !== pending.length || new Set(order).size !== pending.length || order.some(id => !replacements.has(id))) throw new Error("plugin-reload.invalid-publication-order");
      const predecessors: Handle[] = [];
      for (const id of order) {
        const replacement = replacements.get(id)!;
        const previous = ports.replace(id, replacement.publish());
        if (previous !== undefined) predecessors.push(previous);
      }
      settled = true;
      ports.release();
      for (const previous of predecessors) void ports.dispose(previous).catch(ports.report);
    },
  };
}
