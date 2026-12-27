export type GroupStepOutcomeV1 = "loaded" | "already-loaded" | "in-flight" | "missing-registry" | "failed" | "refused" | "cancelled";
export type GroupStepsResultV1 = Readonly<{ completed: number; total: number; outcome: "complete" | "failed" | "refused" | "cancelled"; pluginId?: string }>;

/** 🚦️ Runs ordered group operations, confirming an in-flight operation by retrying after its owner releases. */
export async function runGroupSteps(ids: readonly string[], run: (id: string, signal: AbortSignal) => Promise<GroupStepOutcomeV1>, wait: (id: string, signal: AbortSignal) => Promise<void>, signal: AbortSignal, progress: (completed: number, total: number) => void): Promise<GroupStepsResultV1> {
  let completed = 0;
  const total = ids.length;
  for (const pluginId of ids) {
    try {
      for (;;) {
        signal.throwIfAborted();
        const outcome = await run(pluginId, signal);
        signal.throwIfAborted();
        if (outcome === "in-flight") { await wait(pluginId, signal); continue; }
        if (outcome === "cancelled" || outcome === "refused") return { completed, total, outcome, pluginId };
        if (outcome !== "loaded" && outcome !== "already-loaded") return { completed, total, outcome: "failed", pluginId };
        progress(++completed, total);
        break;
      }
    } catch {
      return { completed, total, outcome: signal.aborted ? "cancelled" : "failed", pluginId };
    }
  }
  return { completed, total, outcome: signal.aborted ? "cancelled" : "complete" };
}
