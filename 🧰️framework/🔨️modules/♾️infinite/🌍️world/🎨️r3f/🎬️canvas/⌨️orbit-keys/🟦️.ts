/** 🧭️ Whether this key belongs to the viewport itself, rather than a focused control within it. */
export function worldOrbitOwnsKeyV1(target: HTMLElement, event: KeyboardEvent): boolean {
  return !event.defaultPrevented && event.target === target && event.composedPath()[0] === target;
}

/** ⌨️ Lends Three the viewport's own keys while preserving descendant controls and the original event. */
export function listenWorldOrbitKeysV1(controls: { listenToKeyEvents(target: HTMLElement): void; stopListenToKeyEvents(): void }, target: HTMLElement, hostHandlesArrowKeys = false): () => void {
  let listener: EventListener | undefined;
  const forward = (event: KeyboardEvent) => { if (worldOrbitOwnsKeyV1(target, event) && !(hostHandlesArrowKeys && ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"].includes(event.key))) listener?.call(target, event); };
  const bridge = {
    addEventListener(type: string, handler: EventListener) {
      if (type !== "keydown" || listener) throw new Error("One orbit key listener required");
      listener = handler;
      target.addEventListener("keydown", forward);
    },
    removeEventListener(type: string, handler: EventListener) {
      if (type !== "keydown" || listener !== handler) return;
      target.removeEventListener("keydown", forward);
      listener = undefined;
    },
  };
  controls.listenToKeyEvents(bridge as unknown as HTMLElement);
  return () => controls.stopListenToKeyEvents();
}
