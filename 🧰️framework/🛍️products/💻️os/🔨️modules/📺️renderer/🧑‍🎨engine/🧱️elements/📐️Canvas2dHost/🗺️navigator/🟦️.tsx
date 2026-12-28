/** 🗺️ The overview map of a canvas whose scene asks for it (`navigator` on a meta layer): the content, the view as a quadrilateral, pointer drags and arrow keys. */
import { useEffect, useMemo, useReducer, useRef, type KeyboardEvent as ReactKeyboardEvent, type PointerEvent as ReactPointerEvent } from "../../⚛️react-port/🟦️.ts";
import { canvas2dLayerRecords } from "@semio-tech/framework";
import { navigatorKey, navigatorLayout, navigatorPress, navigatorDrag, navigatorToMap, navigatorView, type ContentBox, type NavigatorDrag } from "../../../../../../../../🔨️modules/🖼️canvas/📷️camera/🗺️navigator/🟦️.ts";
import { SharedBorderRow } from "@semio-tech/ui-react";
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { canvasMetaValueV1 } from "../🧾️meta/🟦️.ts";
import type { CanvasLayerRecord } from "../🖍️layer-paint/🟦️.ts";
import type { ObservedCameraRefV1 } from "../📷️camera-math/🟦️.ts";
import { canvasContentBoundsV1 } from "../🧭️navigation/🟦️.ts";

const MAP = [200, 150] as const;
const PADDING = 8;
const WORDS = {
  en: "Navigator: arrow keys move the view, Home centres the drawing",
  de: "Navigator: Pfeiltasten verschieben die Ansicht, Pos1 zentriert die Zeichnung",
};

/** 🧭️ Mounts the map while the scene asks for it; it moves with the live camera. */
export function CanvasNavigatorV1({ layersJson, camera, viewport, onMove }: Readonly<{ layersJson: string | undefined; camera: ObservedCameraRefV1; viewport: { readonly width: number; readonly height: number }; onMove: (x: number, y: number) => void }>) {
  const shown = canvasMetaValueV1(layersJson, "navigator") === true;
  const content = useMemo((): ContentBox | null => {
    if (!shown) return null;
    const bounds = canvasContentBoundsV1(canvas2dLayerRecords(layersJson ?? "[]") as CanvasLayerRecord[]);
    return bounds ?? null;
  }, [shown, layersJson]);
  const [, repaint] = useReducer((turn: number) => turn + 1, 0);
  const drag = useRef<{ pointer: number; gesture: NavigatorDrag; layout: ReturnType<typeof navigatorLayout> } | null>(null);
  useEffect(() => { drag.current = null; }, [shown, camera]);
  useEffect(() => (shown ? camera.subscribe(repaint) : undefined), [shown, camera]);
  if (!shown || viewport.width <= 0 || viewport.height <= 0) return null;
  const size = [viewport.width, viewport.height] as const;
  const view = { degrees: 0, ...camera.current };
  const layout = drag.current?.layout ?? navigatorLayout(content, view, size, MAP, PADDING);
  const point = (event: ReactPointerEvent<SVGSVGElement>): [number, number] => {
    const box = event.currentTarget.getBoundingClientRect();
    return [(event.clientX - box.left) * MAP[0] / box.width, (event.clientY - box.top) * MAP[1] / box.height];
  };
  const press = (event: ReactPointerEvent<SVGSVGElement>) => {
    if (event.button !== 0 || !event.isPrimary || drag.current) return;
    event.stopPropagation();
    event.currentTarget.focus();
    event.currentTarget.setPointerCapture(event.pointerId);
    const opened = navigatorPress(layout, view, size, point(event));
    drag.current = { pointer: event.pointerId, gesture: opened.drag, layout };
    onMove(opened.camera.x, opened.camera.y);
  };
  const move = (event: ReactPointerEvent<SVGSVGElement>) => {
    if (drag.current?.pointer !== event.pointerId) return;
    event.stopPropagation();
    const next = navigatorDrag(drag.current.gesture, view, point(event));
    onMove(next.x, next.y);
  };
  const key = (event: ReactKeyboardEvent<SVGSVGElement>) => {
    if (event.defaultPrevented || event.nativeEvent.isComposing || event.altKey || event.ctrlKey || event.metaKey) return;
    const next = navigatorKey(content, view, size, event.key, event.shiftKey);
    if (!next) return;
    event.preventDefault();
    event.stopPropagation();
    onMove(next.x, next.y);
  };
  const corner = content ? navigatorToMap(layout, [content[0], content[1]]) : null;
  const finish = (event: ReactPointerEvent<SVGSVGElement>) => {
    if (drag.current?.pointer !== event.pointerId) return;
    event.stopPropagation();
    drag.current = null;
    repaint();
  };
  const locale = typeof document === "undefined" ? "" : document.documentElement.lang;
  return (
    <SharedBorderRow className="absolute end-0 z-10 w-[min(200px,45%,50cqh)] bg-background" style={{ bottom: "var(--window-frame-bottom-clearance, 0px)" }}>
      <svg className="block h-auto w-full touch-none" viewBox={`0 0 ${MAP[0]} ${MAP[1]}`} tabIndex={0} role="application" aria-label={localizedLabelTextV1(WORDS, locale)} data-slot="canvas-navigator" onPointerDown={press} onPointerMove={move} onPointerUp={finish} onPointerCancel={finish} onLostPointerCapture={finish} onKeyDown={key}>
        {content && corner ? <rect x={corner[0]} y={corner[1]} width={(content[2] - content[0]) * layout.scale} height={(content[3] - content[1]) * layout.scale} fill="var(--muted)" /> : null}
        <polygon points={navigatorView(layout, view, size).map((spot) => spot.join(",")).join(" ")} fill="none" stroke="var(--foreground)" strokeWidth={1.5} />
      </svg>
    </SharedBorderRow>
  );
}
