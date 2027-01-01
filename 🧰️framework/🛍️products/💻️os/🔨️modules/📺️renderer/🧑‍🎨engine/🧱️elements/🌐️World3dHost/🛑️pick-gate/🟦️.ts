/** 🛑️ Admits world gestures only when the surfaces they can reach are ready to answer. */
import { Raycaster, Vector2, type ThreeCamera, type Ray } from "@semio-tech/ui-react";
import type { WorldCanvasActorEventV1 } from "../../../../../../../../🔨️modules/♾️infinite/🌍️world/🎨️r3f/🎬️canvas/🛑️events/🟦️.ts";

type Viewport = Pick<DOMRect, "left" | "top" | "width" | "height">;
type SurfacePreparation = { readonly share: number; ready: () => Promise<unknown> };
type Surface = (ray: Ray, signal: AbortSignal) => SurfacePreparation | null;
type Pending = { readonly controller: AbortController; readonly preparation: SurfacePreparation; hover: boolean };
type CaptureCanceller = (id: number, event: PointerEvent, kind: WorldCanvasActorEventV1) => boolean;

export type WorldPickGateV1 = ReturnType<typeof createWorldPickGateV1>;

export function createWorldPickGateV1() {
  const sources = new Set<Surface>();
  const pending = new Map<Surface, Pending>();
  const retired = new Set<number>();
  const listeners = new Set<() => void>();
  const admitted = new WeakMap<Event, boolean>();
  const raycaster = new Raycaster();
  const point = new Vector2();
  let view: { camera: ThreeCamera; viewport: () => Viewport } | undefined;
  let cancelCapture: CaptureCanceller = () => false;
  let timer: ReturnType<typeof setTimeout> | null = null;
  let published: number | null = null;
  let sceneHits = true;

  function publish() {
    let total = 0;
    for (const { preparation } of pending.values()) total += preparation.share;
    const next = pending.size ? total / pending.size : null;
    if (published !== next) {
      published = next;
      for (const listener of listeners) listener();
    }
    if (pending.size && timer === null) timer = setTimeout(() => { timer = null; publish(); }, 32);
    if (!pending.size && timer !== null) {
      clearTimeout(timer);
      timer = null;
    }
  }

  function cancelSource(source: Surface) {
    const job = pending.get(source);
    if (!job) return;
    pending.delete(source);
    job.controller.abort();
  }

  function prepare(ray: Ray, hover: boolean): boolean {
    let ready = true;
    for (const source of sources) {
      const current = pending.get(source);
      const controller = current?.controller ?? new AbortController();
      const preparation = source(ray, controller.signal);
      if (!preparation) continue;
      ready = false;
      if (current) { current.hover &&= hover; continue; }
      const job = { controller, preparation, hover };
      pending.set(source, job);
      const settle = () => {
        if (pending.get(source) !== job) return;
        pending.delete(source);
        publish();
      };
      void preparation.ready().then(settle, settle);
    }
    publish();
    return ready;
  }

  function allow(kind: WorldCanvasActorEventV1, event: Event): boolean {
    const known = admitted.get(event);
    if (known !== undefined) return known;
    const pointer = event as PointerEvent;
    const id = Number.isFinite(pointer.pointerId) ? pointer.pointerId : undefined;
    if (id !== undefined && kind === "onPointerDown") retired.delete(id);
    let allowed = id === undefined || !retired.has(id);
    if (allowed && view && sources.size && Number.isFinite(pointer.clientX) && Number.isFinite(pointer.clientY)) {
      const { left, top, width, height } = view.viewport();
      const x = (pointer.clientX - left) / width;
      const y = (pointer.clientY - top) / height;
      if (x >= 0 && x <= 1 && y >= 0 && y <= 1) {
        raycaster.setFromCamera(point.set(2 * x - 1, 1 - 2 * y), view.camera);
        allowed = prepare(raycaster.ray, kind === "onPointerMove" && pointer.buttons === 0);
      }
    }
    admitted.set(event, allowed);
    if (!allowed && id !== undefined && !retired.has(id) && (kind === "onPointerDown" || kind === "onPointerUp" || kind === "onPointerMove" && pointer.buttons !== 0)) {
      retired.add(id);
      cancelCapture(id, pointer, kind);
    }
    return allowed;
  }

  return {
    allow,
    deliverSceneInput(kind: WorldCanvasActorEventV1, event: Event, handle: () => void) {
      const allowed = allow(kind, event);
      if (!allowed && kind !== "onPointerMove") return;
      const previous = sceneHits;
      sceneHits = allowed;
      try { handle(); } finally { sceneHits = previous; }
    },
    acceptSceneHits: () => sceneHits,
    bindView(camera: ThreeCamera, viewport: () => Viewport) { view = { camera, viewport }; },
    invalidateHover() {
      for (const [source, job] of pending) if (job.hover) cancelSource(source);
      publish();
    },
    retireCapture(id: number) { retired.delete(id); },
    setCancelCapture(cancel: CaptureCanceller) { cancelCapture = cancel; },
    register(source: Surface) {
      sources.add(source);
      return () => { sources.delete(source); cancelSource(source); publish(); };
    },
    subscribeStatus(listener: () => void) {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    progress: () => published,
    canCancel: () => pending.size !== 0,
    cancel() {
      for (const source of pending.keys()) cancelSource(source);
      publish();
    },
  };
}
