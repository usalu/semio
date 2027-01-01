import type { ExactCutProgress } from "../../../../../🎬️scene/📐️math/🧊️brep/🔌️exact-worker/🟦️.ts";

const STAGE_START: Record<ExactCutProgress["stage"], number> = {
  initialize: 0.02, import: 0.06, placement: 0.17, separation: 0.35, difference: 0.35, preview: 0.68, retire: 0.9,
};

/** ⏳️ Estimates cut progress while leaving room for host validation and mesh construction. */
export function exactCutFraction({ stage, cutter, completed, total }: ExactCutProgress, cutterCount = 1): number {
  if (cutterCount > 1 && Number.isInteger(cutter) && cutter! >= 0 && cutter! < cutterCount
    && (stage === "import" || stage === "placement" || stage === "separation" || stage === "difference")) {
    const start = STAGE_START[stage];
    const end = stage === "import" ? STAGE_START.placement : stage === "placement" ? STAGE_START.difference : STAGE_START.preview;
    const portion = stage !== "import" && completed !== undefined && total !== undefined && Number.isFinite(completed) && Number.isFinite(total) && total > 0
      ? Math.min(1, Math.max(0, completed / total)) : 0;
    return STAGE_START.import + (cutter! * (STAGE_START.preview - STAGE_START.import) + start - STAGE_START.import + portion * (end - start)) / cutterCount;
  }
  const previewed = stage === "preview" && completed !== undefined && total !== undefined && total > 0
    ? 0.2 * Math.min(1, Math.max(0, completed / total)) : 0;
  return STAGE_START[stage] + previewed;
}
