import type { WorldCore6 } from "../🎛️marquee-and-gumball/🟦️.ts";
import { useActiveUtilityState } from "./🔶️active-utility/🟦️.ts";
import { useHandlePointerUpState } from "./🔸️handle-pointer-up/🟦️.ts";
import { useCatalogueDragEnterState } from "./🟠️catalogue-drag-enter/🟦️.ts";

// #region World3dHost
/** 👆️ Wires the pointer handlers and the catalogue drag and drop. */
export function useWorldPointerAndDrop(core: WorldCore6) {
  const { holdTouchPress, releaseEngagement, engagementDragged, gestureRecognizer, setMarqueePath, marqueeStartRef, endHandleDrag, endRelocateDrag, faceDragSession, setFaceDragSession, hostRef, cameraRef, dispatch, node, finalizeMarqueeSelection, cancelMarqueeSelection, marqueeDragActiveRef, paintMode, selection, activeUtility, toLocalPoint, instancesRef, meshesRef, handleInstancePointerDown, setVortexPointerArm, connectDropConsumedRef, handleConnectDragCancel, interactionDomainId, interactionGranularity, persistentSelectionMode, selectionMode, marqueeDown, wasMarqueeDragRef, contextMenu, dismissContextMenu, interaction, handleSuggestionClose, hoveredInstanceInteractionTargetRef, catalogueDragEncodedRef, catalogueDragDepthRef, gridSnapEnabled, gridFactor, pendingCelebrateCatalogueDropIdsRef, instances, modellingOptions, scene, windowInstanceId, handlePointerDown, handlePointerMove } = useActiveUtilityState({ core });
  const { updateCatalogueDropPreviewAt, commitCatalogueDropAt, clearCatalogueDrop, handleEmptyClick, handleInstanceClick, handlePointerUp } = useHandlePointerUpState({ releaseEngagement, engagementDragged, gestureRecognizer, setMarqueePath, marqueeStartRef, endHandleDrag, endRelocateDrag, faceDragSession, setFaceDragSession, hostRef, cameraRef, dispatch, node, finalizeMarqueeSelection, cancelMarqueeSelection, marqueeDragActiveRef, paintMode, selection, activeUtility, toLocalPoint, instancesRef, meshesRef, handleInstancePointerDown, setVortexPointerArm, connectDropConsumedRef, handleConnectDragCancel, interactionDomainId, interactionGranularity, persistentSelectionMode, selectionMode, marqueeDown, wasMarqueeDragRef, contextMenu, dismissContextMenu, interaction, handleSuggestionClose, hoveredInstanceInteractionTargetRef, catalogueDragEncodedRef, catalogueDragDepthRef, gridSnapEnabled, gridFactor, pendingCelebrateCatalogueDropIdsRef, instances, modellingOptions });
  const { onCatalogueDragEnter, onCatalogueDragLeave, onCatalogueDragOver, onCatalogueDrop } = useCatalogueDragEnterState({ scene, catalogueDragEncodedRef, catalogueDragDepthRef, updateCatalogueDropPreviewAt, commitCatalogueDropAt, clearCatalogueDrop, windowInstanceId, node, hostRef });
  return { holdTouchPress, handleEmptyClick, handleInstanceClick, handlePointerDown, handlePointerMove, handlePointerUp, onCatalogueDragEnter, onCatalogueDragLeave, onCatalogueDragOver, onCatalogueDrop };
}

export type WorldCore7 = WorldCore6 & ReturnType<typeof useWorldPointerAndDrop>;
// #endregion World3dHost
