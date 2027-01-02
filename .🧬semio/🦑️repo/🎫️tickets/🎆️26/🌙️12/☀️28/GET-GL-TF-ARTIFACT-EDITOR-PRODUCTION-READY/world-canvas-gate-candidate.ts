export type GateKind = "onPointerDown" | "onPointerMove" | "onPointerUp" | "onPointerCancel" | "onPointerLeave" | "onClick" | "onDoubleClick" | "onContextMenu" | "onLostPointerCapture";
export type GateDecision = "scene" | "pending" | "navigation" | "cancelled";

export interface GatePorts<E extends object> {
  classify(kind: GateKind, event: E): "scene" | "navigation";
  pending(kind: GateKind, event: E): boolean;
  cancelCapture(event: E): void;
  captureRetired(): boolean;
  pointerId(event: E): number | null;
}

export function createWorldCanvasGate<E extends object>(ports: GatePorts<E>) {
  const decisions = new WeakMap<E, GateDecision>();
  const blocked = new Set<number>();
  let ambiguousClick = false;
  let hover = 0;
  let liveHover: number | null = null;

  function decide(kind: GateKind, event: E): GateDecision {
    const known = decisions.get(event);
    if (known) return known;
    const id = ports.pointerId(event);
    if (kind === "onPointerLeave" || kind === "onPointerCancel" || kind === "onLostPointerCapture") {
      hover++;
      liveHover = null;
      if (kind !== "onPointerLeave") {
        if (id !== null) blocked.add(id);
        ambiguousClick = true;
        ports.cancelCapture(event);
      }
      decisions.set(event, "cancelled");
      return "cancelled";
    }
    const nav = ports.classify(kind, event) === "navigation";
    if (nav) {
      hover++;
      liveHover = null;
      decisions.set(event, "navigation");
      return "navigation";
    }
    if (kind === "onPointerMove") liveHover = ++hover;
    if (kind === "onPointerDown") { hover++; liveHover = null; }
    const pending = ports.pending(kind, event) || !ports.captureRetired();
    if (kind === "onPointerDown" && !pending && id !== null) {
      blocked.delete(id);
      ambiguousClick = false;
    }
    const inherited = id === null ? ambiguousClick : blocked.has(id);
    const stop = pending || inherited;
    if (stop && ["onPointerDown", "onPointerMove", "onPointerUp"].includes(kind)) {
      if (kind === "onPointerDown") {
        if (id !== null) blocked.add(id);
        ambiguousClick = true;
      }
      ports.cancelCapture(event);
    }
    if (kind === "onClick" && stop) {
      if (id !== null) blocked.delete(id);
      ambiguousClick = false;
    }
    const result = stop ? "pending" : "scene";
    decisions.set(event, result);
    return result;
  }

  return {
    decide,
    invalidate() { hover++; liveHover = null; },
    hoverToken() { return liveHover; },
    recast(token: number | null, event: E, run: () => void) {
      const id = ports.pointerId(event);
      if (token !== null && token === liveHover && !ambiguousClick && (id === null || !blocked.has(id)) && ports.classify("onPointerMove", event) === "scene" && !ports.pending("onPointerMove", event) && ports.captureRetired()) run();
    },
  };
}

export function wrapWorldCanvasEvents<E extends object, T extends { handlers?: Record<string, ((event: E) => void) | undefined> }>(manager: T, gate: ReturnType<typeof createWorldCanvasGate<E>>): T {
  const handlers = manager.handlers;
  if (!handlers) return manager;
  const actorEvents = new Set(["onPointerDown", "onPointerMove", "onPointerUp", "onPointerCancel", "onPointerLeave", "onClick", "onDoubleClick", "onContextMenu", "onLostPointerCapture"]);
  const wrapped = Object.fromEntries(Object.entries(handlers).map(([name, handler]) => [name, handler && (actorEvents.has(name) ? ((event: E) => {
    const decision = gate.decide(name as GateKind, event);
    if (decision === "scene" || decision === "cancelled") handler(event);
  }) : handler)]));
  return { ...manager, handlers: wrapped };
}

export function createCaptureOwner() {
  const active = new Map<number, { target: { hasPointerCapture(id: number): boolean; releasePointerCapture(id: number): void }; cancel(): void }>();
  const retiring = new Set<number>();
  return {
    register(id: number, target: { hasPointerCapture(id: number): boolean; releasePointerCapture(id: number): void }, cancel: () => void) { active.set(id, { target, cancel }); },
    cancel(id: number) {
      const owned = active.get(id);
      if (!owned) return;
      active.delete(id);
      retiring.add(id);
      owned.cancel();
      if (owned.target.hasPointerCapture(id)) owned.target.releasePointerCapture(id);
    },
    acknowledge(id: number) { retiring.delete(id); },
    retired() { return retiring.size === 0; },
  };
}

export function hostSceneAllowed<E extends object>(gate: ReturnType<typeof createWorldCanvasGate<E>>, kind: GateKind, event: { readonly nativeEvent: E }): boolean {
  return gate.decide(kind, event.nativeEvent) === "scene";
}
