/** ✏️ A temporary, keyboard-accessible 3D ground drawing surface. */
import { useEffect, useId, useLayoutEffect, useMemo, useRef, useState, type PointerEvent as ReactPointerEvent, type ReactElement } from "react";
import { formatNumber, type Language } from "@teaching/staffage";
import type { ModelViewer } from "../../../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/🟦️.ts";
import type { Placement } from "../../../../💾️persistence/🟦️.ts";
import { newMatrices, viewerProjection } from "../../../../🧊️spatial/🌊️projection/🟦️.ts";
import { groundAtClient } from "../🟦️.ts";

type Point = { readonly xM: number; readonly zM: number };
type Gesture = { readonly id: number; readonly x: number; readonly y: number; readonly camera: string; moved: boolean };

/** 🖊️ Collects distinct ground taps or keyboard cursor points until drawing ends. */
export function DrawSurface(props: { readonly viewer: ModelViewer; readonly canvas: HTMLCanvasElement; readonly host: HTMLElement; readonly placement: Placement; readonly lengthM: number; readonly depthM: number; readonly language: Language; readonly onAdd: (placement: Placement, point: Point) => void; readonly onDone: () => void }): ReactElement {
  const latest = useRef(props); latest.current = props;
  const surface = useRef<HTMLDivElement>(null);
  const description = useId();
  const matrices = useMemo(newMatrices, []);
  const initial = props.placement.path?.[props.placement.path.length - 1] ?? props.placement;
  const [cursor, setCursor] = useState<Point>({ xM: initial.xM, zM: initial.zM });
  const current = useRef(cursor); current.current = cursor;
  const lastAdded = useRef<Point>({ xM: initial.xM, zM: initial.zM });
  const [projected, setProjected] = useState<{ readonly x: number; readonly y: number } | null>(null);
  const [message, setMessage] = useState("");
  const [warning, setWarning] = useState(false);
  useEffect(() => { const last = props.placement.path?.[props.placement.path.length - 1] ?? props.placement; lastAdded.current = { xM: last.xM, zM: last.zM }; }, [props.placement.path, props.placement.xM, props.placement.zM]);
  const pointers = useRef(new Set<number>());
  const gesture = useRef<Gesture | null>(null);
  const blocked = useRef(false);
  const bounded = (point: Point): Point => ({ xM: Math.max(0, Math.min(latest.current.lengthM, point.xM)), zM: Math.max(-latest.current.depthM / 2, Math.min(latest.current.depthM / 2, point.zM)) });
  const project = (): void => {
    const p = latest.current, projection = viewerProjection(p.viewer, p.canvas, matrices), out: [number, number] = [0, 0];
    const at = current.current;
    if (projection === null || !projection.project({ x: at.xM, y: 0, z: at.zM }, out)) return setProjected(null);
    setProjected((previous) => previous !== null && Math.abs(previous.x - out[0]) < 0.01 && Math.abs(previous.y - out[1]) < 0.01 ? previous : { x: out[0], y: out[1] });
  };
  useLayoutEffect(() => { surface.current?.focus({ preventScroll: true }); project(); }, []);
  useLayoutEffect(project, [cursor]);
  useEffect(() => {
    const stop = props.viewer.on("camera", () => { if (gesture.current !== null && JSON.stringify(props.viewer.getCamera()) !== gesture.current.camera) { gesture.current = null; blocked.current = true; } project(); });
    const observer = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(project); observer?.observe(props.host);
    return () => { stop(); observer?.disconnect(); };
  }, [props.viewer, props.host]);
  const ground = (event: ReactPointerEvent): Point | null => {
    const p = latest.current, rect = p.canvas.getBoundingClientRect();
    const point = groundAtClient(p.viewer.getCamera(), rect, event.clientX, event.clientY);
    return point === null ? null : bounded(point);
  };
  const add = (point: Point): void => {
    const p = latest.current, next = bounded(point);
    current.current = next; setCursor(next); setWarning(false);
    if (lastAdded.current.xM === next.xM && lastAdded.current.zM === next.zM) { setMessage(p.language === "de" ? "Der Wegpunkt liegt bereits hier." : "A waypoint is already here."); return; }
    lastAdded.current = next; p.onAdd(p.placement, next); setMessage(p.language === "de" ? "Wegpunkt hinzugefügt." : "Waypoint added.");
  };
  const fail = (): void => { setWarning(true); setMessage(latest.current.language === "de" ? "Boden nicht erreichbar. Kamera ändern oder Pfeiltasten verwenden." : "Ground unavailable. Change the camera or use arrow keys."); };
  return <div ref={surface} tabIndex={0} role="group" aria-label={props.language === "de" ? "Weg auf 3D-Boden zeichnen" : "Draw path on 3D ground"} aria-describedby={description} data-model-draw="" className="absolute inset-0 z-30 cursor-crosshair touch-none focus-visible:outline-2 focus-visible:outline-current"
    onKeyDown={(event) => {
      if (event.key === "Escape") { event.preventDefault(); event.stopPropagation(); props.onDone(); return; }
      if (event.key === "Enter" || event.key === " ") { event.preventDefault(); event.stopPropagation(); add(current.current); return; }
      const step = event.shiftKey ? 1 : 0.1;
      const delta = event.key === "ArrowLeft" ? [-step, 0] : event.key === "ArrowRight" ? [step, 0] : event.key === "ArrowUp" ? [0, step] : event.key === "ArrowDown" ? [0, -step] : null;
      if (delta !== null) { event.preventDefault(); event.stopPropagation(); const next = bounded({ xM: current.current.xM + delta[0]!, zM: current.current.zM + delta[1]! }); current.current = next; setCursor(next); setWarning(false); setMessage(props.language === "de" ? `Vorn ${formatNumber(next.xM, 2, props.language)}, seitlich ${formatNumber(next.zM, 2, props.language)} Meter.` : `Ahead ${formatNumber(next.xM, 2, props.language)}, sideways ${formatNumber(next.zM, 2, props.language)} metres.`); }
    }}
    onPointerDown={(event) => { if (event.button !== 0) return; event.preventDefault(); event.stopPropagation(); surface.current?.focus({ preventScroll: true }); pointers.current.add(event.pointerId); try { event.currentTarget.setPointerCapture?.(event.pointerId); } catch { pointers.current.delete(event.pointerId); return; } if (pointers.current.size !== 1) { blocked.current = true; gesture.current = null; return; } blocked.current = false; gesture.current = { id: event.pointerId, x: event.clientX, y: event.clientY, camera: JSON.stringify(props.viewer.getCamera()), moved: false }; }}
    onPointerMove={(event) => { const currentGesture = gesture.current; if (currentGesture?.id === event.pointerId && Math.hypot(event.clientX - currentGesture.x, event.clientY - currentGesture.y) > 8) currentGesture.moved = true; }}
    onPointerUp={(event) => { const currentGesture = gesture.current; pointers.current.delete(event.pointerId); if (currentGesture?.id === event.pointerId) { gesture.current = null; if (!blocked.current && !currentGesture.moved) { const point = ground(event); if (point === null) fail(); else add(point); } } if (pointers.current.size === 0) blocked.current = false; }}
    onPointerCancel={(event) => { pointers.current.delete(event.pointerId); if (gesture.current?.id === event.pointerId) gesture.current = null; if (pointers.current.size === 0) blocked.current = false; }}
    onLostPointerCapture={(event) => { pointers.current.delete(event.pointerId); if (gesture.current?.id === event.pointerId) gesture.current = null; if (pointers.current.size === 0) blocked.current = false; }}>
    {projected === null ? null : <span aria-hidden="true" className="pointer-events-none absolute h-5 w-5 -translate-x-1/2 -translate-y-1/2 rounded-full border-2 border-current bg-background" style={{ left: projected.x, top: projected.y }} />}
    <span id={description} className="sr-only">{props.language === "de" ? "Klicken oder tippen, um Wegpunkte hinzuzufügen. Pfeiltasten bewegen den Cursor, Eingabe fügt hinzu, Escape beendet." : "Click or tap to add waypoints. Arrow keys move the cursor, Enter adds, Escape finishes."}</span>
    <span role="status" aria-live="polite" className={warning ? "pointer-events-none absolute bottom-2 left-2 right-2 bg-background p-2 text-sm text-foreground" : "sr-only"}>{message}</span>
  </div>;
}
