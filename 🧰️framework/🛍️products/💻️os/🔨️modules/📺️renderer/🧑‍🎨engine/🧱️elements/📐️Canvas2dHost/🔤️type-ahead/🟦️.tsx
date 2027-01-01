/** ⌨️ Keys typed between a press that opens a text editor and the editor's arrival: a visible field takes focus at the release, so no character is lost or read as a shortcut, and hands its text to the editor. Without an editor the text stays, to be copied or waited for again; only Escape discards it. */
import { SharedBorderRow, SharedBorderRowCell } from "@semio-tech/ui-react";
import { writeSystemClipboardText } from "../../🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts";
import { isEditorControlTarget } from "../../⌨️editor-input/🟦️.ts";
import { useCallback, useEffect, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { canvasMetaValueV1 } from "../🧾️meta/🟦️.ts";
import { screenToWorldLogical, type ObservedCameraRefV1 } from "../📷️camera-math/🟦️.ts";
import type { CanvasPhysicalPressV1 } from "../🗂️layers-session/🟦️.ts";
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

export type CanvasTypeAheadLabelsV1 = Readonly<{ name: string; kept: string; tooLong: string; late: string; retry: string; resume: string; copy: string; copied: string; copyFailed: string; discard: string }>;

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
  const composing = useRef(false);
  const awaitingInput = useRef(false);
  const pending = useRef<(() => void) | null>(null);
  const deferredDestination = useRef<string | null>(null);
  const [handoff, setHandoff] = useState<"composing" | "ready" | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  const armed = useRef(ahead);
  armed.current = ahead;
  const open = useRef(editing);
  open.current = editing;
  const [waited, setWaited] = useState(false);
  const [refused, setRefused] = useState(false);
  const [arrived, setArrived] = useState(false);
  const [copyOutcome, setCopyOutcome] = useState<"copied" | "copyFailed" | null>(null);
  const copyRevision = useRef(0);
  const waiting = useRef(false);
  const offered = useRef(false);
  const abandoned = useRef(false);
  const anchor = useRef({ x: 0, y: 0 });
  const keyboardReleased = useRef<string | null>(null);
  const keyboardRelease = useCallback((key: string) => { if (armed.current.release && !open.current) keyboardReleased.current = key; }, []);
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
  const clearPending = useCallback(() => {
    pending.current = null;
    setHandoff(null);
  }, []);
  const close = useCallback(() => {
    copyRevision.current++;
    setCopyOutcome(null);
    waiting.current = false;
    offered.current = false;
    composing.current = false;
    awaitingInput.current = false;
    deferredDestination.current = null;
    clearPending();
    clearTimeout(timer.current);
    if (field.current) field.current.value = "";
    setWaited(false);
    setRefused(false);
    setArrived(false);
    show(false);
  }, [clearPending, show]);
  const dismiss = useCallback(() => {
    close();
    (surface.current?.querySelector<HTMLElement>("[data-canvas-text-overlay]") ?? surface.current)?.focus({ preventScroll: true });
  }, [close, surface]);
  const wait = useCallback(() => {
    copyRevision.current++;
    setCopyOutcome(null);
    waiting.current = true;
    abandoned.current = false;
    deferredDestination.current = null;
    clearPending();
    setWaited(false);
    setRefused(false);
    setArrived(false);
    show(true);
    position();
    field.current?.focus({ preventScroll: true });
    clearTimeout(timer.current);
    const expire = (waited: number): void => {
      if (composing.current || pending.current) {
        timer.current = setTimeout(() => expire(waited), CANVAS_TYPE_AHEAD_MILLISECONDS);
      } else if (field.current?.value) {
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
  }, [clearPending, close, position, show, surface]);
  const keep = useCallback(() => {
    abandoned.current = true;
    waiting.current = false;
    clearPending();
    clearTimeout(timer.current);
    offered.current = true;
    setWaited(true);
    surface.current?.focus({ preventScroll: true });
  }, [clearPending, surface]);
  const arm = useCallback((at?: { readonly x: number; readonly y: number }) => {
    if (field.current?.value || awaitingInput.current) {
      keep();
      return;
    }
    if (at) anchor.current = at;
    wait();
  }, [keep, wait]);
  const holdsUnsettledText = useCallback(() => {
    const source = field.current;
    return !abandoned.current && awaitingInput.current && source !== null && source.ownerDocument.activeElement === source;
  }, []);
  const defer = useCallback((destination: string, resume: () => void) => {
    if (deferredDestination.current !== null && deferredDestination.current !== destination) abandoned.current = true;
    if (!holdsUnsettledText()) return;
    deferredDestination.current = destination;
    pending.current = resume;
    setHandoff(composing.current ? "composing" : "ready");
    return () => { if (pending.current === resume) clearPending(); };
  }, [clearPending, holdsUnsettledText]);
  const settle = useCallback((source: HTMLTextAreaElement) => {
    if (composing.current || field.current !== source) return;
    awaitingInput.current = false;
    const resume = pending.current;
    clearPending();
    const active = document.activeElement;
    if (!abandoned.current && (active === source || (active && frame.current?.contains(active)))) resume?.();
  }, [clearPending]);
  const prepare = useCallback(() => {
    const active = document.activeElement;
    const taking = waiting.current || offered.current;
    if (!abandoned.current && !awaitingInput.current && (!taking || active === null || active === document.body || frame.current?.contains(active))) return true;
    if (field.current?.value || awaitingInput.current) {
      waiting.current = false;clearTimeout(timer.current);offered.current = true;
      setRefused(false);setArrived(true);setWaited(true);show(true);position();
    } else close();
    return false;
  }, [close, position, show]);
  const take = useCallback((accept?: (typed: string) => boolean) => {
    if (awaitingInput.current) return "";
    const typed = field.current?.value ?? "";
    if (typed && accept && !accept(typed)) {
      waiting.current = false;
      clearTimeout(timer.current);
      offered.current = true;
      setRefused(true);
      setWaited(true);
      show(true);
      position();
      return "";
    }
    close();
    return typed;
  }, [close, position, show]);
  const physicalPress = useCallback<CanvasPhysicalPressV1>((kind, x, y) => {
    const host = surface.current;
    if (!host || !frame.current || open.current) return;
    if (kind === "release") {
      if (!armed.current.release) return;
    } else {
      if (armed.current.release) return;
      const { width, height } = host.getBoundingClientRect();
      const world = screenToWorldLogical(x, y, camera.current, width, height);
      if (!armed.current.boxes.some(([left, top, right, bottom]) => world.x >= left && world.x <= right && world.y >= top && world.y <= bottom)) return;
    }
    arm({ x, y });
  }, [arm, camera, surface]);
  useEffect(() => {
    const host = surface.current;
    if (!host) return;
    const keydown = (event: KeyboardEvent) => { if (!event.repeat) keyboardReleased.current = null; };
    const down = () => { keyboardReleased.current = null; };
    const keyboard = (event: KeyboardEvent) => {
      const released = keyboardReleased.current === event.key;
      if (released) keyboardReleased.current = null;
      if (!released || open.current || (!armed.current.release) || (event.key !== "Enter" && event.key !== " ") || !(event.target instanceof Node) || !host.contains(event.target) || isEditorControlTarget(event.target, host)) return;
      const element = frame.current;
      if (element) arm();
    };
    window.addEventListener("keydown", keydown, true);
    host.addEventListener("pointerdown", down);
    host.addEventListener("keyup", keyboard);
    return () => {
      window.removeEventListener("keydown", keydown, true);
      host.removeEventListener("pointerdown", down);
      host.removeEventListener("keyup", keyboard);
    };
  }, [arm, surface]);
  useEffect(() => () => clearTimeout(timer.current), []);
  useEffect(() => {
    const keys = (event: KeyboardEvent) => {
      if (!waiting.current || !(event.target instanceof Node) || !surface.current?.contains(event.target)) return;
      if (event.target !== field.current && isEditorControlTarget(event.target, surface.current)) return;
      if (event.key === "Escape" && !event.isComposing && !composing.current) {
        abandoned.current = true;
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
      abandoned.current = true;
      clearPending();
      if (field.current?.value || awaitingInput.current) {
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
  }, [clearPending, close, keep, surface]);
  const button = "min-h-6 min-w-0 px-single py-1 text-xs [overflow-wrap:anywhere] pointer-coarse:min-h-11";
  const recovery = waited && !handoff;
  const element = (<>
    <SharedBorderRow ref={frame} orientation="vertical" data-text-ahead-frame="" className="absolute z-40 max-h-full w-72 max-w-full overflow-auto overscroll-contain bg-background text-sm text-foreground" style={{ visibility: "hidden", left: 0, top: 0 }} onKeyDown={(event) => {
      if (!recovery || event.key !== "Escape" || event.nativeEvent.isComposing || composing.current || event.defaultPrevented) return;
      event.preventDefault();event.stopPropagation();dismiss();
    }}>
      <textarea
        ref={field}
        data-text-ahead=""
        aria-label={labels.name}
        tabIndex={recovery ? 0 : -1}
        rows={1}
        spellCheck={false}
        data-shared-border-cell="" className="min-w-0 shrink-0 resize-none bg-background px-single py-1 outline-none"
        onInput={(event) => {
          copyRevision.current++;
          setCopyOutcome(null);
          const input = event.nativeEvent as InputEvent;
          if (awaitingInput.current && !input.isComposing && input.inputType !== "insertCompositionText" && input.inputType !== "deleteCompositionText") settle(event.currentTarget);
        }}
        onCompositionStart={() => {
          composing.current = true;
          awaitingInput.current = true;
          if (pending.current) setHandoff("composing");
        }}
        onCompositionEnd={() => {
          composing.current = false;
          if (pending.current) setHandoff("ready");
        }}
        onBlur={(event) => {
          if (pending.current && (!event.relatedTarget || !frame.current?.contains(event.relatedTarget))) {
            abandoned.current = true;
            clearPending();
          }
          if (!event.currentTarget.value && !waiting.current && !awaitingInput.current) close();
        }}
        onKeyDown={(event) => {
          event.stopPropagation();
          if (event.key !== "Escape" || event.nativeEvent.isComposing || composing.current) return;
          event.preventDefault();
          dismiss();
        }}
      />
      {handoff === "ready" && <button type="button" data-shared-border-cell="" className={button}
        onMouseDown={(event) => event.preventDefault()} onClick={() => { if (field.current) settle(field.current); }}>{labels.resume}</button>}
      {recovery && (
        <>
          <SharedBorderRowCell role="alert" className="shrink-0 [overflow-wrap:anywhere]">{refused ? labels.tooLong : arrived ? labels.late : labels.kept}</SharedBorderRowCell>
          <SharedBorderRow wrap framed={false} className="shrink-0" onPointerDown={(event) => event.stopPropagation()} onPointerUp={(event) => event.stopPropagation()}>
            {!refused && !arrived && <button type="button" data-shared-border-cell="" className={button} onClick={wait}>{labels.retry}</button>}
            <button type="button" data-shared-border-cell="" className={button} onClick={() => {
               const draft = field.current;
               if (!draft?.value) return;
               const text = draft.value, revision = ++copyRevision.current;
               const current = () => field.current === draft && copyRevision.current === revision;
               void writeSystemClipboardText({ dslText: text }, undefined, current).then(written => {
                 if (current()) setCopyOutcome(written ? "copied" : "copyFailed");
               });
             }}>{labels.copy}</button>
            <button type="button" data-shared-border-cell="" className={button} onClick={dismiss}>{labels.discard}</button>
          </SharedBorderRow>
          {copyOutcome && <SharedBorderRowCell aria-hidden="true" className="shrink-0 [overflow-wrap:anywhere]">{labels[copyOutcome]}</SharedBorderRowCell>}
        </>
      )}
    </SharedBorderRow>
    {(waited || handoff === "ready") && <span role="status" className="sr-only">{handoff === "ready" ? labels.resume : copyOutcome && labels[copyOutcome]}</span>}
  </>);
  return { element, prepare, take, defer, holdsUnsettledText, physicalPress, keyboardRelease };
}
