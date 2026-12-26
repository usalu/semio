/** ✋️ Holds the World viewport's pointer input while a command that can change its routing is unsettled, then delivers the very events again, each seen by the camera of its own moment. */
import { useEffect } from "../../⚛️react-port/🟦️.ts";
import { shellInputBarrierV1, type HeldDeliveryV1, type InputBarrierV1 } from "../../🚦️input-order/🟦️.ts";
import { useHeldInputFlushV1 } from "../../🚦️input-order/⚛️use/🟦️.ts";

const HELD_EVENT_TYPES = ["pointerdown", "pointermove", "pointerup", "pointercancel", "click", "dblclick", "auxclick", "contextmenu"] as const;
const OWN_CONTROL_SELECTOR = 'button,a[href],input,select,textarea,[role="button"],[role="menu"],[role="menuitem"],[role="dialog"]';
const COPIED_EVENT_FIELDS = ["bubbles", "cancelable", "composed", "detail", "view", "screenX", "screenY", "clientX", "clientY", "button", "buttons", "ctrlKey", "shiftKey", "altKey", "metaKey", "relatedTarget", "pointerId", "pointerType", "isPrimary", "width", "height", "pressure", "tiltX", "tiltY", "twist"] as const;

/** 🧬️ A fresh event with everything a router reads of `event`: where, which buttons and which modifiers, as they were then. */
export function world3dEventCopyV1(event: Event): Event {
  const init: Record<string, unknown> = {};
  for (const field of COPIED_EVENT_FIELDS) {
    const value = (event as unknown as Record<string, unknown>)[field];
    if (value !== undefined) init[field] = value;
  }
  return new (event.constructor as new (type: string, init: Record<string, unknown>) => Event)(event.type, init);
}

export function useWorld3dHeldInputV1<Camera extends { clone(): Camera }>(hostRef: { readonly current: HTMLElement | null }, cameraRef: { current: Camera | null }, language: string | undefined, barrier: InputBarrierV1 = shellInputBarrierV1): void {
  const queue = useHeldInputFlushV1(barrier, language);

  useEffect(() => {
    const host = hostRef.current;
    if (!host) return;
    const take = (event: Event) => {
      const target = event.target;
      if (target instanceof Element && target !== host && target.closest(OWN_CONTROL_SELECTOR) && host.contains(target.closest(OWN_CONTROL_SELECTOR))) return;
      const camera = cameraRef.current?.clone() ?? null;
      const copy = world3dEventCopyV1(event);
      const deliver = (): HeldDeliveryV1 => {
        const current = hostRef.current;
        const at = target instanceof Node && current?.contains(target) ? target : (current?.querySelector("canvas") ?? current);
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
      event.stopImmediatePropagation();
      if (event.cancelable) event.preventDefault();
    };
    for (const type of HELD_EVENT_TYPES) host.addEventListener(type, take, true);
    return () => {
      for (const type of HELD_EVENT_TYPES) host.removeEventListener(type, take, true);
    };
  });
}
