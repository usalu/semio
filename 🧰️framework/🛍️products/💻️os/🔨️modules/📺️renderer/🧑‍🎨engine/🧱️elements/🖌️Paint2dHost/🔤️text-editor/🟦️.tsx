/** 🔤️ A visible on-canvas text field over any painted canvas: the scene publishes a `TextOverlay`, the native textarea paints the
 * draft, owns caret, selection, clipboard, undo and composition, and commits on leaving or mod+Enter. */
import { useEffect, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { textOverlayPlacement, TextOverlaySession, type TextOverlay, type TextOverlayEvent } from "@semio-tech/framework";
import { textEditorBox } from "./📐️box/🟦️.ts";

export function Paint2dTextEditor({ published, camera, viewportWidth, viewportHeight, surface, onDispatch }: {
  readonly published: TextOverlay | null;
  readonly camera: { readonly x: number; readonly y: number; readonly zoom: number };
  readonly viewportWidth: number;
  readonly viewportHeight: number;
  readonly surface: { readonly current: HTMLElement | null };
  readonly onDispatch: (action: string, args: Record<string, unknown>) => void;
}) {
  const session = useRef(new TextOverlaySession());
  const field = useRef<HTMLTextAreaElement>(null);
  const draft = useRef("");
  const composing = useRef(false);
  const mounted = useRef(true);
  const [shown, setShown] = useState<TextOverlay | null>(null);
  const [value, setValue] = useState("");
  const send = useRef((_events: readonly TextOverlayEvent[]) => {});
  send.current = events => {
    for (const { action, ...args } of events) onDispatch(action, args);
  };
  const end = useRef((events: readonly TextOverlayEvent[]) => {
    send.current(events);
    setShown(session.current.overlay);
  });
  const commit = useRef(() => {
    if (field.current) send.current(session.current.input(field.current.value));
    end.current(session.current.commit());
  });

  useEffect(() => {
    const open = session.current.overlay;
    const keepDraft = composing.current && open && published && open.id === published.id && !published.closing && (open.revision ?? 0) === (published.revision ?? 0);
    if (open && (open.id !== published?.id || published?.closing)) send.current(session.current.input(draft.current));
    end.current(session.current.sync(published));
    if (!keepDraft) { draft.current = session.current.value ?? ""; composing.current = false; }
    setValue(draft.current);
  }, [published]);

  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
      queueMicrotask(() => { if (!mounted.current) { send.current(session.current.input(draft.current)); send.current(session.current.commit()); } });
    };
  }, []);

  useEffect(() => {
    if (!shown?.id) return;
    field.current?.focus({ preventScroll: true });
    field.current?.select();
    const onPointerDown = (event: PointerEvent) => {
      if (event.target === field.current) return;
      if (event.target instanceof Node && surface.current?.contains(event.target)) {
        event.preventDefault();
        event.stopPropagation();
      }
      commit.current();
    };
    document.addEventListener("pointerdown", onPointerDown, true);
    return () => document.removeEventListener("pointerdown", onPointerDown, true);
  }, [shown?.id, surface]);

  if (!shown) return null;
  const [a, b, c, d, e, f] = textOverlayPlacement(shown, camera, { width: viewportWidth, height: viewportHeight });
  const box = textEditorBox(value, shown.style.align, shown.width);
  const [red, green, blue, alpha] = shown.style.color;
  const report = (element: HTMLTextAreaElement) => {
    send.current(session.current.input(element.value));
    draft.current = session.current.value ?? element.value;
    setValue(draft.current);
  };
  const close = (events: readonly TextOverlayEvent[]) => {
    end.current(events);
    surface.current?.focus({ preventScroll: true });
  };
  return (
    <textarea
      key={shown.id}
      ref={field}
      data-canvas-text-editor=""
      aria-label={shown.label}
      aria-keyshortcuts="Control+Enter Meta+Enter Escape"
      value={value}
      rows={box.rows}
      cols={box.columns}
      wrap={box.width === null ? "off" : "soft"}
      spellCheck={false}
      className="absolute left-0 top-0 z-40 m-0 resize-none overflow-hidden border-0 bg-transparent p-0 outline outline-1 outline-ring"
      style={{
        transformOrigin: "0 0",
        transform: `matrix(${a}, ${b}, ${c}, ${d}, ${e}, ${f}) translateX(${-100 * box.shift}%)`,
        width: box.width === null ? undefined : `${box.width}px`,
        fontFamily: shown.style.fontFamily,
        fontStyle: shown.style.italic ? "italic" : "normal",
        fontWeight: shown.style.bold ? 700 : 400,
        fontSize: `${shown.style.fontSize}px`,
        lineHeight: shown.style.lineHeight,
        letterSpacing: `${shown.style.letterSpacing}px`,
        textAlign: shown.style.align,
        color: `rgba(${red * 255}, ${green * 255}, ${blue * 255}, ${alpha})`,
      }}
      onChange={event => {
        draft.current = event.currentTarget.value;
        setValue(draft.current);
        if ((event.nativeEvent as InputEvent).isComposing) composing.current = true;
        else report(event.currentTarget);
      }}
      onCompositionStart={() => { composing.current = true; }}
      onCompositionEnd={event => { composing.current = false; report(event.currentTarget); }}
      onKeyDown={event => {
        event.stopPropagation();
        if (event.nativeEvent.isComposing) return;
        if (event.key === "Escape") {
          event.preventDefault();
          close(session.current.escape());
        } else if (event.key === "Enter" && (event.metaKey || event.ctrlKey)) {
          event.preventDefault();
        commit.current();
        surface.current?.focus({ preventScroll: true });
        }
      }}
      onBlur={event => {
        if (document.activeElement !== event.currentTarget) commit.current();
      }}
      onContextMenu={event => event.stopPropagation()}
      onPointerDown={event => event.stopPropagation()}
    />
  );
}
