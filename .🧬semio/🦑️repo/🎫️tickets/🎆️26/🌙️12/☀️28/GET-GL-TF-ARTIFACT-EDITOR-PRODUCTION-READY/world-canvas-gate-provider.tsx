import { createContext, useContext, useEffect, type ReactNode } from "react";
import type { GateKind } from "./world-canvas-gate-candidate.ts";

export interface CanvasActorGatePort {
  host(kind: GateKind, event: { readonly nativeEvent: Event }): boolean;
  hostNative(kind: GateKind, event: Event): boolean;
  dispose(): void;
}

const CanvasGateContext = createContext<CanvasActorGatePort | null>(null);

export function CanvasActorGateProvider({ gate, children }: { readonly gate: CanvasActorGatePort; readonly children: ReactNode }) {
  useEffect(() => () => gate.dispose(), [gate]);
  return <CanvasGateContext.Provider value={gate}>{children}</CanvasGateContext.Provider>;
}

export function useCanvasActorGate(): CanvasActorGatePort {
  const gate = useContext(CanvasGateContext);
  if (!gate) throw new Error("Missing canvas actor gate");
  return gate;
}
