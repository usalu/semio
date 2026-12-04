export type TimelineSample = { name: string; startTime: number; detail?: { pluginId?: unknown; instanceId?: unknown; surfaceId?: unknown } | null };

/** 🪪️ Selects the last installed PDF page owner before the replacement begins. */
export function predecessorPageInstance(samples: readonly TimelineSample[]): number | undefined {
  return samples.filter(sample => sample.name === "semio.hop.patch.install" && Number.isSafeInteger(sample.detail?.instanceId) && sample.detail?.surfaceId === `${sample.detail?.instanceId}:pdf.page`).at(-1)?.detail?.instanceId as number | undefined;
}

/** 🏁️ Requires the exact predecessor's completed lifecycle after the replacement checkpoint. */
export function retiredPredecessor(samples: readonly TimelineSample[], instanceId: number, after: number): { started: TimelineSample; completed: TimelineSample } | undefined {
  const matches = (sample: TimelineSample) => sample.startTime >= after && sample.detail?.pluginId === "stdio-pdf" && sample.detail.instanceId === instanceId;
  const started = samples.find(sample => sample.name === "semio.session.predecessor.retiring" && matches(sample));
  if (!started) return undefined;
  const completed = samples.find(sample => sample.name === "semio.instance.lifecycle.retired" && matches(sample) && sample.startTime >= started.startTime);
  return completed ? { started, completed } : undefined;
}
