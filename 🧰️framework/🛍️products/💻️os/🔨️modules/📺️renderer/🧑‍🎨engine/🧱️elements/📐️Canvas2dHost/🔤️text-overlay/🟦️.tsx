/** 🔤️ The DOM field of the canvas text overlay: an unpainted native textarea owns composition, clipboard and undo; caret, selection, pointer and line keys follow the engine lines the canvas paints. */
import { useEffect, useMemo, useRef, useState, type MouseEvent as ReactMouseEvent } from "../../⚛️react-port/🟦️.ts";
import { usePrefersReducedMotion } from "../../⏯️tool-run-trace/🟦️.tsx";
import { canvasMetaValueV1 } from "../🧾️meta/🟦️.ts";
import { parseTextOverlay, textOverlayAdmits, textOverlayCaret, textOverlayCaretSegment, textOverlayLine, textOverlayLineBounds, textOverlayOffsetAt, textOverlayPlacement, textOverlaySelectionPieces, TextOverlaySession, textOverlayVertical, type TextOverlay, type TextOverlayEvent, type TextOverlayLine } from "@semio-tech/framework";

const admittedOverlays = new WeakMap<object, TextOverlay | null>();

/** 🔎️ Reads the first text edit from cached picture metadata and admits its exact retained payload once. */
export function parseCanvas2dTextOverlay(layersJson: string | undefined): TextOverlay | null {
  const value = canvasMetaValueV1<unknown>(layersJson, "textEdit");
  if (value === null || typeof value !== "object") return null;
  const known = admittedOverlays.get(value);
  if (known !== undefined) return known;
  const overlay = parseTextOverlay(value);
  admittedOverlays.set(value, overlay);
  return overlay;
}

const BLINK_MILLISECONDS = 530;

/** 💡️ Whether the caret is lit: it shows as soon as it moves, then blinks, and holds still under reduced motion. */
function useCaretBlink(position: string): boolean {
  const still = usePrefersReducedMotion();
  const [lit, setLit] = useState(true);
  useEffect(() => {
    setLit(true);
    if (still) return;
    const timer = setInterval(() => setLit((value) => !value), BLINK_MILLISECONDS);
    return () => clearInterval(timer);
  }, [position, still]);
  return still || lit;
}

/** 📦️ The local box the engine lines cover, with half an em of room to click behind the longest line. */
function linesBox(lines: readonly TextOverlayLine[], fontSize: number): { left: number; width: number; height: number } {
  let left = Infinity, right = -Infinity;
  for (const line of lines) for (const stop of line.stops) { left = Math.min(left, stop.x); right = Math.max(right, stop.x); }
  const bottom = lines[lines.length - 1];
  return { left: left === Infinity ? 0 : left, width: (left === Infinity ? 0 : right - left) + fontSize / 2, height: bottom ? bottom.top + bottom.height : fontSize };
}

/** 🔷️ The corners of one piece as an SVG point list. */
const points = (piece: readonly (readonly [number, number])[]): string => piece.map(([x, y]) => `${x},${y}`).join(" ");

/** 🔠️ The word, or for a third press the paragraph, around a UTF-16 offset. */
function pressedRange(value: string, offset: number, presses: number): [number, number] {
  if (presses > 2) {
    const end = value.indexOf("\n", offset);
    return [offset === 0 ? 0 : value.lastIndexOf("\n", offset - 1) + 1, end < 0 ? value.length : end];
  }
  for (const part of new Intl.Segmenter(undefined, { granularity: "word" }).segment(value)) {
    if (offset < part.index + part.segment.length) return [part.index, part.index + part.segment.length];
  }
  return [value.length, value.length];
}

/** 🖊️ Mounts the field while the scene publishes an edit; Escape, mod+Enter, leaving the field and a press outside it all end the session. */
export function Canvas2dTextOverlay({ published, camera, viewportWidth, viewportHeight, surface, onDispatch, prepareTyped, takeTyped, deferTyped, holdsUnsettledText }: {
  readonly published: TextOverlay | null;
  readonly camera: { readonly x: number; readonly y: number; readonly zoom: number };
  readonly viewportWidth: number;
  readonly viewportHeight: number;
  readonly surface: { readonly current: HTMLElement | null };
  readonly onDispatch: (action: string, args: Record<string, unknown>) => void;
  /** 🎯️ Whether the delayed editor still owns the pending text and focus. */
  readonly prepareTyped?: () => boolean;
  /** ⌨️ Hands over what was typed before this editor arrived. */
  readonly takeTyped?: (accept?: (typed: string) => boolean) => string;
  /** 🫴️ Holds focus with the pending input until its composition can be handed to this edit. */
  readonly deferTyped?: (id: string, resume: () => void) => (() => void) | undefined;
  /** 👀️ Whether the source already owns unsettled input as an editor is first published. */
  readonly holdsUnsettledText?: () => boolean;
}) {
  const session = useRef(new TextOverlaySession());
  const field = useRef<HTMLTextAreaElement>(null);
  const mounted = useRef(true);
  const [shown, setShown] = useState<TextOverlay | null>(null);
  const [waitingTyped, setWaitingTyped] = useState(false);
  const awaitingHandoff = useRef<string | undefined>(undefined);
  const [selection, setSelection] = useState<readonly [number, number, boolean]>([0, 0, false]);
  const drag = useRef<number | null>(null);
  const activePointer = useRef<number | null>(null);
  const composing = useRef(false);
  const hit = useRef<SVGGElement>(null);
  const goal = useRef<number | null>(null);
  const send = useRef((_events: readonly TextOverlayEvent[]) => {});
  send.current = (events) => {
    for (const { action, ...args } of events) onDispatch(action, args);
  };
  const end = useRef((events: readonly TextOverlayEvent[]) => {
    send.current(events);
    setShown(session.current.overlay);
  });

  useEffect(() => {
    const activeId = session.current.overlay?.id;
    const previousHandoff = awaitingHandoff.current;
    if (activeId !== published?.id) {
      awaitingHandoff.current = holdsUnsettledText?.() ? published?.id : undefined;
    }
    end.current(session.current.sync(published, previousHandoff));
    const element = field.current, value = session.current.value;
    if (!element || value === null || element.value === value || element.dataset.overlay !== published?.id) return;
    const [anchor, head] = session.current.selection;
    element.value = value;
    element.setSelectionRange(Math.min(anchor, head), Math.max(anchor, head), head < anchor ? "backward" : "forward");
    read();
  }, [holdsUnsettledText, published]);

  /** 🔦️ Records the field's selection for the drawn caret and for what the session reports. */
  const track = (element: HTMLTextAreaElement) => {
    const backward = element.selectionDirection === "backward";
    session.current.select(backward ? element.selectionEnd : element.selectionStart, backward ? element.selectionStart : element.selectionEnd);
  };
  const read = () => {
    const element = field.current;
    if (!element) return;
    track(element);
    setSelection([element.selectionStart, element.selectionEnd, element.selectionDirection === "backward"]);
  };

  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
      queueMicrotask(() => { if (!mounted.current) send.current(session.current.sync(null, awaitingHandoff.current)); });
    };
  }, []);

  useEffect(() => {
    if (!shown?.id) return;
    const id = shown.id;
    const accept = () => {
      const current = session.current.overlay;
      const element = field.current;
      if (current?.id !== id || element?.dataset.overlay !== id) return;
      awaitingHandoff.current = undefined;
      setWaitingTyped(false);
      if (prepareTyped?.() ?? true) {
        element.focus({ preventScroll: true });
        if (current.live) element.setSelectionRange(element.value.length, element.value.length);
        else element.select();
        const typed = takeTyped?.((value) => {
          const next = element.value.slice(0, element.selectionStart) + value + element.value.slice(element.selectionEnd);
          if (textOverlayAdmits(current.limit, next)) return true;
          send.current(session.current.refuse());
          return false;
        }) ?? "";
        if (typed) {
          element.setRangeText(typed, element.selectionStart, element.selectionEnd, "end");
          track(element);
          send.current(session.current.input(element.value));
        }
      }
      read();
    };
    const releaseTyped = deferTyped?.(id, accept);
    if (releaseTyped) {
      awaitingHandoff.current = id;
      setWaitingTyped(true);
    } else accept();
    const onPointerDown = (event: PointerEvent) => {
      if (event.target === field.current || (event.target instanceof Node && (hit.current?.contains(event.target) || surface.current?.querySelector("[data-text-ahead-frame]")?.contains(event.target)))) return;
      if (event.target instanceof Node && surface.current?.contains(event.target)) {
        event.preventDefault();
        event.stopPropagation();
      }
      end.current(session.current.commit());
    };
    document.addEventListener("pointerdown", onPointerDown, true);
    return () => {
      releaseTyped?.();
      document.removeEventListener("pointerdown", onPointerDown, true);
    };
  }, [shown?.id, surface]);

  useEffect(() => {
    const element = field.current;
    if (!element) return;
    const forward = (event: WheelEvent) => {
      const canvas = surface.current?.querySelector("canvas");
      if (!canvas) return;
      event.preventDefault();
      event.stopPropagation();
      canvas.dispatchEvent(new WheelEvent("wheel", event));
    };
    element.addEventListener("wheel", forward, { passive: false });
    return () => element.removeEventListener("wheel", forward);
  }, [shown?.id, surface]);

  useEffect(() => { activePointer.current = null; drag.current = null; composing.current = false; }, [shown?.id]);

  const lit = useCaretBlink(`${shown?.id}:${selection.join(":")}`);
  const geometry = useMemo(() => {
    const lines = shown?.lines ?? [];
    const curved = lines.some((line) => line.stops.some((stop) => stop.frame));
    return { lines, curved, box: !curved && shown ? linesBox(lines, shown.style.fontSize) : null };
  }, [shown?.lines, shown?.style.fontSize]);

  if (!shown) return null;
  const placement = textOverlayPlacement(shown, camera, { width: viewportWidth, height: viewportHeight });
  const [a, b, c, d, e, f] = placement;
  const [red, green, blue, alpha] = shown.style.color;
  const color = `rgba(${red * 255}, ${green * 255}, ${blue * 255}, ${alpha})`;
  const { lines, curved } = geometry;
  const [start, stop, backward] = selection;
  const head = backward ? start : stop;
  const caret = textOverlayCaretSegment(lines, head);
  const box = curved ? { left: caret?.[0][0] ?? 0, top: caret?.[0][1] ?? 0, width: 1, height: shown.style.fontSize } : { ...geometry.box!, top: 0 };
  const scale = Math.hypot(a, b) || 1;
  const offsetUnder = (event: { readonly clientX: number; readonly clientY: number }, cluster = false): number => {
    const rect = surface.current?.getBoundingClientRect();
    const x = event.clientX - (rect?.left ?? 0) - e, y = event.clientY - (rect?.top ?? 0) - f;
    const determinant = a * d - b * c || 1;
    return textOverlayOffsetAt(lines, [(d * x - c * y) / determinant, (a * y - b * x) / determinant], cluster);
  };
  const press = (event: ReactMouseEvent) => {
    const element = field.current;
    if (!element || event.button !== 0) return;
    event.preventDefault();
    if (waitingTyped) return;
    element.focus({ preventScroll: true });
    goal.current = null;
    const offset = offsetUnder(event, event.detail > 1);
    if (event.detail > 1) {
      drag.current = null;
      select(...pressedRange(element.value, offset, event.detail));
      return;
    }
    const held = element.selectionDirection === "backward" ? element.selectionEnd : element.selectionStart;
    drag.current = event.shiftKey ? held : offset;
    select(drag.current, offset);
  };
  const pull = (event: ReactMouseEvent) => {
    if (drag.current !== null && event.buttons & 1) select(drag.current, offsetUnder(event));
  };
  const release = () => { drag.current = null; };
  /** 📏️ Reports the typed value; one beyond the limit is put back as it was and reported as refused. */
  const report = (element: HTMLTextAreaElement) => {
    goal.current = null;
    track(element);
    send.current(session.current.input(element.value));
    const kept = session.current.value;
    if (kept !== null && element.value !== kept) {
      const at = Math.max(0, Math.min(kept.length, element.selectionEnd - (element.value.length - kept.length)));
      element.value = kept;
      element.setSelectionRange(at, at);
    }
    read();
  };
  /** 📋️ Turns a paste or drop that does not fit away before the field takes it, so native undo stays as it was. */
  const admit = (event: { readonly currentTarget: HTMLTextAreaElement; preventDefault: () => void }, data: DataTransfer | null) => {
    const element = event.currentTarget, added = data?.getData("text") ?? "";
    if (textOverlayAdmits(shown.limit, element.value.slice(0, element.selectionStart) + added + element.value.slice(element.selectionEnd))) return;
    event.preventDefault();
    send.current(session.current.refuse());
  };
  const select = (anchor: number, to: number) => {
    field.current?.setSelectionRange(Math.min(anchor, to), Math.max(anchor, to), to < anchor ? "backward" : "forward");
    read();
  };
  /** ↕️ Vertical and line-end keys follow the engine lines while they describe the typed value. */
  const moveByLine = (event: { readonly key: string; readonly shiftKey: boolean; readonly metaKey: boolean; readonly ctrlKey: boolean; readonly altKey: boolean; preventDefault: () => void }) => {
    const element = field.current;
    const last = lines[lines.length - 1];
    if (!element) return;
    if (event.metaKey || event.ctrlKey || event.altKey) {
      if (["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "Home", "End", "PageUp", "PageDown"].includes(event.key)) goal.current = null;
      return;
    }
    if (shown.value !== element.value || last?.stops[last.stops.length - 1]?.offset !== element.value.length) {
      goal.current = null;
      return;
    }
    const from = element.selectionDirection === "backward" ? element.selectionStart : element.selectionEnd;
    const anchor = element.selectionDirection === "backward" ? element.selectionEnd : element.selectionStart;
    let to: number;
    if (event.key === "ArrowUp" || event.key === "ArrowDown") {
      goal.current ??= textOverlayCaret(lines, from)?.x ?? 0;
      to = textOverlayVertical(lines, from, event.key === "ArrowUp" ? -1 : 1, goal.current);
    } else if (event.key === "Home" || event.key === "End") {
      goal.current = null;
      to = textOverlayLineBounds(lines, textOverlayLine(lines, from))[event.key === "Home" ? 0 : 1];
    } else {
      goal.current = null;
      return;
    }
    event.preventDefault();
    select(event.shiftKey ? anchor : to, to);
  };
  const matrix = `matrix(${a}, ${b}, ${c}, ${d}, ${e}, ${f})`;
  const layer = { position: "absolute", left: 0, top: 0, overflow: "visible", pointerEvents: "none", transformOrigin: "0 0", transform: matrix } as const;
  return (
    <>
      <svg aria-hidden="true" data-canvas-text-caret="" width={1} height={1} style={layer}>
        {!curved && <rect x={box.left} y={0} width={box.width} height={box.height} fill="none" stroke="Highlight" strokeWidth={1 / scale} />}
        {textOverlaySelectionPieces(lines, start, stop).map((piece, index) => <polygon key={index} data-selection="" points={points(piece)} fill="Highlight" fillOpacity={0.35} />)}
        {caret && lit && start === stop && <line data-caret="" x1={caret[0][0]} y1={caret[0][1]} x2={caret[1][0]} y2={caret[1][1]} stroke={color} strokeWidth={1.5 / scale} />}
        {curved && <g ref={hit} data-text-hit="" fill="transparent" stroke="transparent" strokeWidth={shown.style.fontSize / 2} style={{ pointerEvents: "all", cursor: "text", touchAction: "none" }} onMouseDown={press} onMouseMove={pull} onMouseUp={release}
          onPointerDown={(event) => {
            if (event.pointerType === "mouse" || activePointer.current !== null || event.button !== 0) return;
            activePointer.current = event.pointerId;
            press(event);
            try { event.currentTarget.setPointerCapture?.(event.pointerId); } catch {}
          }}
          onPointerMove={(event) => { if (activePointer.current === event.pointerId) pull(event); }}
          onPointerUp={(event) => {
            if (activePointer.current !== event.pointerId) return;
            if (drag.current !== null) select(drag.current, offsetUnder(event));
            activePointer.current = null;release();
          }}
          onPointerCancel={(event) => { if (activePointer.current === event.pointerId) { activePointer.current = null;release(); } }}
          onLostPointerCapture={(event) => { if (activePointer.current === event.pointerId) { activePointer.current = null;release(); } }}>
          {textOverlaySelectionPieces(lines, 0, Number.MAX_SAFE_INTEGER).map((piece, index) => <polygon key={index} points={points(piece)} />)}
        </g>}
      </svg>
      <textarea
        key={shown.id}
        ref={field}
        data-canvas-text-overlay=""
        data-overlay={shown.id}
        aria-label={shown.label}
        tabIndex={waitingTyped ? -1 : undefined}
        defaultValue={session.current.value ?? shown.value}
        wrap="off"
        spellCheck={false}
        style={{
          position: "absolute",
          left: 0,
          top: 0,
          transformOrigin: "0 0",
          transform: `${matrix} translate(${box.left}px, ${box.top}px)`,
          pointerEvents: curved ? "none" : "auto",
          width: `${box.width}px`,
          height: `${box.height}px`,
          fontSize: `${shown.style.fontSize}px`,
          lineHeight: shown.style.lineHeight,
          whiteSpace: "pre",
          opacity: 0,
          border: 0,
          margin: 0,
          padding: 0,
          overflow: "hidden",
          resize: "none",
          cursor: "text",
        }}
        onInput={(event) => {
          const inComposition = composing.current || (event.nativeEvent as InputEvent).isComposing;
          if (inComposition && !textOverlayAdmits(shown.limit, event.currentTarget.value)) return;
          report(event.currentTarget);
        }}
        onCompositionStart={() => { composing.current = true; }}
        onCompositionEnd={(event) => { composing.current = false; report(event.currentTarget); }}
        onPaste={(event) => admit(event, event.clipboardData)}
        onDrop={(event) => admit(event, event.dataTransfer)}
        onSelect={read}
        onKeyUp={read}
        onKeyDown={(event) => {
          event.stopPropagation();
          if (composing.current || event.nativeEvent.isComposing) return;
          if (event.key === "Escape") {
            event.preventDefault();
            end.current(session.current.escape());
            surface.current?.focus({ preventScroll: true });
          } else if (event.key === "Enter" && (event.metaKey || event.ctrlKey)) {
            event.preventDefault();
            end.current(session.current.commit());
            surface.current?.focus({ preventScroll: true });
          } else if (event.key === "Tab" && shown.live && !event.shiftKey && !event.metaKey && !event.ctrlKey && !event.altKey) {
            event.preventDefault();
            event.currentTarget.setRangeText("\t", event.currentTarget.selectionStart, event.currentTarget.selectionEnd, "end");
            report(event.currentTarget);
          } else if ((event.metaKey || event.ctrlKey) && !event.altKey && !event.shiftKey && shown.actions.chords?.some((chord) => chord.key === event.key.toLowerCase())) {
            event.preventDefault();
            track(event.currentTarget);
            send.current(session.current.chord(event.key));
          } else {
            moveByLine(event);
          }
        }}
        onMouseDown={press}
        onMouseMove={pull}
        onMouseUp={release}
        onBlur={(event) => {
          if (event.relatedTarget instanceof Node && surface.current?.querySelector("[data-text-ahead-frame]")?.contains(event.relatedTarget)) return;
          if (document.activeElement !== event.currentTarget) end.current(session.current.commit());
        }}
        onContextMenu={(event) => event.stopPropagation()}
        onPointerDown={(event) => { if (waitingTyped) event.preventDefault(); }}
        onPointerMove={(event) => event.stopPropagation()}
      />
    </>
  );
}
