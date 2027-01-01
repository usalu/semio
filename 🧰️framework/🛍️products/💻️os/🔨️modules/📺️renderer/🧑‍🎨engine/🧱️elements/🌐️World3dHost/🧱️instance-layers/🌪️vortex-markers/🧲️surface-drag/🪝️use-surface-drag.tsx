/** 🪝️ The pointer gesture of a surface drag: armed on a marker, cast at most once per animation frame, shown free of the surface while it is being indexed, dropped with one action or cancelled with Escape. */
import { Vector3, type Object3D, type ThreeCamera, type ThreePlane } from "@semio-tech/ui-react";
import { useCallback, useEffect, useRef, useState, type RefObject } from "../../../../⚛️react-port/🟦️.ts";
import { MARQUEE_DRAG_THRESHOLD_PX, worldRayFromNdc } from "../../../🎯️marquee-and-bridges/🟦️.tsx";
import type { WorldVortexRecord } from "../../../🔭️scene-schema/🟦️.ts";
import { worldMarkerDropArgsV1, worldMarkerFreePointV1, worldMarkerSurfaceHitV1, type WorldMarkerSurfaceDragV1 } from "./🟦️.ts";

export type WorldMarkerPressV1 = { readonly pointerId?: number; readonly clientX: number; readonly clientY: number; readonly shiftKey?: boolean; readonly ctrlKey?: boolean; readonly metaKey?: boolean };

export function useWorldMarkerSurfaceDrag(options: {
  readonly hostRef: RefObject<HTMLDivElement | null>;
  readonly cameraRef: RefObject<ThreeCamera | null>;
  readonly surfaces: () => { readonly root: Object3D | null; readonly cut: ThreePlane | null };
  readonly dispatch: (action: string, args: Record<string, unknown>) => unknown;
  readonly onTap: (fullId: string, press: WorldMarkerPressV1) => void;
  readonly windowId: string | undefined;
}) {
  const [active, setActive] = useState(false);
  const [drag, setDrag] = useState<WorldMarkerSurfaceDragV1 | null>(null);
  const [preparing, setPreparing] = useState<number | null>(null);
  const latest = useRef(options);
  latest.current = options;
  const release = useRef<(() => void) | null>(null);
  const claimed = useRef<number | null>(null);
  useEffect(() => () => release.current?.(), []);
  const arm = useCallback((marker: WorldVortexRecord, press: WorldMarkerPressV1) => {
    release.current?.();
    claimed.current = press.pointerId ?? null;
    const preparation = new AbortController();
    let moved = false;
    let over = false;
    let frame = 0;
    let pointer = { clientX: press.clientX, clientY: press.clientY };
    const finish = () => {
      over = true;
      preparation.abort();
      cancelAnimationFrame(frame);
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
      window.removeEventListener("pointercancel", cancel);
      window.removeEventListener("keydown", onKey, true);
      release.current = null;
      setActive(false);
      setPreparing(null);
      setDrag(null);
    };
    const read = () => {
      const rect = latest.current.hostRef.current?.getBoundingClientRect();
      const camera = latest.current.cameraRef.current;
      const { root, cut } = latest.current.surfaces();
      if (!rect || !camera || !root || rect.width <= 0 || rect.height <= 0) return null;
      const ray = worldRayFromNdc(((pointer.clientX - rect.left) / rect.width) * 2 - 1, -(((pointer.clientY - rect.top) / rect.height) * 2 - 1), camera);
      if (!ray) return null;
      const line = { origin: new Vector3(...ray.origin.toArray()), direction: ray.direction };
      return { ...worldMarkerSurfaceHitV1(root, line, cut, preparation.signal), line, camera };
    };
    const show = () => {
      frame = 0;
      const seen = read();
      if (!seen) return;
      setPreparing(seen.share < 1 ? seen.share : null);
      if (seen.hit) setDrag({ marker, hit: seen.hit });
      else {
        const free = seen.share < 1 ? worldMarkerFreePointV1(marker.position, seen.line, seen.camera.getWorldDirection(new Vector3())) : null;
        setDrag(free ? { marker, hit: { position: free, normal: marker.direction ?? [0, 0, 1], objectId: "" } } : null);
      }
      if (seen.share < 1) schedule();
    };
    const schedule = () => {
      if (!over && !frame) frame = requestAnimationFrame(show);
    };
    const onMove = (event: PointerEvent) => {
      moved ||= Math.hypot(event.clientX - press.clientX, event.clientY - press.clientY) > MARQUEE_DRAG_THRESHOLD_PX;
      pointer = { clientX: event.clientX, clientY: event.clientY };
      if (moved) schedule();
    };
    const drop = async () => {
      let seen = read();
      while (seen && seen.share < 1 && !over) {
        setPreparing(seen.share);
        await seen.ready();
        seen = over ? null : read();
      }
      const action = marker.surfaceDropAction;
      if (over || !seen?.hit || !action) return finish();
      const dropped = { marker, hit: seen.hit };
      finish();
      setDrag(dropped);
      await Promise.resolve(latest.current.dispatch(action, worldMarkerDropArgsV1(dropped, latest.current.windowId))).finally(() => setDrag(null));
    };
    const onUp = (event: PointerEvent) => {
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
      setActive(false);
      if (!moved) {
        finish();
        return latest.current.onTap(marker.fullId, press);
      }
      pointer = { clientX: event.clientX, clientY: event.clientY };
      cancelAnimationFrame(frame);
      frame = 0;
      void drop();
    };
    const cancel = () => finish();
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      event.preventDefault();
      event.stopPropagation();
      finish();
    };
    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
    window.addEventListener("pointercancel", cancel);
    window.addEventListener("keydown", onKey, true);
    release.current = finish;
    setActive(true);
    read();
  }, []);
  const cancel = useCallback(() => release.current?.(), []);
  /** 🖐️ Whether a marker took this pointer's press, so the surface under it neither starts a marquee nor picks. */
  const claims = useCallback((pointerId: number) => claimed.current === pointerId, []);
  const releaseClaim = useCallback((pointerId: number) => {
    const held = claimed.current === pointerId;
    if (held) claimed.current = null;
    return held;
  }, []);
  return { active, drag, preparing, arm, cancel, claims, releaseClaim };
}
