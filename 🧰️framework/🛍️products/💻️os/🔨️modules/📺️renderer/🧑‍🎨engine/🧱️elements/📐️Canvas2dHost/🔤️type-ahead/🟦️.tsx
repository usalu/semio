/** ⌨️ Keys typed between a press that opens a text editor and the editor's arrival: a visible field takes focus at the release, so no character is lost or read as a shortcut, and hands its text to the editor. Without an editor the text stays, to be copied or waited for again; only Escape discards it. */
import { SharedBorderRow, SharedBorderRowCell } from "@semio-tech/ui-react";
import { isEditorControlTarget } from "../../⌨️editor-input/🟦️.ts";
import { useCallback, useEffect, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { canvasMetaValueV1 } from "../🧾️meta/🟦️.ts";
import { screenToWorldLogical, type ObservedCameraRefV1 } from "../📷️camera-math/🟦️.ts";
import { typedForTextV1 } from "./🧫️keys/🟦️.ts";

/** ⏳️ How long the field waits for an editor before it says that none came. */
export const CANVAS_TYPE_AHEAD_MILLISECONDS = 3_000;
/** ⏳️ How long an empty field waits before it is put away. */
const EMPTY_WAIT_MILLISECONDS = 10_000;

/** 🎯️ Which presses open a text editor: every release of the armed tool, or a double press inside one of the world boxes `[left, top, right, bottom]`. */
export type CanvasTextAheadV1 = Readonly<{ release: boolean; boxes: readonly (readonly [number, number, number, number])[] }>;

/** 🔎️ What the canvas' `meta` layer says about presses that open a text editor. */
export function canvasTextAheadV1(layersJson: string | undefined): CanvasTextAheadV1 {
  return { release: canvasMetaValueV1<boolean>(layersJson, "textAhead") === true, boxes: canvasMetaValueV1<CanvasTextAheadV1["boxes"]>(layersJson, "textBoxes") ?? [] };
}

export type CanvasTypeAheadLabelsV1 = Readonly<{ name: string; kept: string; retry: string; copy: string }>;

/** 🫴️ The field and `take`, which hands over what was typed and empties it. */
export function useCanvasTypeAheadV1({ surface, camera, ahead, editing, labels }: {
  readonly surface: { readonly current: HTMLElement | null };
  readonly camera: ObservedCameraRefV1;
  readonly ahead: CanvasTextAheadV1;
  readonly editing: boolean;
  readonly labels: CanvasTypeAheadLabelsV1;
}) {
  const frame = useRef<HTMLDivElement>(null);
  const field = useRef<HTMLTextAreaElement>(null);
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  const armed = useRef(ahead);
  armed.current = ahead;
  const open = useRef(editing);
  open.current = editing;
  const [waited, setWaited] = useState(false);
  const waiting = useRef(false);
  const offered = useRef(false);
  const anchor = useRef({ x: 0, y: 0 });
  const position = useCallback(() => {
    const host = surface.current, element = frame.current;
    if (!host || !element || element.style.visibility === "hidden") return;
    const bounds = element.getBoundingClientRect();
    element.style.left = `${Math.max(0, Math.min(anchor.current.x, host.clientWidth - bounds.width))}px`;
    element.style.top = `${Math.max(0, Math.min(anchor.current.y, host.clientHeight - bounds.height))}px`;
  }, [surface]);
  useEffect(() => {
    if (!surface.current || !frame.current || typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(position);
    observer.observe(surface.current);
    observer.observe(frame.current);
    return () => observer.disconnect();
  }, [position, surface]);
  const show = useCallback((visible: boolean) => {
    if (frame.current) frame.current.style.visibility = visible ? "visible" : "hidden";
  }, []);
  const close = useCallback(() => {
    waiting.current = false;
    offered.current = false;
    clearTimeout(timer.current);
    if (field.current) field.current.value = "";
    setWaited(false);
    show(false);
  }, [show]);
  const wait = useCallback(() => {
    waiting.current = true;
    setWaited(false);
    show(true);
    position();
    field.current?.focus({ preventScroll: true });
    clearTimeout(timer.current);
    const expire = (waited: number): void => {
      if (field.current?.value) {
        waiting.current = false;
        offered.current = true;
        setWaited(true);
      } else if (waited < EMPTY_WAIT_MILLISECONDS) timer.current = setTimeout(() => expire(waited + CANVAS_TYPE_AHEAD_MILLISECONDS), CANVAS_TYPE_AHEAD_MILLISECONDS);
      else {
        const focused = document.activeElement === field.current;
        close();
        if (focused) surface.current?.focus({ preventScroll: true });
      }
    };
    timer.current = setTimeout(() => expire(CANVAS_TYPE_AHEAD_MILLISECONDS), CANVAS_TYPE_AHEAD_MILLISECONDS);
  }, [close, position, show, surface]);
  const keep = useCallback(() => {
    waiting.current = false;
    clearTimeout(timer.current);
    offered.current = true;
    setWaited(true);
    surface.current?.focus({ preventScroll: true });
  }, [surface]);
  const take = useCallback(() => {
    const typed = field.current?.value ?? "";
    close();
    return typed;
  }, [close]);
  useEffect(() => {
    const host = surface.current;
    if (!host) return;
    const press = (event: MouseEvent) => {
      const element = frame.current;
      if (!element || open.current || event.button !== 0 || !(event.target instanceof HTMLCanvasElement)) return;
      const box = host.getBoundingClientRect();
      const at = { x: event.clientX - box.left, y: event.clientY - box.top };
      if (event.type === "dblclick") {
        const world = screenToWorldLogical(at.x, at.y, camera.current, box.width, box.height);
        if (!armed.current.boxes.some(([left, top, right, bottom]) => world.x >= left && world.x <= right && world.y >= top && world.y <= bottom)) return;
      } else if (!armed.current.release) return;
      anchor.current = at;
      wait();
    };
    const keyboard = (event: KeyboardEvent) => {
      if (open.current || (!armed.current.release) || (event.key !== "Enter" && event.key !== " ") || !(event.target instanceof Node) || !host.contains(event.target) || isEditorControlTarget(event.target, host)) return;
      const element = frame.current;
      if (element) wait();
    };
    host.addEventListener("keyup", keyboard);
    host.addEventListener("pointerup", press);
    host.addEventListener("dblclick", press);
    return () => {
      host.removeEventListener("keyup", keyboard);
      host.removeEventListener("pointerup", press);
      host.removeEventListener("dblclick", press);
    };
  }, [ahead, camera, surface, wait]);
  useEffect(() => () => clearTimeout(timer.current), []);
  useEffect(() => {
    const keys = (event: KeyboardEvent) => {
      if (!waiting.current || !(event.target instanceof Node) || !surface.current?.contains(event.target)) return;
      if (event.target !== field.current && isEditorControlTarget(event.target, surface.current)) return;
      if (event.key === "Escape" && !event.isComposing) {
        event.preventDefault();
        event.stopImmediatePropagation();
        if (field.current?.value && !offered.current) keep();
        else {
          close();
          surface.current?.focus({ preventScroll: true });
        }
      } else if (document.activeElement !== field.current && typedForTextV1(event)) {
        field.current?.focus({ preventScroll: true });
        event.stopImmediatePropagation();
      }
    };
    const elsewhere = (event: PointerEvent) => {
      if (!waiting.current || (event.target instanceof Node && frame.current?.contains(event.target))) return;
      if (field.current?.value) {
        waiting.current = false;
        clearTimeout(timer.current);
        offered.current = true;
        setWaited(true);
      } else close();
    };
    window.addEventListener("keydown", keys, true);
    window.addEventListener("pointerdown", elsewhere, true);
    return () => {
      window.removeEventListener("keydown", keys, true);
      window.removeEventListener("pointerdown", elsewhere, true);
    };
  }, [close, keep, surface]);
  const button = "min-h-6 min-w-0 px-single py-1 text-xs [overflow-wrap:anywhere] pointer-coarse:min-h-11";
  const element = (
    <SharedBorderRow ref={frame} orientation="vertical" data-text-ahead-frame="" className="absolute z-40 max-h-full w-72 max-w-full overflow-auto overscroll-contain bg-background text-sm text-foreground" style={{ visibility: "hidden", left: 0, top: 0 }}>
      <textarea
        ref={field}
        data-text-ahead=""
        aria-label={labels.name}
        tabIndex={-1}
        rows={1}
        spellCheck={false}
        data-shared-border-cell="" className="min-w-0 shrink-0 resize-none bg-background px-single py-1 outline-none"
        onBlur={(event) => {
          if (!event.currentTarget.value && !waiting.current) close();
        }}
        onKeyDown={(event) => {
          event.stopPropagation();
          if (event.key !== "Escape" || event.nativeEvent.isComposing) return;
          event.preventDefault();
          close();
          surface.current?.focus({ preventScroll: true });
        }}
      />
      {waited && (
        <>
          <SharedBorderRowCell role="alert" className="shrink-0 [overflow-wrap:anywhere]">{labels.kept}</SharedBorderRowCell>
          <SharedBorderRow wrap framed={false} className="shrink-0" onPointerDown={(event) => event.stopPropagation()} onPointerUp={(event) => event.stopPropagation()}>
            <button type="button" data-shared-border-cell="" className={button} onClick={wait}>{labels.retry}</button>
            <button type="button" data-shared-border-cell="" className={button} onClick={() => void navigator.clipboard.writeText(field.current?.value ?? "")}>{labels.copy}</button>
          </SharedBorderRow>
        </>
      )}
    </SharedBorderRow>
  );
  return { element, take };
}
