/** 🧭️ Models one scoped navigation command against the currently indexed hit order. */
export function findStep({currentScope, intentScope, currentEpoch, intentEpoch, count, active, complete, forward}) {
  if (currentScope !== intentScope || currentEpoch !== intentEpoch) return {state: "retired", index: null};
  const known = active !== null && active < count ? active : null;
  const next = forward ? (known ?? -1) + 1 : (known ?? 0) - 1;
  if (next >= 0 && next < count) return {state: "selected", index: next};
  if (!complete) return {state: "waiting", index: null};
  if (!count) return {state: "empty", index: null};
  return {state: "selected", index: forward ? 0 : count - 1};
}
