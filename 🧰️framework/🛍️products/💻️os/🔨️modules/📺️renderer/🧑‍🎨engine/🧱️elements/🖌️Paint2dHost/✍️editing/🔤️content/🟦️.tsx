/** 🔤️ The text and shape tools over the paint canvas, and the on-canvas text field the scene publishes. */
import { startsControlActivation } from "@semio-tech/ui/modules/dom-event-binding";
import { useEffect, useMemo, useRef, useState, type KeyboardEvent, type PointerEvent, type RefObject } from "../../../⚛️react-port/🟦️.ts";
import { parseTextOverlay } from "@semio-tech/framework";
import { useTranslation } from "@semio-tech/ui-react";
import { canvasSpaceHeldV1 } from "../../../📐️Canvas2dHost/🧭️navigation/🟦️.ts";
import type { ObservedCameraRefV1 } from "../../../📐️Canvas2dHost/📷️camera-math/🟦️.ts";
import { Paint2dTextEditor } from "../../🔤️text-editor/🟦️.tsx";
import { pixelLayers } from "../🟦️.ts";
import { canvasPoint, contentTools, screenPoint, shapeLayerArgs, shapePreviewPath, textEditId, textLayerIds, type CanvasPoint, type ShapeKind } from "./🟦️.ts";

const labels = {
  en: {
    text: "Text tool. Click to type, or move with the arrow keys and press Enter.",
    shape: "Shape tool. Drag to draw, or mark a corner with Shift and the arrow keys and press Enter.",
    cursor: "Cursor",
  },
  de: {
    text: "Textwerkzeug. Zum Schreiben klicken oder mit den Pfeiltasten bewegen und Eingabe drücken.",
    shape: "Formwerkzeug. Zum Zeichnen ziehen oder mit Umschalt und Pfeiltasten eine Ecke setzen und Eingabe drücken.",
    cursor: "Cursor",
  },
} as const;

const ARROWS: Readonly<Record<string, CanvasPoint>> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };

export function ContentEditingOverlay({ documentJson, assetExtentsJson, activeUtility, shapeKind, shapeSides, textEdit, camera, container, dispatch }: {
  readonly documentJson: string;
  readonly assetExtentsJson: string;
  readonly activeUtility: string;
  readonly shapeKind: ShapeKind;
  readonly shapeSides: number;
  readonly textEdit: unknown;
  readonly camera: ObservedCameraRefV1;
  readonly container: RefObject<HTMLDivElement | null>;
  readonly dispatch: (action: string, args?: Record<string, unknown>) => void | Promise<unknown>;
}) {
  const tool = contentTools.get(activeUtility);
  const { i18n } = useTranslation();
  const locale = i18n.resolvedLanguage?.split("-")[0] as keyof typeof labels | undefined;
  const text = locale && labels[locale];
  const [size, setSize] = useState({ width: 0, height: 0 });
  const [, setView] = useState(0);
  const [drag, setDrag] = useState<{ readonly start: CanvasPoint; readonly end: CanvasPoint } | null>(null);
  const [cursor, setCursor] = useState<CanvasPoint | null>(null);
  const [anchor, setAnchor] = useState<CanvasPoint | null>(null);
  const pointer = useRef<number | null>(null);
  const published = useMemo(() => parseTextOverlay(textEdit), [textEdit]);
  const layers = useMemo(() => { try { return pixelLayers(documentJson, assetExtentsJson); } catch { return []; } }, [documentJson, assetExtentsJson]);
  const textIds = useMemo(() => textLayerIds(documentJson), [documentJson]);

  useEffect(() => camera.subscribe(() => setView(value => value + 1)), [camera]);
  useEffect(() => {
    const host = container.current;
    if (!host) return;
    const measure = () => {
      const rect = host.getBoundingClientRect();
      setSize({ width: rect.width, height: rect.height });
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(host);
    return () => observer.disconnect();
  }, [container]);
  useEffect(() => {
    pointer.current = null;
    setDrag(null);
    setCursor(null);
    setAnchor(null);
  }, [activeUtility]);

  const pointAt = (event: PointerEvent<HTMLDivElement>): CanvasPoint => {
    const rect = event.currentTarget.getBoundingClientRect();
    return canvasPoint([event.clientX - rect.left, event.clientY - rect.top], camera.current, rect);
  };
  const commit = (start: CanvasPoint, end: CanvasPoint) => {
    if (tool === "text") void dispatch("beginTextEdit", { id: textEditId(layers, textIds, end) });
    else void dispatch("addShapeLayer", shapeLayerArgs(shapeKind, start, end));
  };
  const cancel = () => {
    pointer.current = null;
    setDrag(null);
    setAnchor(null);
  };
  const keyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const arrow = ARROWS[event.key];
    if (pointer.current !== null) {
      if (event.key === "Escape") cancel();
      if (event.key === "Escape" || arrow || startsControlActivation(event.nativeEvent)) { event.preventDefault(); event.stopPropagation(); }
      return;
    }
    const at = cursor ?? ([camera.current.x, camera.current.y] as const);
    if (arrow) {
      const step = event.altKey ? 1 : 10;
      setAnchor(event.shiftKey ? (anchor ?? at) : anchor);
      setCursor([at[0] + arrow[0] * step, at[1] + arrow[1] * step]);
    } else if (startsControlActivation(event.nativeEvent)) {
      commit(anchor ?? at, at);
      setAnchor(null);
    } else if (event.key === "Escape" && (anchor || drag)) cancel();
    else return;
    event.preventDefault();
    event.stopPropagation();
  };

  const preview = drag ?? (cursor && anchor ? { start: anchor, end: cursor } : null);
  const view = camera.current;
  const mark = cursor && screenPoint(cursor, view, size);
  return (
    <>
      {tool && text && (
        <div
          role="application"
          aria-label={text[tool]}
          tabIndex={0}
          data-content-tool={tool}
          className="absolute inset-0 z-30 touch-none cursor-crosshair outline-none focus-visible:ring-2 focus-visible:ring-ring"
          onKeyDown={keyDown}
          onPointerDown={event => {
            if (event.button !== 0 || pointer.current !== null || canvasSpaceHeldV1(event.currentTarget)) return;
            event.preventDefault();
            event.stopPropagation();
            event.currentTarget.focus({ preventScroll: true });
            event.currentTarget.setPointerCapture(event.pointerId);
            pointer.current = event.pointerId;
            const start = pointAt(event);
            setCursor(null);
            setAnchor(null);
            setDrag({ start, end: start });
          }}
          onPointerMove={event => {
            if (pointer.current !== event.pointerId) return;
            event.stopPropagation();
            const end = pointAt(event);
            setDrag(current => current && { start: current.start, end });
          }}
          onPointerUp={event => {
            if (pointer.current !== event.pointerId) return;
            event.stopPropagation();
            const end = pointAt(event);
            if (drag) commit(drag.start, end);
            cancel();
          }}
          onPointerCancel={event => { if (pointer.current === event.pointerId) cancel(); }}
          onLostPointerCapture={event => { if (pointer.current === event.pointerId) cancel(); }}
        >
          <svg aria-hidden="true" className="pointer-events-none absolute inset-0 h-full w-full text-primary">
            {tool === "shape" && preview && <path d={shapePreviewPath(shapeKind, screenPoint(preview.start, view, size), screenPoint(preview.end, view, size), shapeSides)} fill="none" stroke="currentColor" strokeDasharray="6 4" />}
            {mark && <path d={`M ${mark[0] - 8} ${mark[1]} H ${mark[0] + 8} M ${mark[0]} ${mark[1] - 8} V ${mark[1] + 8}`} stroke="currentColor" />}
          </svg>
          <span role="status" className="sr-only">{cursor ? `${text.cursor} ${Math.round(cursor[0])}, ${Math.round(cursor[1])}` : ""}</span>
        </div>
      )}
      <Paint2dTextEditor
        published={published}
        camera={view}
        viewportWidth={size.width}
        viewportHeight={size.height}
        surface={container}
        onDispatch={(action, args) => { if (action !== published?.actions.input) void dispatch(action, args); }}
      />
    </>
  );
}
