/** 🪪️ Retains a token while a window stays mounted and issues a new one on remount. */
export function reconcileWindowMountsV1(previous: ReadonlyMap<string, symbol>, mounted: ReadonlySet<string>): ReadonlyMap<string, symbol> {
  if (previous.size === mounted.size && [...mounted].every(window => previous.has(window))) return previous;
  return new Map([...mounted].map(window => [window, previous.get(window) ?? Symbol(window)]));
}

/** 🪟️ Captures the current mount of the window that submitted an input. */
export function captureWindowMountV1(current: () => ReadonlyMap<string, symbol>, window: string | null, issued?: symbol | null, attachmentIsCurrent?: () => boolean): () => boolean {
  if (window === null) return attachmentIsCurrent ?? (() => true);
  const mount = issued === undefined ? current().get(window) : issued;
  return () => mount != null && current().get(window) === mount && attachmentIsCurrent?.() !== false;
}
