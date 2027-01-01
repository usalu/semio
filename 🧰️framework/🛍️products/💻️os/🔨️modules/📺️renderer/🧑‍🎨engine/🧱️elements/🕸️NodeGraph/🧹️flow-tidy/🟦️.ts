/** 🧹️ Selection layout uses the active graph session and publishes only its edit rows. */
import { nodeGraphActions } from "@semio-tech/framework";
import { flowJsonText, nodeGraphEditRows } from "../🧰️graph-core/🟦️.ts";
import { tidyFollowRows } from "../🗒️annotations/🧹️tidy/🟦️.ts";
import { parseAnnotations } from "../🗒️annotations/🟦️.ts";
import { issueFlowGestureStep } from "../🔄️flow-session-sync/🟦️.ts";
import type { FlowCoreAfterFlowSurfaceState } from "../🧱️flow-surface-state/🟦️.ts";

type FlowTidyContext = Pick<FlowCoreAfterFlowSurfaceState, "sessionRef" | "scene" | "renderFlow" | "paintOverlays"> & { readonly dispatch: (action: string, args?: Record<string, unknown>) => void };

/** ↔️ Whether a row moves named nodes by finite distances, so that annotations can follow it. */
const isMove = (row: Record<string, unknown>): boolean => row.operation === "move" && Array.isArray(row.nodeIds) && row.nodeIds.every((id) => typeof id === "string") && Number.isFinite(row.dx) && Number.isFinite(row.dy);

/** 🌳️ Lays out the selected nodes among themselves and sends what moved, with the annotations that follow, as one edit. */
export function tidyFlowSelection(core: FlowTidyContext): void {
  const session = core.sessionRef.current;
  if (!session) return;
  const scene = core.scene;
  issueFlowGestureStep(session.reorganizeSelection(), (value) => {
    if (core.sessionRef.current !== session) return;
    const operations = nodeGraphEditRows(flowJsonText(value));
    if (operations.length > 0) {
      const moves = operations.filter(isMove);
      const gestureId = String(moves.find((row) => row.gestureId !== undefined)?.gestureId ?? `tidy:${Date.now()}:${Math.random()}`);
      core.dispatch(nodeGraphActions.edit, { operations: [...operations, ...tidyFollowRows(scene?.nodes ?? [], parseAnnotations(scene?.capabilitiesJson), moves, gestureId)] });
    }
    if (core.sessionRef.current !== session) return;
    core.renderFlow();
    core.paintOverlays();
  });
}

