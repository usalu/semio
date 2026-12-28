export type GroupStepOutcomeV1 = "loaded" | "already-loaded" | "failed-after-commit" | "in-flight" | "missing-registry" | "failed" | "refused" | "cancelled";
export type GroupStepsResultV1 = Readonly<{ completed: number; total: number; outcome: "complete" | "failed" | "refused" | "cancelled"; pluginId?: string; blocked?: readonly string[] }>;

/** 🚦️ Runs ordered group operations, confirming an in-flight operation by retrying after its owner releases. */
export async function runGroupSteps(ids: readonly string[], run: (id: string, signal: AbortSignal) => Promise<GroupStepOutcomeV1>, wait: (id: string, signal: AbortSignal) => Promise<void>, signal: AbortSignal, progress: (completed: number, total: number) => void, prerequisites?: ReadonlyMap<string, readonly string[]>): Promise<GroupStepsResultV1> {
  let completed = 0;
  const total = ids.length;
  const blocked = new Set<string>();
  const remaining = new Set(ids);
  const waiting = new Map<string, Promise<{ pluginId: string; failed: boolean }>>();
  let fault: { outcome: "failed" | "refused"; pluginId: string } | undefined;
  const result = (outcome: GroupStepsResultV1["outcome"], pluginId?: string): GroupStepsResultV1 => ({
    completed, total, outcome,
    ...(pluginId === undefined ? {} : { pluginId }),
    ...(blocked.size === 0 ? {} : { blocked: [...blocked].sort() }),
  });
  const refuse = (pluginId: string, outcome: "failed" | "refused"): void => {
    blocked.add(pluginId);
    if (!fault || (fault.outcome === "refused" && outcome === "failed")) fault = { outcome, pluginId };
  };
  while (remaining.size) {
    if (signal.aborted) return result("cancelled", remaining.values().next().value);
    const pluginId = [...remaining].find(id => !waiting.has(id) && !prerequisites?.get(id)?.some(requirement => remaining.has(requirement)));
    if (pluginId === undefined) {
      if (!waiting.size) return result("failed", remaining.values().next().value);
      const released = await Promise.race(waiting.values());
      waiting.delete(released.pluginId);
      if (signal.aborted) return result("cancelled", released.pluginId);
      if (released.failed) {
        remaining.delete(released.pluginId);
        refuse(released.pluginId, "failed");
      }
      continue;
    }
    if (prerequisites?.get(pluginId)?.some(id => blocked.has(id))) {
      remaining.delete(pluginId);
      blocked.add(pluginId);
      continue;
    }
    let outcome: GroupStepOutcomeV1;
    try {
      outcome = await run(pluginId, signal);
    } catch {
      outcome = "failed";
    }
    if (outcome === "in-flight") {
      if (signal.aborted) return result("cancelled", pluginId);
      const release = Promise.resolve().then(() => wait(pluginId, signal)).then(
        () => ({ pluginId, failed: false }),
        () => ({ pluginId, failed: true }),
      );
      waiting.set(pluginId, release);
      continue;
    }
    remaining.delete(pluginId);
    if (outcome === "loaded" || outcome === "already-loaded" || outcome === "failed-after-commit") progress(++completed, total);
    if (outcome === "failed-after-commit") {
      if (signal.aborted) return result("failed", pluginId);
      if (fault?.outcome !== "failed") fault = { outcome: "failed", pluginId };
      continue;
    }
    if (signal.aborted || outcome === "cancelled") return result("cancelled", pluginId);
    if (outcome === "loaded" || outcome === "already-loaded") continue;
    refuse(pluginId, outcome === "refused" ? "refused" : "failed");
  }
  return result(signal.aborted ? "cancelled" : fault?.outcome ?? "complete", fault?.pluginId);
}
