/** ✋️ Replays viewport input after routing settles, preserving the original recipient and optional camera. */
import { captureEditorSurfaceOwner, isEditorControlTarget, isEditorElement } from "../../⌨️editor-input/🟦️.ts";
import { useEffect, useRef } from "../../⚛️react-port/🟦️.ts";
import { heldEventCopyV1, type HeldDeliveryV1, type InputBarrierV1 } from "../🟦️.ts";
import { useHeldInputFlushV1 } from "../⚛️use/🟦️.ts";

const HELD_EVENT_TYPES = ["pointerdown", "pointermove", "pointerup", "pointercancel", "click", "dblclick", "auxclick", "contextmenu"] as const;
export function useHeldViewportInputV1<Camera extends { clone(): Camera }>(hostRef: { readonly current: HTMLElement | null }, cameraRef: { current: Camera | null } | null, language: string | undefined, barrier: InputBarrierV1, pendingPress?: () => boolean): void {
  const contacts = useRef(new Set<number>());
  const queue = useHeldInputFlushV1(barrier, language);

  useEffect(() => {
    const host = hostRef.current;
    if (!host) return;
    const take = (event: Event) => {
      const target = event.target;
      const pointer = (event as PointerEvent).pointerId;
      const held = contacts.current.has(pointer);
      if (event.type === "pointerup" || event.type === "pointercancel" || event.type === "pointerdown") contacts.current.delete(pointer);
      if (!queue.committing.now && !barrier.pending() && !queue.held.size()) return;
      if (pendingPress && !(event.type === "pointerdown" ? pendingPress() : held)) return;
      if (!isEditorElement(target) || isEditorControlTarget(target, host)) return;
      const current = captureEditorSurfaceOwner(host, target);
      const camera = cameraRef?.current?.clone() ?? null;
      const copy = heldEventCopyV1(event);
      const deliver = (): HeldDeliveryV1 => {
        if (hostRef.current !== host || !current() || isEditorControlTarget(target, host)) return "gone";
        const live = cameraRef?.current ?? null;
        if (cameraRef && camera) cameraRef.current = camera;
        try {
          target.dispatchEvent(copy);
        } finally {
          if (cameraRef && camera) cameraRef.current = live;
        }
        return "used";
      };
      const hover = event.type === "pointermove" && (event as PointerEvent).buttons === 0;
      if (!queue.held.offer({ press: event.type === "pointerdown" || event.type === "contextmenu", deliver }, hover)) return;
      if (pendingPress && event.type === "pointerdown") {
        contacts.current.add(pointer);
        if (event.isTrusted) target.setPointerCapture?.(pointer);
      }
      event.stopImmediatePropagation();
      if (event.cancelable) event.preventDefault();
    };
    for (const type of HELD_EVENT_TYPES) host.addEventListener(type, take, true);
    return () => {
      for (const type of HELD_EVENT_TYPES) host.removeEventListener(type, take, true);
    };
  });
}
