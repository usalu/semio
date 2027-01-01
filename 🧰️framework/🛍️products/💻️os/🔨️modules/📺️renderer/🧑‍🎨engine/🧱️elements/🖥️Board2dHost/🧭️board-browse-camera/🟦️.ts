/** 🧭️ Browses a read-only board with a local camera and keeps document commands out of that view. */
import { useEffect } from "../../⚛️react-port/🟦️.ts";
import type { BoardCore3 } from "../🔁️board-lifecycle-and-sync/🟦️.ts";
import { parseBoardCamera, type BoardCamera } from "../🔬️board-parsing/🟦️.ts";
import { BOARD_2D_ZOOM_BOUNDS } from "../📍️drop-and-camera/🟦️.ts";
import { isEditorElement } from "../../⌨️editor-input/🟦️.ts";

type Point = Readonly<{ x: number; y: number }>;
const KEY_PAN = 32;
const ZOOM_PER_PIXEL = 0.0015;
const ARROWS: Readonly<Record<string, Point>> = {
  ArrowLeft: { x: -KEY_PAN, y: 0 },
  ArrowRight: { x: KEY_PAN, y: 0 },
  ArrowUp: { x: 0, y: -KEY_PAN },
  ArrowDown: { x: 0, y: KEY_PAN },
};

/** 🧮️ Keeps the point under the previous screen anchor under its destination through a zoom or pan. */
export function boardBrowseCameraV1(camera: BoardCamera, from: Point, to: Point, size: { w: number; h: number }, scale: number): BoardCamera {
  const zoom = Math.max(BOARD_2D_ZOOM_BOUNDS.min, Math.min(BOARD_2D_ZOOM_BOUNDS.max, camera.zoom * scale));
  return {
    x: camera.x + (from.x - size.w / 2) / camera.zoom - (to.x - size.w / 2) / zoom,
    y: camera.y + (from.y - size.h / 2) / camera.zoom - (to.y - size.h / 2) / zoom,
    zoom,
  };
}

function midpoint(a: Point, b: Point): Point {
  return { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
}

export function useBoardBrowseCamera({ canvasRef, containerRef, scene, sessionRef, scheduleRender }: BoardCore3) {
  const browse = scene?.browse === true && !scene.interactive;
  useEffect(() => {
    const canvas = canvasRef.current;
    const container = containerRef.current;
    if (!browse || !canvas || !container) return;
    const pointers = new Map<number, Point>();

    function update(from: Point, to: Point, scale: number, rect: DOMRect) {
      const session = sessionRef.current;
      if (!session?.setCameraSilent || !(rect.width > 0 && rect.height > 0) || !Number.isFinite(scale)) return false;
      const camera = parseBoardCamera(session.cameraJson());
      if (!camera || camera.zoom <= 0) return false;
      const next = boardBrowseCameraV1(camera, from, to, { w: rect.width, h: rect.height }, scale);
      session.setCameraSilent(next.x, next.y, next.zoom);
      scheduleRender();
      return true;
    }

    const down = (event: PointerEvent) => {
      if (event.button !== 0 && event.button !== 1 || pointers.size >= 2) return;
      pointers.set(event.pointerId, { x: event.clientX, y: event.clientY });
      if (event.pointerType === "touch") return;
      if (event.isTrusted) canvas.setPointerCapture?.(event.pointerId);
      canvas.focus({ preventScroll: true });
    };
    const stop = (event: PointerEvent) => { pointers.delete(event.pointerId); };

    const move = (event: PointerEvent) => {
      const previous = pointers.get(event.pointerId);
      if (!previous) return;
      const next = { x: event.clientX, y: event.clientY };
      pointers.set(event.pointerId, next);
      const peer = [...pointers].find(([id]) => id !== event.pointerId)?.[1];
      if (!peer && event.pointerType === "touch") return;
      const rect = canvas.getBoundingClientRect();
      const local = (point: Point) => ({ x: point.x - rect.left, y: point.y - rect.top });
      const distance = peer ? Math.hypot(previous.x - peer.x, previous.y - peer.y) : 0;
      const scale = peer && distance > 0 ? Math.hypot(next.x - peer.x, next.y - peer.y) / distance : 1;
      if (update(local(peer ? midpoint(previous, peer) : previous), local(peer ? midpoint(next, peer) : next), scale, rect)) event.preventDefault();
    };

    const wheel = (event: WheelEvent) => {
      if (isEditorElement(event.target) && event.target.closest("[data-canvas-outline]")) return;
      const rect = canvas.getBoundingClientRect();
      const at = { x: event.clientX - rect.left, y: event.clientY - rect.top };
      const unit = event.deltaMode === 1 ? 16 : event.deltaMode === 2 ? rect.height : 1;
      if (update(at, at, Math.exp(-Math.max(-1200, Math.min(1200, event.deltaY * unit)) * ZOOM_PER_PIXEL), rect)) {
        event.preventDefault();
        event.stopPropagation();
      }
    };
    const key = (event: KeyboardEvent) => {
      if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey || !Object.hasOwn(ARROWS, event.key)) return;
      const offset = ARROWS[event.key]!;
      const rect = canvas.getBoundingClientRect();
      if (update(offset, { x: 0, y: 0 }, 1, rect)) {
        event.preventDefault();
        event.stopPropagation();
      }
    };

    canvas.addEventListener("pointerdown", down);
    canvas.addEventListener("lostpointercapture", stop);
    canvas.addEventListener("keydown", key);
    container.addEventListener("wheel", wheel, { passive: false });
    window.addEventListener("pointermove", move, { passive: false });
    window.addEventListener("pointerup", stop);
    window.addEventListener("pointercancel", stop);
    return () => {
      canvas.removeEventListener("pointerdown", down);
      canvas.removeEventListener("lostpointercapture", stop);
      canvas.removeEventListener("keydown", key);
      container.removeEventListener("wheel", wheel);
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", stop);
      window.removeEventListener("pointercancel", stop);
    };
  }, [browse, canvasRef, containerRef, scheduleRender, sessionRef]);
}
