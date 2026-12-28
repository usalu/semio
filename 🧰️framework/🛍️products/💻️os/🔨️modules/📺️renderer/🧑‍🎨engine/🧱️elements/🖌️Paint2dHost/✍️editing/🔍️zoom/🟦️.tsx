/** 🔍️ The React side of the zoom tool: click zooms in, Alt-click zooms out, a dragged rectangle is zoomed to, and Enter,
 * Alt+Enter, arrows and Shift+arrows do the same by keyboard. The camera math is `🗺️surface/🎨️paint/🔍️zoom/🟦️.ts`. */
import { useEffect, useRef, useState, type KeyboardEvent, type PointerEvent, type RefObject, type WheelEvent } from "../../../⚛️react-port/🟦️.ts";
import { useTranslation, sharedBorderlessBoxProps } from "@semio-tech/ui-react";
import { dragZoom, pressZoom, releaseZoom, zoomKey, zoomMarquee, type ZoomCamera, type ZoomDrag, type ZoomPoint, type ZoomRect } from "../../../../../../../../../🔨️modules/🗺️surface/🎨️paint/🔍️zoom/🟦️.ts";
import { keyboardCameraStep } from "../⌨️keyboard/🟦️.ts";
import { canvasSpaceHeldV1 } from "../../../📐️Canvas2dHost/🧭️navigation/🟦️.ts";
import type { ObservedCameraRefV1 } from "../../../📐️Canvas2dHost/📷️camera-math/🟦️.ts";

const labels = {
  en: { name: "Zoom", keys: "Click zooms in, Alt-click zooms out, dragging zooms to the rectangle. Enter zooms in, Alt and Enter zoom out, arrows move the view, Shift and arrows open a zoom area that Enter zooms to, Escape drops it." },
  de: { name: "Zoom", keys: "Klicken vergrößert, Alt-Klick verkleinert, Ziehen vergrößert auf das Rechteck. Eingabe vergrößert, Alt und Eingabe verkleinern, Pfeiltasten verschieben die Ansicht, Umschalt und Pfeiltasten öffnen einen Zoombereich, auf den Eingabe vergrößert, Escape verwirft ihn." },
} as const;

type Gesture = Readonly<{ pointerId: number }> & Readonly<{ drag: ZoomDrag } | { pan: ZoomPoint }>;

export function ZoomOverlay({ camera, container, onCameraChange, onWheel }: {
  readonly camera: ObservedCameraRefV1;
  readonly container: RefObject<HTMLDivElement | null>;
  /** 📷️ Shows a camera at once; `ended` publishes it. */
  readonly onCameraChange: (next: ZoomCamera, ended: boolean) => void;
  readonly onWheel: (event: WheelEvent<HTMLDivElement>) => void;
}) {
  const { i18n } = useTranslation();
  const language = i18n.resolvedLanguage?.split("-")[0];
  const locale = language === "en" || language === "de" ? language : undefined;
  const gesture = useRef<Gesture | null>(null);
  const keyRect = useRef<ZoomRect | null>(null);
  const [marquee, setMarquee] = useState<ZoomRect | null>(null);
  const [announcement, setAnnouncement] = useState("");

  const settle = useRef<() => void>(() => {});
  settle.current = () => {
    const active = gesture.current;
    gesture.current = null;
    if (active && "pan" in active) onCameraChange(camera.current, true);
  };
  useEffect(() => () => settle.current(), []);

  if (!locale) return null;
  const text = labels[locale];
  const area = () => container.current?.getBoundingClientRect();
  const pointOf = (event: PointerEvent<HTMLDivElement>): ZoomPoint => {
    const bounds = area();
    return [event.clientX - (bounds?.left ?? 0), event.clientY - (bounds?.top ?? 0)];
  };
  const reset = () => {
    settle.current();
    keyRect.current = null;
    setMarquee(null);
  };

  const down = (event: PointerEvent<HTMLDivElement>) => {
    if (gesture.current || (event.button !== 0 && event.button !== 1)) return;
    event.preventDefault();
    event.stopPropagation();
    event.currentTarget.focus();
    event.currentTarget.setPointerCapture(event.pointerId);
    reset();
    const at = pointOf(event);
    gesture.current = event.button === 1 || canvasSpaceHeldV1(event.currentTarget) ? { pointerId: event.pointerId, pan: at } : { pointerId: event.pointerId, drag: pressZoom(at, event.altKey) };
  };
  const move = (event: PointerEvent<HTMLDivElement>) => {
    const active = gesture.current;
    if (!active || active.pointerId !== event.pointerId) return;
    const at = pointOf(event);
    if ("pan" in active) {
      const view = camera.current;
      gesture.current = { pointerId: active.pointerId, pan: at };
      onCameraChange({ x: view.x - (at[0] - active.pan[0]) / view.zoom, y: view.y - (at[1] - active.pan[1]) / view.zoom, zoom: view.zoom }, false);
      return;
    }
    const drag = dragZoom(active.drag, at);
    gesture.current = { pointerId: active.pointerId, drag };
    setMarquee(zoomMarquee(drag));
  };
  const up = (event: PointerEvent<HTMLDivElement>) => {
    const active = gesture.current, bounds = area();
    if (!active || active.pointerId !== event.pointerId) return;
    move(event);
    const finished = gesture.current!;
    gesture.current = null;
    reset();
    if (event.currentTarget.hasPointerCapture(event.pointerId)) event.currentTarget.releasePointerCapture(event.pointerId);
    if ("pan" in finished) { onCameraChange(camera.current, true); return; }
    if (!bounds) return;
    const next = releaseZoom(finished.drag, camera.current, bounds, pointOf(event));
    onCameraChange(next, true);
    setAnnouncement(`${text.name} ${Math.round(next.zoom * 100)} %`);
  };
  const cancel = (event: PointerEvent<HTMLDivElement>) => {
    if (gesture.current?.pointerId === event.pointerId) reset();
  };
  const keyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const bounds = area();
    if (event.ctrlKey || event.metaKey || !bounds) return;
    const handled = () => { event.preventDefault(); event.stopPropagation(); };
    if (event.key === "Escape" && gesture.current) { handled(); reset(); return; }
    const result = zoomKey(keyRect.current, camera.current, bounds, event.key, { shift: event.shiftKey, alt: event.altKey }, locale);
    if (result.kind === "ignored") {
      const step = event.altKey ? null : keyboardCameraStep(camera.current, event.key);
      if (step) { handled(); onCameraChange(step, true); }
      return;
    }
    handled();
    if (event.repeat && event.key === "Enter") return;
    keyRect.current = result.rect;
    setMarquee(result.rect);
    setAnnouncement(result.announcement);
    if (result.kind === "camera") onCameraChange(result.camera, true);
  };

  return <>
    {marquee && <div aria-hidden="true" data-paint2d-zoom-area="" className="pointer-events-none absolute z-30 border border-dashed border-accent" style={{ left: marquee[0], top: marquee[1], width: marquee[2], height: marquee[3] }} />}
    <div tabIndex={0} role="application" aria-label={text.name} aria-description={text.keys} data-paint2d-zoom="" {...sharedBorderlessBoxProps} className="absolute inset-0 z-30 touch-none outline-none cursor-zoom-in"
      onPointerDown={down} onPointerMove={move} onPointerUp={up} onPointerCancel={cancel} onLostPointerCapture={cancel} onBlur={reset} onWheel={onWheel} onKeyDown={keyDown} />
    <p role="status" aria-live="polite" className="sr-only">{announcement}</p>
  </>;
}
