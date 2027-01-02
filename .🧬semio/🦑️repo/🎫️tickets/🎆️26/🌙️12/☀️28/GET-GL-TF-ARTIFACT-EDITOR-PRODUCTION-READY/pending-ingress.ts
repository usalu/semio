export function ingress(manager: any, isPending: () => boolean, cancelCapture: (id: number) => void) {
  let generation = 0, hover: number | null = null;
  const blocked = new Set<number>();
  return {
    send(kind: string, event: any) {
      if (kind === "onPointerCancel" || kind === "onPointerLeave") { generation++; hover = null; if (kind === "onPointerCancel") { blocked.add(event.pointerId); cancelCapture(event.pointerId); } manager.handlers[kind](event); return; }
      if (kind === "onPointerDown" && !isPending()) blocked.delete(event.pointerId);
      if (kind === "onPointerMove") { generation++; hover = generation; }
      if (isPending()) {
        if (kind === "onPointerDown") blocked.add(event.pointerId);
        if (kind === "onClick") blocked.delete(event.pointerId);
        if (kind === "onPointerDown" || kind === "onPointerMove" || kind === "onPointerUp") cancelCapture(event.pointerId);
        return;
      }
      if (blocked.has(event.pointerId)) {
        if (kind === "onClick") blocked.delete(event.pointerId);
        if (["onPointerDown", "onPointerMove", "onPointerUp", "onClick"].includes(kind)) return;
      }
      manager.handlers[kind](event);
    },
    token: () => hover,
    invalidate() { generation++; hover = null; },
    ready(token: number | null, event: any) {
      if (token !== null && token === hover && !isPending() && !blocked.has(event.pointerId)) manager.handlers.onPointerMove(event);
    },
  };
}

