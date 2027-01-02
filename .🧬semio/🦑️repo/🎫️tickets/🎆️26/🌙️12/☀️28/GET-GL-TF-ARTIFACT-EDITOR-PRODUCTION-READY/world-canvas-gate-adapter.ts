import { createWorldCanvasGate, hostSceneAllowed, wrapWorldCanvasEvents, type GateKind, type GatePorts } from "./world-canvas-gate-candidate.ts";

export interface SurfaceLease {
  readonly generation: number;
  pending(): boolean;
  current(): boolean;
  release(): void;
}

export function createCanvasActorAdapter<E extends object, Store, Manager extends { handlers?: Record<string, ((event: E) => void) | undefined> }>(ports: GatePorts<E>, makeManager: (store: Store) => Manager) {
  const gate = createWorldCanvasGate(ports);
  const factory = (store: Store): Manager => wrapWorldCanvasEvents(makeManager(store), gate);
  return {
    events: factory,
    host(kind: GateKind, event: { readonly nativeEvent: E }): boolean { return hostSceneAllowed(gate, kind, event); },
    hostNative(kind: GateKind, event: E): boolean { return gate.decide(kind, event) === "scene"; },
    gate,
    dispose() { gate.invalidate(); },
  };
}
