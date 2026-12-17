import type { WorldInstanceRecord } from "../🔭️scene-schema/🟦️.ts";

/** 🎯️ The visible, distinct targets in authored instance order. */
export function gridTargets(instances: readonly WorldInstanceRecord[], granularity: string) {
  const seen = new Set<string>();
  return instances.flatMap((instance) => {
    const id = instance.interactionId || instance.id;
    const kind = instance.interactionGranularityId || granularity;
    const key = JSON.stringify([kind, id]);
    if (!id || instance.disabled || instance.provisional || seen.has(key)) return [];
    seen.add(key);
    return [{ id, granularity: kind, label: instance.label || id }];
  });
}

/** ⌨️ Moves the focus cursor within the authored list. */
export function gridKeyIndex(index: number, count: number, key: string): number | null {
  if (count === 0) return null;
  const current = Math.max(0, Math.min(index, count - 1));
  switch (key) {
    case "Home": return 0;
    case "End": return count - 1;
    case "ArrowLeft": case "ArrowUp": return Math.max(0, current - 1);
    case "ArrowRight": case "ArrowDown": return Math.min(count - 1, current + 1);
    default: return null;
  }
}
