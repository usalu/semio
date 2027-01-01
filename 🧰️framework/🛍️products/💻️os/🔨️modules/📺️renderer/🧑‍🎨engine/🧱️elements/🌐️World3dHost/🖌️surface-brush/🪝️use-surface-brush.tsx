/** 🪝️ The surface brush gesture: a hover preview cast at most once per animation frame with one dispatch in flight, a placement on click and a leave when the pointer quits the surface. */
import { Vector3, type Object3D, type ThreeCamera, type ThreePlane } from "@semio-tech/ui-react";
import { useCallback, useEffect, useRef, useState, type RefObject } from "../../⚛️react-port/🟦️.ts";
import { MARQUEE_DRAG_THRESHOLD_PX, worldRayFromNdc } from "../🎯️marquee-and-bridges/🟦️.tsx";
import { worldMarkerSurfaceHitV1 } from "../🧱️instance-layers/🌪️vortex-markers/🧲️surface-drag/🟦️.ts";
import { WORLD_SURFACE_BRUSH_LABELS_V1, worldSurfaceBrushArgsV1 } from "./🟦️.ts";

export type WorldSurfaceBrushPointerV1 = { readonly pointerId: number; readonly clientX: number; readonly clientY: number; readonly button: number; readonly buttons: number; readonly isPrimary?: boolean; readonly target: EventTarget | null; readonly currentTarget: EventTarget | null };

export type WorldSurfaceBrushRefusalV1 = { readonly reason: keyof typeof WORLD_SURFACE_BRUSH_LABELS_V1; readonly detail?: string };

type Point = { readonly clientX: number; readonly clientY: number };

/** 🔲️ Whether the event is meant for the drawn scene: the pane, its renderer canvas or a wrapper around that canvas, never a control laid over it. */
function onScene(event: WorldSurfaceBrushPointerV1): boolean {
  if (event.target === event.currentTarget) return true;
  if (typeof Element === "undefined" || !(event.target instanceof Element) || !(event.currentTarget instanceof Element)) return false;
  const scene = event.currentTarget.querySelector("canvas[data-engine]") ?? event.currentTarget.querySelector("canvas");
  return scene !== null && event.target.contains(scene);
}

export function useWorldSurfaceBrush(options: {
  readonly active: boolean;
  readonly hostRef: RefObject<HTMLDivElement | null>;
  readonly cameraRef: RefObject<ThreeCamera | null>;
  readonly surfaces: () => { readonly root: Object3D | null; readonly cut: ThreePlane | null };
  readonly dispatch: (action: string, args: Record<string, unknown>) => unknown;
}) {
  const [refusal, setRefusal] = useState<WorldSurfaceBrushRefusalV1 | null>(null);
  const [preparing, setPreparing] = useState<number | null>(null);
  const latest = useRef(options);
  latest.current = options;
  const state = useRef({ pointer: null as Point | null, press: null as (Point & { readonly pointerId: number }) | null, frame: 0, busy: false, hovering: false, turn: 0, preparation: null as AbortController | null });

  const read = useCallback((point: Point) => {
    const rect = latest.current.hostRef.current?.getBoundingClientRect();
    const camera = latest.current.cameraRef.current;
    const { root, cut } = latest.current.surfaces();
    if (!rect || !camera || !root || rect.width <= 0 || rect.height <= 0) return null;
    const ray = worldRayFromNdc(((point.clientX - rect.left) / rect.width) * 2 - 1, -(((point.clientY - rect.top) / rect.height) * 2 - 1), camera);
    if (!ray) return null;
    const preparation = state.current.preparation ??= new AbortController();
    return worldMarkerSurfaceHitV1(root, { origin: new Vector3(...ray.origin.toArray()), direction: ray.direction }, cut, preparation.signal);
  }, []);

  const quit = useCallback(() => {
    if (!state.current.hovering) return;
    state.current.hovering = false;
    void Promise.resolve(latest.current.dispatch("worldSurfaceLeave", {})).catch(() => {});
  }, []);

  const hover = useCallback(async () => {
    const held = state.current;
    held.frame = 0;
    const point = held.pointer;
    if (!point || held.busy) return;
    const seen = read(point);
    if (!seen) return;
    const turn = held.turn;
    held.busy = true;
    try {
      if (seen.share < 1) {
        setPreparing(seen.share);
        await seen.ready();
      } else {
        setPreparing(null);
        if (seen.hit) {
          held.hovering = true;
          setRefusal(null);
          await latest.current.dispatch("worldSurfaceHover", worldSurfaceBrushArgsV1(seen.hit));
        } else quit();
      }
    } catch (error) {
      if (held.turn === turn) setRefusal({ reason: "failed", detail: error instanceof Error ? error.message : String(error) });
    } finally {
      held.busy = false;
      if (held.pointer && (held.turn !== turn || held.pointer !== point || seen.share < 1) && !held.frame) held.frame = requestAnimationFrame(() => void hover());
    }
  }, [quit, read]);

  const reset = useCallback(() => {
    const held = state.current;
    held.turn += 1;
    held.preparation?.abort();
    held.preparation = null;
    held.pointer = null;
    held.press = null;
    cancelAnimationFrame(held.frame);
    held.frame = 0;
    setPreparing(null);
    quit();
  }, [quit]);

  const place = useCallback(async (point: Point) => {
    const held = state.current;
    const turn = held.turn;
    let seen = read(point);
    while (seen && seen.share < 1 && held.turn === turn) {
      setPreparing(seen.share);
      await seen.ready();
      seen = held.turn === turn ? read(point) : null;
    }
    if (held.turn !== turn) return;
    setPreparing(null);
    if (!seen) return setRefusal({ reason: "notReady" });
    if (!seen.hit) return setRefusal({ reason: "noSurface" });
    setRefusal(null);
    try {
      await latest.current.dispatch("worldSurfacePlace", worldSurfaceBrushArgsV1(seen.hit));
    } catch (error) {
      if (held.turn === turn) setRefusal({ reason: "failed", detail: error instanceof Error ? error.message : String(error) });
    }
  }, [read]);

  useEffect(() => {
    if (!options.active) return;
    return () => {
      reset();
      setRefusal(null);
    };
  }, [options.active, reset]);

  const down = useCallback((event: WorldSurfaceBrushPointerV1) => {
    const held = state.current;
    if (event.isPrimary === false) held.press = null;
    else held.press = latest.current.active && event.button === 0 && onScene(event) ? { pointerId: event.pointerId, clientX: event.clientX, clientY: event.clientY } : null;
  }, []);

  const move = useCallback((event: WorldSurfaceBrushPointerV1) => {
    const held = state.current;
    if (!latest.current.active) return;
    if (event.buttons !== 0 || !onScene(event)) return;
    held.pointer = { clientX: event.clientX, clientY: event.clientY };
    if (!held.frame) held.frame = requestAnimationFrame(() => void hover());
  }, [hover]);

  const up = useCallback((event: WorldSurfaceBrushPointerV1) => {
    const press = state.current.press;
    state.current.press = null;
    if (!latest.current.active || !press || press.pointerId !== event.pointerId) return;
    if (Math.hypot(event.clientX - press.clientX, event.clientY - press.clientY) > MARQUEE_DRAG_THRESHOLD_PX) return;
    void place({ clientX: event.clientX, clientY: event.clientY });
  }, [place]);

  const cancel = useCallback(() => {
    reset();
    setRefusal({ reason: "cancelled" });
  }, [reset]);

  return { refusal, preparing, down, move, up, leave: reset, cancel };
}
