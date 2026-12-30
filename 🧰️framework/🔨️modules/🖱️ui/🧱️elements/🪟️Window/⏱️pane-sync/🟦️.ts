/** 🪟️ Measures once immediately and coalesces later requests to one per frame. */
export function paneFrameSyncV1(measure: () => void, request: (callback: FrameRequestCallback) => number = requestAnimationFrame, cancel: (id: number) => void = cancelAnimationFrame) {
  let frame: number | null = null, disposed = false;
  measure();
  return {
    schedule() {
      if (disposed || frame !== null) return;
      frame = request(() => { frame = null; if (!disposed) measure(); });
    },
    dispose() { disposed = true; if (frame !== null) cancel(frame); frame = null; },
  };
}

/** 🪟️ Content outside the utility rail cannot change its membership or scroll extent. */
export function windowPaneMutationRelevantV1(body: Element, utility: Element | null, records: readonly MutationRecord[]): boolean {
  const selector = '[data-anchor^="top-"],[data-slot="utility-bar-overlay"],[data-slot="utility-bar-body"],[data-slot="window-interaction-line"],[data-slot="window-pane-chrome-toggle"]';
  return records.some(record => record.target === body || !!utility?.contains(record.target) || [...record.addedNodes, ...record.removedNodes].some(node => node.nodeType === 1 && ((node as Element).matches(selector) || (node as Element).querySelector(selector) !== null)));
}
