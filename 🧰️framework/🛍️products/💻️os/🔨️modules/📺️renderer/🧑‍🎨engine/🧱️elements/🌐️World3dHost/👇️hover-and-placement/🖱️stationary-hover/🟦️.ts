/** 🎯️ Refreshes a stationary hover once per committed geometry revision. */
export function createWorldStationaryHoverV1<Revision>(initialRevision: Revision) {
  let previous = initialRevision;
  return (revision: Revision, inside: boolean, update: () => void) => {
    if (revision === previous) return;
    previous = revision;
    if (inside) update();
  };
}

/** 🖱️ Tracks only idle mouse input delivered to the canvas event source. */
export function worldStationaryHoverPointerV1(allowed: boolean, pointerType: string, buttons: number, target: EventTarget | null, canvas: HTMLCanvasElement | null): boolean {
  return allowed && pointerType === "mouse" && buttons === 0 && target instanceof Node && canvas !== null && target.contains(canvas);
}
