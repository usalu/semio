/** 🪪️ Retains a token while a window stays mounted and issues a new one on remount. */
export function reconcileWindowMountsV1(previous: ReadonlyMap<string, symbol>, mounted: ReadonlySet<string>): ReadonlyMap<string, symbol> {
  if (previous.size === mounted.size && [...mounted].every(window => previous.has(window))) return previous;
  return new Map([...mounted].map(window => [window, previous.get(window) ?? Symbol(window)]));
}

/** 🔔️ Publishes mount changes to work that owns one of the layout's windows. */
export function createWindowMountRegistryV1() {
  let current: ReadonlyMap<string, symbol> = new Map();
  const listeners = new Set<() => void>();
  return {
    get current() { return current; },
    reconcile(mounted: ReadonlySet<string>) {
      const next = reconcileWindowMountsV1(current, mounted);
      if (next === current) return;
      current = next;
      for (const listener of [...listeners]) listener();
    },
    subscribe(listener: () => void) {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
  };
}

/** 🪟️ Captures the current mount of the window that submitted an input. */
export function captureWindowMountV1(current: () => ReadonlyMap<string, symbol>, window: string | null, issued?: symbol | null, attachmentIsCurrent?: () => boolean): () => boolean {
  if (window === null) return attachmentIsCurrent ?? (() => true);
  const mount = issued === undefined ? current().get(window) : issued;
  return () => mount != null && current().get(window) === mount && attachmentIsCurrent?.() !== false;
}

/** 📂️ Keeps a file preview with the issuing window even if focus moves during picker or decode work. */
export function captureFilePreviewWindowV1(
  windows: ReturnType<typeof createWindowMountRegistryV1>,
  inputWindow: string | null | undefined,
  focusedWindow: string | null,
) {
  const id = inputWindow === undefined ? focusedWindow : inputWindow;
  if (id === null) return null;
  const current = captureWindowMountV1(() => windows.current, id);
  return {
    id,
    retain(begin: () => () => void): (() => void) | null {
      if (!current()) return null;
      const release = begin();
      let active = true;
      const unsubscribe = windows.subscribe(() => { if (!current()) retire(); });
      function retire(): void {
        if (!active) return;
        active = false;
        unsubscribe();
        release();
      }
      if (!current()) { retire(); return null; }
      return retire;
    },
  };
}
