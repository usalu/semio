/** 🖐️ Pointer dragging of blocks and steps inside one block list, with an insertion line and auto-scroll, for mouse, pen and touch. Child module of {@link ../🟦️.tsx | BlockListHost}. */
import { useCallback, useEffect, useRef, useState, type PointerEvent as ReactPointerEvent } from "../../⚛️react-port/🟦️.ts";
import type { BlockListStep } from "@semio-tech/framework";
import { blockListAutoScrollV1, blockListDropTargetV1, type BlockListDropItemV1, type BlockListDropV1 } from "../🧭️model/🟦️.ts";

export type BlockListDragSubjectV1 = { readonly kind: "block" | "step"; readonly ids: readonly string[] };
export type BlockListInsertionV1 = BlockListDropV1 & { readonly top: number };

const THRESHOLD = 4;
const HOLD_MS = 350;

/** 🎯️ Measures the rows on screen and names the insertion place for a pointer height, with the line in content coordinates. */
export function blockListInsertionAtV1(scroll: HTMLElement, steps: readonly BlockListStep[], subject: BlockListDragSubjectV1, y: number): BlockListInsertionV1 | undefined {
  const content = scroll.firstElementChild ?? scroll;
  const origin = content.getBoundingClientRect().top;
  if (subject.kind === "step") {
    const others = [...scroll.querySelectorAll<HTMLElement>("[data-bl-step]")]
      .filter((element) => !subject.ids.includes(element.dataset.blStep!))
      .map((element) => ({ index: Number(element.dataset.blStepIndex), rect: element.getBoundingClientRect() }));
    const before = others.find((other) => y < (other.rect.top + other.rect.bottom) / 2);
    const last = others[others.length - 1];
    const anchor = before ?? last;
    if (!anchor) return undefined;
    const source = steps.findIndex((step) => step.id === subject.ids[0]);
    const target = before ? before.index : anchor.index + 1;
    const line = before ? before.rect.top : anchor.rect.bottom;
    return { stepId: subject.ids[0]!, index: target > source ? target - 1 : target, line, top: line - origin };
  }
  const items: BlockListDropItemV1[] = [...scroll.querySelectorAll<HTMLElement>("[data-bl-row]")].map((element) => {
    const rect = element.getBoundingClientRect();
    return { kind: element.dataset.blRow as BlockListDropItemV1["kind"], stepId: element.dataset.blStepId!, index: Number(element.dataset.blIndex), top: rect.top, bottom: rect.bottom };
  });
  const drop = blockListDropTargetV1(steps, items, subject.ids, y);
  return drop && { ...drop, top: drop.line - origin };
}

/** 🖐️ Tracks one drag from press to release; `onDrop` receives the place under the pointer when it is let go. */
export function useBlockListDragV1(scrollRef: { readonly current: HTMLElement | null }, steps: readonly BlockListStep[], onDrop: (subject: BlockListDragSubjectV1, drop: BlockListInsertionV1) => void, onCancel: () => void) {
  const [insertion, setInsertion] = useState<{ readonly subject: BlockListDragSubjectV1; readonly drop: BlockListInsertionV1 | undefined } | null>(null);
  const latest = useRef({ steps, onDrop, onCancel });
  latest.current = { steps, onDrop, onCancel };
  const stop = useRef<(() => void) | null>(null);
  const dragged = useRef(false);
  useEffect(() => () => stop.current?.(), []);

  const start = useCallback(
    (subject: BlockListDragSubjectV1, event: ReactPointerEvent, hold: boolean): void => {
      if (event.button !== 0) return;
      stop.current?.();
      dragged.current = false;
      const origin = { x: event.clientX, y: event.clientY };
      const pointerId = event.pointerId;
      let pointer = origin;
      let active = false;
      let armed = !(hold && event.pointerType === "touch");
      let drop: BlockListInsertionV1 | undefined;
      let frame = 0;
      const holdTimer = armed ? 0 : window.setTimeout(() => (armed = true), HOLD_MS);
      const track = () => {
        const scroll = scrollRef.current;
        if (!scroll) return;
        drop = blockListInsertionAtV1(scroll, latest.current.steps, subject, pointer.y);
        setInsertion({ subject, drop });
      };
      const autoScroll = () => {
        const scroll = scrollRef.current;
        if (scroll) {
          const rect = scroll.getBoundingClientRect();
          const delta = blockListAutoScrollV1(pointer.y, rect.top, rect.bottom);
          if (delta !== 0) {
            const before = scroll.scrollTop;
            scroll.scrollTop = before + delta;
            if (scroll.scrollTop !== before) track();
          }
        }
        frame = window.requestAnimationFrame(autoScroll);
      };
      const finish = (commit: boolean) => {
        window.clearTimeout(holdTimer);
        window.cancelAnimationFrame(frame);
        window.removeEventListener("pointermove", move);
        window.removeEventListener("pointerup", up);
        window.removeEventListener("pointercancel", cancel);
        window.removeEventListener("keydown", key, true);
        window.removeEventListener("touchmove", block);
        stop.current = null;
        setInsertion(null);
        if (!active) return;
        window.setTimeout(() => (dragged.current = false), 0);
        if (commit && drop) latest.current.onDrop(subject, drop);
        else latest.current.onCancel();
      };
      const move = (next: PointerEvent) => {
        if (next.pointerId !== pointerId) return;
        pointer = { x: next.clientX, y: next.clientY };
        if (!active) {
          if (Math.hypot(pointer.x - origin.x, pointer.y - origin.y) < THRESHOLD) return;
          if (!armed) return finish(false);
          active = true;
          dragged.current = true;
          frame = window.requestAnimationFrame(autoScroll);
        }
        track();
      };
      const up = (next: PointerEvent) => next.pointerId === pointerId && finish(true);
      const cancel = (next: PointerEvent) => next.pointerId === pointerId && finish(false);
      const key = (next: KeyboardEvent) => {
        if (next.key !== "Escape") return;
        next.preventDefault();
        next.stopPropagation();
        finish(false);
      };
      const block = (next: TouchEvent) => {
        if (active || armed) next.preventDefault();
      };
      window.addEventListener("pointermove", move);
      window.addEventListener("pointerup", up);
      window.addEventListener("pointercancel", cancel);
      window.addEventListener("keydown", key, true);
      window.addEventListener("touchmove", block, { passive: false });
      stop.current = () => finish(false);
    },
    [scrollRef],
  );

  return { insertion, start, dragged };
}
