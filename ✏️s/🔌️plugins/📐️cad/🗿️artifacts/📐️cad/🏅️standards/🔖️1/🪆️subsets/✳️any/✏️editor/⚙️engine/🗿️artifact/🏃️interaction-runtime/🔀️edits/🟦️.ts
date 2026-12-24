/** 🔀️ The commits whose result only an exact kernel can build (booleans, split, trim): their admitted parameters under the kernel's operand names. */
import { Model } from "@semio-tech/s-spatial-kernel-ts/geometry/model";
import { EMPTY_MODEL_DIFF, type ModelDiff, type SpatialKernel } from "@semio-tech/s-spatial-kernel-ts/spatial";
import { admitCommitParams } from "../🎚️commit-params/🟦️.ts";

const KERNEL_EDITS = {
  "solid.union": { command: "solid.booleanUnion", operands: { targets: "targets" } },
  "solid.intersection": { command: "solid.booleanIntersection", operands: { first: "firstSet", second: "secondSet" } },
  "solid.difference": { command: "solid.booleanDifference", operands: { base: "baseObjects", cutters: "cutterObjects" } },
  "edit.split": { command: "edit.split", operands: { targets: "splitObjects", cutters: "cutters" } },
  "edit.trim": { command: "edit.trim", operands: { targets: "trimmedObjects", cutters: "cutters" } },
} as const;

export type EditAction = keyof typeof KERNEL_EDITS;

export function isEditAction(action: string): action is EditAction {
  return Object.prototype.hasOwnProperty.call(KERNEL_EDITS, action);
}

/** 🔀️ The model change of one boolean, split or trim commit. */
export async function editDiff(action: EditAction, params: Readonly<Record<string, unknown>>, model: Model, kernel: SpatialKernel): Promise<ModelDiff> {
  const admitted = admitCommitParams(action, params);
  const { command, operands } = KERNEL_EDITS[action];
  const named = Object.fromEntries(Object.entries(operands).map(([name, operand]) => [operand, admitted[name]]));
  return (await kernel.executeCommandDiff?.(command, { model, ...named }))?.diff ?? EMPTY_MODEL_DIFF;
}
