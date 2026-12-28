/** 📍️ Accessible 3D controls for the selected route's authored waypoints. */
import { useEffect, useLayoutEffect, useMemo, useRef, useState, type PointerEvent as ReactPointerEvent, type ReactElement } from "react";
import { formatNumber, type Language } from "@teaching/staffage";
import { rayOf, type ModelViewer } from "../../../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/🟦️.ts";
import type { Placement } from "../../../../💾️persistence/🟦️.ts";
import { ContextActions, targetAnchor } from "../../../../🪟️chrome/📋️context/🟦️.tsx";
import { newMatrices, viewerProjection } from "../../../../🧊️spatial/🌊️projection/🟦️.ts";
import { groundPoint } from "../🟦️.ts";

type Point = { readonly xM: number; readonly zM: number };
type Gesture = { readonly id: number; readonly index: number; readonly target: HTMLButtonElement; readonly touch: boolean; readonly origin: Point; readonly grab: Point; readonly camera: string; moved: boolean };

/** 🎚️ Projected controls and a transient, independently cancellable waypoint drag. */
export function WaypointHandles(props: { readonly viewer: ModelViewer; readonly canvas: HTMLCanvasElement; readonly host: HTMLElement; readonly placement: Placement; readonly lengthM: number; readonly depthM: number; readonly language: Language; readonly onPath: (placement: Placement, path: readonly Point[]) => void; readonly onPreview: (index: number, point: Point | null) => void }): ReactElement {
  const latest = useRef(props); latest.current = props;
  const matrices = useMemo(newMatrices, []);
  const gesture = useRef<Gesture | null>(null);
  const suppressed = useRef(new Set<number>());
  const ignoreClick = useRef(false);
  const [preview, setPreview] = useState<{ readonly index: number; readonly point: Point } | null>(null);
  const previewRef = useRef<typeof preview>(null);
  const [points, setPoints] = useState<readonly ({ readonly x: number; readonly y: number } | null)[]>([]);
  const [selected, setSelected] = useState<number | null>(null);
  const [menu, setMenu] = useState<{ readonly index: number; readonly anchor: { readonly x: number; readonly y: number }; readonly origin: HTMLButtonElement } | null>(null);
  const [message, setMessage] = useState("");
  const update = (): void => {
    const p = latest.current, projection = viewerProjection(p.viewer, p.canvas, matrices);
    const width = p.canvas.clientWidth, height = p.canvas.clientHeight;
    const next = (p.placement.path ?? []).map((point, index) => {
      const at = previewRef.current?.index === index ? previewRef.current.point : point;
      const out: [number, number] = [0, 0];
      return projection !== null && projection.project({ x: at.xM, y: 0, z: at.zM }, out) && out[0] >= 0 && out[0] <= width && out[1] >= 0 && out[1] <= height ? { x: out[0], y: out[1] } : null;
    });
    setPoints((previous) => previous.length === next.length && previous.every((point, index) => point === null ? next[index] === null : next[index] !== null && Math.abs(point.x - next[index]!.x) < 0.01 && Math.abs(point.y - next[index]!.y) < 0.01) ? previous : next);
  };
  const showPreview = (index: number, point: Point | null): void => { previewRef.current = point === null ? null : { index, point }; setPreview(previewRef.current); latest.current.onPreview(index, point); };
  const cancel = (): void => {
    const current = gesture.current;
    gesture.current = null;
    if (current !== null) {
      showPreview(current.index, null);
      try { if (current.target.hasPointerCapture?.(current.id)) current.target.releasePointerCapture(current.id); } catch {}
    }
  };
  useLayoutEffect(() => { update(); }, [props.placement, props.viewer, props.canvas, preview]);
  useEffect(() => {
    const camera = props.viewer.on("camera", () => { if (gesture.current !== null && JSON.stringify(props.viewer.getCamera()) !== gesture.current.camera) { ignoreClick.current = true; cancel(); } update(); });
    const observer = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(update);
    observer?.observe(props.host);
    update();
    return () => { camera(); observer?.disconnect(); };
  }, [props.viewer, props.host]);
  useEffect(() => { setSelected(null); setMenu(null); cancel(); }, [props.placement.id]);
  useEffect(() => {
    const down = (event: PointerEvent): void => {
      const current = gesture.current;
      if (event.pointerType !== "touch" || current === null || !current.touch || event.pointerId === current.id || !(event.target instanceof Node) || !props.host.contains(event.target)) return;
      suppressed.current.add(current.id); suppressed.current.add(event.pointerId); ignoreClick.current = true; cancel();
      event.preventDefault(); event.stopPropagation();
    };
    const block = (event: PointerEvent): void => { if (!suppressed.current.has(event.pointerId)) return; event.preventDefault(); event.stopPropagation(); if (event.type === "pointerup" || event.type === "pointercancel") suppressed.current.delete(event.pointerId); };
    window.addEventListener("pointerdown", down, true);
    window.addEventListener("pointermove", block, true);
    window.addEventListener("pointerup", block, true);
    window.addEventListener("pointercancel", block, true);
    return () => { cancel(); window.removeEventListener("pointerdown", down, true); window.removeEventListener("pointermove", block, true); window.removeEventListener("pointerup", block, true); window.removeEventListener("pointercancel", block, true); };
  }, [props.host]);
  const bounded = (point: Point): Point => ({ xM: Math.max(0, Math.min(latest.current.lengthM, point.xM)), zM: Math.max(-latest.current.depthM / 2, Math.min(latest.current.depthM / 2, point.zM)) });
  const atPointer = (event: ReactPointerEvent): Point | null => {
    const { canvas, viewer } = latest.current, rect = canvas.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return null;
    return groundPoint(rayOf(viewer.getCamera(), canvas.clientWidth / canvas.clientHeight, 2 * (event.clientX - rect.left) / rect.width - 1, 1 - 2 * (event.clientY - rect.top) / rect.height));
  };
  const commit = (index: number, point: Point): void => { const p = latest.current; p.onPath(p.placement, (p.placement.path ?? []).map((entry, i) => i === index ? bounded(point) : entry)); };
  const remove = (index: number): void => {
    const p = latest.current;
    const remaining = (p.placement.path ?? []).filter((_, i) => i !== index);
    p.onPath(p.placement, remaining); setSelected(remaining.length === 0 ? null : Math.min(index, remaining.length - 1)); setMenu(null);
    requestAnimationFrame(() => { const handles = Array.from(p.host.querySelectorAll<HTMLButtonElement>("[data-model-waypoint]:not([hidden])")); (handles[Math.min(index, handles.length - 1)] ?? p.canvas).focus({ preventScroll: true }); });
  };
  const openMenu = (index: number, element: HTMLButtonElement, anchor: { readonly x: number; readonly y: number }): void => { setSelected(index); setMenu({ index, anchor, origin: element }); };
  return <>
    {(props.placement.path ?? []).map((point, index) => {
      const projected = points[index] ?? null, displayed = preview?.index === index ? preview.point : point;
      const label = props.language === "de" ? `Wegpunkt ${index + 1}, vorn ${formatNumber(displayed.xM, 2, props.language)} Meter, seitlich ${formatNumber(displayed.zM, 2, props.language)} Meter` : `Waypoint ${index + 1}, ahead ${formatNumber(displayed.xM, 2, props.language)} metres, sideways ${formatNumber(displayed.zM, 2, props.language)} metres`;
      return <button key={`${props.placement.id}-${index}`} type="button" data-model-waypoint={index} hidden={projected === null} aria-label={label} aria-pressed={selected === index} aria-keyshortcuts="Delete Shift+F10" className="absolute z-20 flex h-11 w-11 -translate-x-1/2 -translate-y-1/2 cursor-grab touch-none items-center justify-center rounded-full bg-transparent hover:bg-current/15 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-current" style={projected === null ? undefined : { left: projected.x, top: projected.y }}
        onClick={() => { if (ignoreClick.current) { ignoreClick.current = false; return; } setSelected(index); }}
        onContextMenu={(event) => { event.preventDefault(); event.stopPropagation(); openMenu(index, event.currentTarget, event.clientX || event.clientY ? { x: event.clientX, y: event.clientY } : targetAnchor(event.currentTarget)); }}
        onKeyDown={(event) => {
          if (event.key === "ContextMenu" || (event.shiftKey && event.key === "F10")) { event.preventDefault(); event.stopPropagation(); openMenu(index, event.currentTarget, targetAnchor(event.currentTarget)); return; }
          if (event.key === "Delete") { event.preventDefault(); event.stopPropagation(); remove(index); return; }
          const step = event.shiftKey ? 1 : 0.1;
          const delta = event.key === "ArrowLeft" ? [-step, 0] : event.key === "ArrowRight" ? [step, 0] : event.key === "ArrowUp" ? [0, step] : event.key === "ArrowDown" ? [0, -step] : null;
          if (delta !== null) { event.preventDefault(); event.stopPropagation(); setSelected(index); commit(index, { xM: point.xM + delta[0]!, zM: point.zM + delta[1]! }); }
        }}
        onPointerDown={(event) => { if (event.button !== 0 || gesture.current !== null) return; event.preventDefault(); event.stopPropagation(); const ground = atPointer(event); if (ground === null) { setMessage(props.language === "de" ? "Boden nicht erreichbar. Kamera ändern oder Pfeiltasten verwenden." : "Ground unavailable. Change the camera or use arrow keys."); return; } setMessage(""); setSelected(index); event.currentTarget.focus({ preventScroll: true }); try { event.currentTarget.setPointerCapture?.(event.pointerId); } catch { return; } gesture.current = { id: event.pointerId, index, target: event.currentTarget, touch: event.pointerType === "touch", origin: point, grab: ground, camera: JSON.stringify(props.viewer.getCamera()), moved: false }; }}
        onPointerMove={(event) => { const current = gesture.current; if (current === null || current.id !== event.pointerId) return; const ground = atPointer(event); if (ground === null) return; const next = bounded({ xM: current.origin.xM + ground.xM - current.grab.xM, zM: current.origin.zM + ground.zM - current.grab.zM }); current.moved ||= Math.hypot(next.xM - current.origin.xM, next.zM - current.origin.zM) > 0.001; if (current.moved) showPreview(index, next); }}
        onPointerUp={(event) => { const current = gesture.current; if (current === null || current.id !== event.pointerId) return; const ground = atPointer(event); const moved = current.moved; gesture.current = null; showPreview(index, null); try { if (event.currentTarget.hasPointerCapture?.(event.pointerId)) event.currentTarget.releasePointerCapture(event.pointerId); } catch {} if (moved && ground !== null) { ignoreClick.current = true; commit(index, { xM: current.origin.xM + ground.xM - current.grab.xM, zM: current.origin.zM + ground.zM - current.grab.zM }); } }}
        onPointerCancel={(event) => { if (gesture.current?.id === event.pointerId) { ignoreClick.current = true; cancel(); } }} onLostPointerCapture={(event) => { if (gesture.current?.id === event.pointerId) { ignoreClick.current = true; cancel(); } }}><span aria-hidden="true" className={`h-6 w-6 rounded-full border-2 border-current bg-background ${selected === index ? "outline-2 outline-offset-2 outline-current" : ""}`} /></button>;
    })}
    {selected === null || points[selected] === null || points[selected] === undefined ? null : <button type="button" aria-label={props.language === "de" ? `Aktionen für Wegpunkt ${selected + 1}` : `Waypoint ${selected + 1} actions`} aria-haspopup="menu" className="absolute right-1 top-1 z-30 min-h-11 min-w-11 border border-current bg-background px-2 text-foreground focus-visible:outline-2" onClick={(event) => openMenu(selected, event.currentTarget, targetAnchor(event.currentTarget))}>⋯</button>}
    {menu === null ? null : <ContextActions anchor={menu.anchor} label={props.language === "de" ? "Wegpunktaktionen" : "Waypoint actions"} actions={[{ label: props.language === "de" ? "Wegpunkt entfernen" : "Remove waypoint", run: () => remove(menu.index) }]} close={(restore) => { if (restore && menu.origin.isConnected) menu.origin.focus({ preventScroll: true }); setMenu(null); }} />}
    <span role="status" aria-live="polite" className="sr-only">{message}</span>
  </>;
}
