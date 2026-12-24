/** 🖌️ The `edit.fillet` and `edit.chamfer` commits: the edges of one solid, or the corner of two curves, handed to the kernel. */
import type { Model } from "@semio-tech/s-spatial-kernel-ts/geometry/model";
import { EMPTY_MODEL_DIFF, type ModelDiff, type SpatialKernel, isEmptyModelDiff } from "@semio-tech/s-spatial-kernel-ts/spatial";
import { pickBlend } from "../../../🎬️actions/🎰️interaction-state/🎨️edge-blend/🧊️scene-solids/🟦️.ts";
import { BLEND_REFUSALS } from "../../../🎬️actions/🎰️interaction-state/🎨️edge-blend/🗣️refusals/🟦️.ts";
import { CommitRefusal, admitCommitParams, refuseUnsupported } from "../🎚️commit-params/🟦️.ts";

export const BLEND_ACTIONS = ["edit.fillet", "edit.chamfer"] as const;
export type BlendAction = (typeof BLEND_ACTIONS)[number];

export function isBlendAction(action: string): action is BlendAction {
  return (BLEND_ACTIONS as readonly string[]).includes(action);
}

/** 🪛️ The model change of a blend commit; two picks of which one is a curve join the corner of those curves. */
export async function blend(action: BlendAction, params: Readonly<Record<string, unknown>>, model: Model, kernel: SpatialKernel): Promise<ModelDiff> {
  const admitted = admitCommitParams(action, params);
  const edges = admitted.edges as readonly unknown[];
  const [sizeName, shape] = action === "edit.fillet" ? (["radius", "fillet"] as const) : (["distance", "chamfer"] as const);
  const size = admitted[sizeName] as number;
  const curves = edges.length === 2 && edges.some((edge) => pickBlend(model, [edge], shape)?.refused === "pick-solid-edges");
  if (!curves) {
    const pick = pickBlend(model, edges, shape)!;
    const refused = pick.refused ?? (size > pick.analysis!.largest ? "radius-too-large" : undefined);
    if (refused) {
      const subject = pick.analysis ? String(Math.floor(pick.analysis.largest * 1000 + 1e-6) / 1000) : "";
      throw new CommitRefusal(BLEND_REFUSALS[refused].en.replace("{subject}", subject), BLEND_REFUSALS[refused].de.replace("{subject}", subject.replace(".", ",")));
    }
  }
  const operands = curves ? { firstCurve: [edges[0]], secondCurve: [edges[1]] } : { edges };
  const diff = (await kernel.executeCommandDiff?.(action, { model, ...operands, [sizeName]: size }))?.diff ?? EMPTY_MODEL_DIFF;
  if (isEmptyModelDiff(diff) && !curves) refuseUnsupported("blends of solid edges", "Rundungen und Fasen an Körperkanten");
  return diff;
}
