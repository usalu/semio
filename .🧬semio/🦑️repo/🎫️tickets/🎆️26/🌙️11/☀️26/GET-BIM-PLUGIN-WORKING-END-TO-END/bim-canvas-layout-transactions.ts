export type CanvasWindowOwner = Readonly<{ windowId: string; incarnation: symbol }>;
export type CanvasCloseReceipt<Layout> = Readonly<{ layout: Layout; window: CanvasWindowOwner; sequence: number }>;

/** 🗂️ Orders authoritative layout changes independently from React rendering. */
export function createCanvasLayoutTransactions<Layout>(
  initial: Layout,
  windowIds: (layout: Layout) => Iterable<string>,
) {
  const owners = new Map<string, CanvasWindowOwner>();
  const remember = (ids: Iterable<string>) => {
    for (const windowId of ids) {
      if (!owners.has(windowId)) owners.set(windowId, Object.freeze({ windowId, incarnation: Symbol(windowId) }));
    }
  };
  let layout = initial;
  let sequence = 0;
  remember(windowIds(layout));
  const replace = (next: Layout) => {
    if (next === layout) return;
    const ids = new Set(windowIds(next));
    for (const id of owners.keys()) if (!ids.has(id)) owners.delete(id);
    remember(ids);
    layout = next;
    sequence++;
  };
  return {
    read: () => layout,
    owner: (windowId: string) => owners.get(windowId),
    replace,
    close(window: CanvasWindowOwner, remove: (layout: Layout) => Layout): CanvasCloseReceipt<Layout> | null {
      if (owners.get(window.windowId) !== window) return null;
      const next = remove(layout);
      if (new Set(windowIds(next)).has(window.windowId)) return null;
      replace(next);
      return Object.freeze({ layout, window, sequence });
    },
  };
}
