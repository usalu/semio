import { sceneHostPort } from "@semio-tech/ui/elements/Ports";

const { Raycaster, Vector2, Vector3 } = sceneHostPort.three;
type Box = InstanceType<typeof sceneHostPort.three.Box3>;
type Matrix = InstanceType<typeof sceneHostPort.three.Matrix4>;
type Camera = InstanceType<typeof sceneHostPort.three.Camera>;

export type WorldPickSurfaceV1 = {
  snapshot(): { readonly state: "idle" | "pending" | "ready" | "failed"; readonly generation: number; readonly current: boolean; readonly bounds: Box | null; readonly matrixWorld: Matrix; readonly fallback: boolean; readonly progress?: number };
  start(): void;
  cancel?(): void;
  subscribe?(listener: () => void): () => void;
};
export type WorldPickEventV1 = "onPointerDown" | "onPointerMove" | "onPointerUp" | "onClick" | "onDoubleClick" | "onContextMenu";

/** 🛑️ Owns one canvas's conservative pending-surface decisions. */
export function createWorldPickGateV1() {
  const surfaces = new Set<WorldPickSurfaceV1>();
  const started = new Set<WorldPickSurfaceV1>();
  const statusListeners = new Set<() => void>();
  const working = () => [...started].filter(surface => surfaces.has(surface) && surface.snapshot().state === "pending");
  let statusProgress: number | null = null, statusCanCancel = false, refreshing = false;
  const emitStatus = () => {
    if (refreshing) return;
    refreshing = true;
    try {
      const current = [...started].filter(surface => surfaces.has(surface)).map(surface => ({ surface, value: surface.snapshot() })).filter(row => row.value.state === "pending");
      const next = current.length ? current.reduce((sum, row) => {
        const value = row.value.progress;
        return sum + (typeof value === "number" && Number.isFinite(value) ? Math.min(1, Math.max(0, value)) : 0);
      }, 0) / current.length : null;
      const cancellable = current.length > 0 && current.every(row => !!row.surface.cancel);
      if (next === statusProgress && cancellable === statusCanCancel) return;
      statusProgress = next;
      statusCanCancel = cancellable;
    } finally { refreshing = false; }
    for (const listener of statusListeners) listener();
  };
  const decisions = new WeakMap<object, boolean>();
  const r3fPoints = new WeakMap<object, { x: number; y: number; width: number; height: number; camera: object; current: () => { camera: object; width: number; height: number } }>();
  const blocked = new Set<number>();
  let unknownClick = false, doubleUnsafe = false, acceptedClicks = 0;
  let view: { camera: Camera; rect: () => { left: number; top: number; width: number; height: number } } | null = null;
  const retiring = new Set<number>();
  let cancelCapture: (id: number, event: MouseEvent, kind: WorldPickEventV1) => boolean = () => false;
  let recast: ((event: MouseEvent) => void) | null = null;
  let hover: { event: MouseEvent; camera: string; rows: readonly { surface: WorldPickSurfaceV1; generation: number }[] } | null = null;
  let scheduled = false;
  const cameraKey = () => view ? JSON.stringify([view.camera.position.toArray(), view.camera.quaternion.toArray(), view.camera.scale.toArray(), view.camera.up.toArray(), view.camera.matrixWorld.elements, view.camera.projectionMatrix.elements, view.rect()]) : "";
  const schedule = () => {
    if (scheduled) return;
    scheduled = true;
    setTimeout(() => {
      scheduled = false;
      const held = hover;
      if (!held || !recast || retiring.size > 0 || held.camera !== cameraKey() || held.rows.length !== surfaces.size || held.rows.some(row => !surfaces.has(row.surface) || row.surface.snapshot().generation !== row.generation)) return;
      const point = r3fPoints.get(held.event);
      if (point) {
        const current = point.current();
        if (current.camera !== point.camera || current.width !== point.width || current.height !== point.height) { hover = null; return; }
      }
      if (pending(held.event)) return;
      hover = null;
      decisions.delete(held.event);
      recast(held.event);
    }, 0);
  };

  function pending(event: MouseEvent): boolean {
    if (!surfaces.size) return false;
    const active = [...surfaces].map(surface => ({ surface, value: surface.snapshot() })).filter(({ value }) => !(value.state === "failed" && value.fallback) && (!value.current || value.state !== "ready"));
    if (!active.length) return false;
    const rect = view?.rect();
    if (!view || !rect || ![event.clientX, event.clientY, rect.left, rect.top, rect.width, rect.height].every(Number.isFinite) || rect.width <= 0 || rect.height <= 0) return true;
    const camera = view.camera as Camera & { readonly isPerspectiveCamera?: boolean; readonly isOrthographicCamera?: boolean };
    if (!camera.isPerspectiveCamera && !camera.isOrthographicCamera) return true;
    const raycaster = new Raycaster();
    raycaster.setFromCamera(new Vector2((event.clientX - rect.left) / rect.width * 2 - 1, 1 - (event.clientY - rect.top) / rect.height * 2), view.camera);
    const rays = [raycaster.ray.clone()];
    const point = r3fPoints.get(event);
    if (point) {
      if (![point.x, point.y, point.width, point.height].every(Number.isFinite) || point.width <= 0 || point.height <= 0) return true;
      raycaster.setFromCamera(new Vector2(point.x / point.width * 2 - 1, 1 - point.y / point.height * 2), view.camera);
      rays.push(raycaster.ray.clone());
    }
    if (rays.some(ray => ![...ray.origin.toArray(), ...ray.direction.toArray()].every(Number.isFinite) || ray.direction.lengthSq() === 0)) return true;
    let wait = false;
    for (const { surface, value } of active) {
      const bounds = value.bounds;
      const invalid = !value.current || !bounds || bounds.isEmpty() || !value.matrixWorld.elements.every(Number.isFinite);
      const world = invalid ? null : bounds.clone().applyMatrix4(value.matrixWorld);
      const relevant = !world || ![...world.min.toArray(), ...world.max.toArray()].every(Number.isFinite) || rays.some(ray => world.containsPoint(ray.origin) || !!ray.intersectBox(world, new Vector3()));
      if (!relevant) continue;
      if (value.state === "idle") {
        started.add(surface);
        surface.start();
        emitStatus();
        const after = surface.snapshot();
        if ((after.state === "ready" && after.current) || (after.state === "failed" && after.fallback)) continue;
      }
      wait = true;
    }
    return wait;
  }
  return {
    register(surface: WorldPickSurfaceV1) {
      surfaces.add(surface);
      const unsubscribe = surface.subscribe?.(() => { emitStatus(); schedule(); });
      return () => { unsubscribe?.(); surfaces.delete(surface); started.delete(surface); hover = null; emitStatus(); };
    },
    subscribeStatus(listener: () => void) { statusListeners.add(listener); return () => { statusListeners.delete(listener); }; },
    progress(): number | null { return statusProgress; },
    canCancel(): boolean { return statusCanCancel; },
    cancel() {
      hover = null;
      const current = working();
      for (const surface of current) { started.delete(surface); surface.cancel?.(); }
      emitStatus();
    },
    bindView(camera: Camera, rect: () => { left: number; top: number; width: number; height: number }) { view = { camera, rect }; },
    bindR3fPoint(event: MouseEvent, x: number, y: number, width: number, height: number, camera: object, current: () => { camera: object; width: number; height: number }) {
      r3fPoints.set(event, { x, y, width, height, camera, current });
      if (view && view.camera !== camera) { view = { ...view, camera: camera as Camera }; hover = null; }
    },
    setCancelCapture(cancel: (id: number, event: MouseEvent, kind: WorldPickEventV1) => boolean) { cancelCapture = cancel; },
    retireCapture(id: number) { retiring.delete(id); },
    bindRecast(run: (event: MouseEvent) => void) { recast = run; },
    unbindRecast(run: (event: MouseEvent) => void) { if (recast === run) { recast = null; hover = null; } },
    invalidateHover() { hover = null; },
    allow(kind: WorldPickEventV1, event: MouseEvent): boolean {
      const known = decisions.get(event);
      if (known !== undefined) return known;
      const pointer = "pointerId" in event && typeof event.pointerId === "number" ? event.pointerId : null;
      const waiting = retiring.size > 0 || pending(event);
      if (kind === "onPointerDown") hover = null;
      if (kind === "onPointerMove") {
        hover = waiting && r3fPoints.has(event) && "buttons" in event && event.buttons === 0 ? { event, camera: cameraKey(), rows: [...surfaces].map(surface => ({ surface, generation: surface.snapshot().generation })) } : null;
      }
      if (kind === "onPointerDown" && !waiting && pointer !== null) { blocked.delete(pointer); unknownClick = blocked.size > 0; }
      const inherited = pointer === null || pointer < 0 ? unknownClick || blocked.size > 0 : blocked.has(pointer);
      const allowed = !(waiting || inherited || (kind === "onDoubleClick" && doubleUnsafe));
      if (!allowed && (kind === "onPointerDown" || kind === "onPointerUp" || (kind === "onPointerMove" && event.buttons !== 0))) { if (pointer !== null) blocked.add(pointer); unknownClick = true; doubleUnsafe = true; acceptedClicks = 0; hover = null; }
      if (!allowed && (kind === "onPointerDown" || kind === "onPointerMove" || kind === "onPointerUp") && pointer !== null && !retiring.has(pointer) && cancelCapture(pointer, event, kind)) { retiring.add(pointer); blocked.add(pointer); unknownClick = true; doubleUnsafe = true; acceptedClicks = 0; hover = null; }
      if (kind === "onClick") {
        if (!allowed) { if (pointer !== null && pointer >= 0) blocked.delete(pointer); unknownClick = blocked.size > 0; doubleUnsafe = true; acceptedClicks = 0; }
        else if (doubleUnsafe && ++acceptedClicks >= 2) { doubleUnsafe = false; acceptedClicks = 0; }
      }
      if (kind === "onDoubleClick") { doubleUnsafe = false; acceptedClicks = 0; }
      decisions.set(event, allowed);
      return allowed;
    },
  };
}

export type WorldPickGateV1 = ReturnType<typeof createWorldPickGateV1>;
