import budgets from "./🎛️budgets.json";
export type ScenarioBudgetsV1 = Readonly<typeof budgets>;
export const scenarioBudgetsV1: ScenarioBudgetsV1 = Object.freeze({ ...budgets, droppableFrameKinds: Object.freeze([...budgets.droppableFrameKinds]) as unknown as typeof budgets.droppableFrameKinds });

/** ⏱️ Bounds retained frames by dropping noise kinds oldest first before any convergence-relevant frame; the schema declares the kinds. */
export function retainFramesV1<T extends Record<string, unknown>>(frames: readonly T[], maximum = budgets.maximumFrames, keep = budgets.keptFrames, droppable: readonly string[] = budgets.droppableFrameKinds): T[] {
  if (frames.length <= maximum) return [...frames];
  const result = [...frames];
  for (let index = 0; index < result.length && result.length > keep; ) {
    if (droppable.includes(Object.keys(result[index]!)[0]!)) result.splice(index, 1); else index++;
  }
  return result.length > maximum ? result.slice(result.length - keep) : result;
}
