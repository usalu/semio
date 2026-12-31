/** ✋️ Holds the World viewport's pointer input while a command that can change its routing is unsettled, then delivers the very events again, each seen by the camera of its own moment. */
import { useEffect } from "../../⚛️react-port/🟦️.ts";
import { heldEventCopyV1, type HeldDeliveryV1, type InputBarrierV1 } from "../../🚦️input-order/🟦️.ts";
import { useHeldInputFlushV1 } from "../../🚦️input-order/⚛️use/🟦️.ts";
import { captureEditorSurfaceOwner, isEditorControlTarget } from "../../⌨️editor-input/🟦️.ts";

const HELD_EVENT_TYPES = ["pointerdown", "pointermove", "pointerup", "pointercancel", "click", "dblclick", "auxclick", "contextmenu"] as const;
export function useWorld3dHeldInputV1<Camera extends { clone(): Camera }>(hostRef: { readonly current: HTMLElement | null }, cameraRef: { current: Camera | null }, language: string | undefined, barrier: InputBarrierV1): void {
  const queue = useHeldInputFlushV1(barrier, language);

  useEffect(() => {
    const host = hostRef.current;
    if (!host) return;
    const take = (event: Event) => {
      const target = event.target;
      if (!(target instanceof Element) || isEditorControlTarget(target, host)) return;
      let camera: Camera | null = null;
      let copy: Event;
      let owns: () => boolean;
      const deliver = (): HeldDeliveryV1 => {
        if (hostRef.current !== host || !owns()) return "gone";
        const at = target;
        const live = cameraRef.current;
        if (camera) cameraRef.current = camera;
        try {
          at?.dispatchEvent(copy);
        } finally {
          cameraRef.current = live;
        }
        return at ? "used" : "gone";
      };
      const hover = event.type === "pointermove" && (event as PointerEvent).buttons === 0;
      if (!queue.held.offer({ press: event.type === "pointerdown" || event.type === "contextmenu", deliver }, hover)) return;
      camera = cameraRef.current?.clone() ?? null;
      copy = heldEventCopyV1(event);
      owns = captureEditorSurfaceOwner(host, target);
      event.stopImmediatePropagation();
      if (event.cancelable) event.preventDefault();
    };
    for (const type of HELD_EVENT_TYPES) host.addEventListener(type, take, true);
    return () => {
      for (const type of HELD_EVENT_TYPES) host.removeEventListener(type, take, true);
    };
  });
}
