/** 🧭️ Finds the shell that owns an element or a query root. */
export function shellRootOfV1(root: ParentNode): Element | null {
  return (root as Element).closest?.("[data-shell-id]") ?? null;
}

/** 🔎️ Queries descendants that share the root’s closest shell, excluding embedded shells. */
export function shellElementsV1<T extends Element>(root: ParentNode, selector: string): T[] {
  const shell = shellRootOfV1(root);
  return Array.from(root.querySelectorAll<T>(selector)).filter(element => shellRootOfV1(element) === shell);
}

/** 🪟️ Finds the active dock body owned by a window within its shell, without relying on globally unique DOM ids. */
export function dockWindowBodyV1(root: ParentNode, windowId: string): HTMLElement | null {
  const tab = shellElementsV1<HTMLElement>(root, '[data-slot="mode-dock-tab"][data-window-id][data-stack-active="true"]').find((item) => item.dataset.windowId === windowId);
  const stack = tab?.closest('[data-slot="mode-dock-stack"]');
  return stack ? shellElementsV1<HTMLElement>(stack, '[role="tabpanel"][data-dock-window-host]').find((body) => body.closest('[data-slot="mode-dock-stack"]') === stack) ?? null : null;
}
