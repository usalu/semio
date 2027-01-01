import type { WorldCore6 } from "../🎛️marquee-and-gumball/🟦️.ts";
import { useActiveUtilityState } from "./🔶️active-utility/🟦️.ts";
import { useHandlePointerUpState } from "./🔸️handle-pointer-up/🟦️.ts";
import { useCatalogueDragEnterState } from "./🟠️catalogue-drag-enter/🟦️.ts";

// #region World3dHost
/** 👆️ Wires the pointer handlers and the catalogue drag and drop. */
export function useWorldPointerAndDrop(core: WorldCore6) {
  const active = useActiveUtilityState({ core });
  const { holdTouchPress, handlePointerCaptureLost, handlePointerDown, handlePointerMove } = active;
  const release = useHandlePointerUpState(active);
  const { celebrations, handleEmptyClick, handleInstanceClick, handlePointerUp } = release;
  const { onCatalogueDragEnter, onCatalogueDragLeave, onCatalogueDragOver, onCatalogueDrop } = useCatalogueDragEnterState({ ...active, ...release });
  return { celebrations, cancelPreview: active.cancelPreview, holdTouchPress, handleEmptyClick, handleInstanceClick, handlePointerCaptureLost, handlePointerDown, handlePointerMove, handlePointerUp, onCatalogueDragEnter, onCatalogueDragLeave, onCatalogueDragOver, onCatalogueDrop };
}

export type WorldCore7 = WorldCore6 & ReturnType<typeof useWorldPointerAndDrop>;
// #endregion World3dHost
