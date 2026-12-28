import { ephemeralBox, ephemeralSet } from "@semio-tech/framework-transient";

/** 🎯️ Which registered shell root most recently received a `pointerdown`/`focusin` — generalizes
 * the `🪟️WindowChrome` region's `surfaceActiveRoots` tracker (which does the same thing for
 * panel/pane/window activity within ONE page) to the shell level, so a page hosting several mounted
 * shells can tell which one the user is actually interacting with. */
const shellActivityRoots = ephemeralSet<HTMLElement>("framework.modules.ui.elements.core.ShellScope.component.tsx.shellActivityRoots");
const shellSubscribers = ephemeralBox("framework.ui.shell.rootRegistrations", new WeakMap<HTMLElement, number>());
const activeShellRootValue = ephemeralBox<HTMLElement | null>("framework.modules.ui.elements.core.ShellScope.component.tsx.activeShellRootValue", null);
const shellActivitySubscribers = ephemeralSet<() => void>("framework.modules.ui.elements.core.ShellScope.component.tsx.shellActivitySubscribers");
const shellActivityListenersInstalled = ephemeralBox("framework.modules.ui.elements.core.ShellScope.component.tsx.shellActivityListenersInstalled", false);

function setActiveShellRoot(next: HTMLElement | null): void {
  if (activeShellRootValue.current === next) return;
  activeShellRootValue.current = next;
  shellActivitySubscribers.forEach((notify) => notify());
}

function resolveActiveShellRoot(target: EventTarget | null): HTMLElement | null {
  let node: Node | null = target instanceof Node ? target : null;
  while (node) {
    if (node instanceof HTMLElement && shellActivityRoots.has(node)) return node;
    node = node.parentNode;
  }
  return null;
}

function installShellActivityListeners(): void {
  if (shellActivityListenersInstalled.current || typeof document === "undefined") return;
  shellActivityListenersInstalled.current = true;
  const onActivity = (event: Event) => {
    const root = resolveActiveShellRoot(event.target);
    if (root) setActiveShellRoot(root);
  };
  document.addEventListener("pointerdown", onActivity, true);
  document.addEventListener("focusin", onActivity, true);
}

/** 📌️ Registers `root` as a candidate "active shell" — called once per mounted `FrameworkOsShell`.
 * The first (and, on a single-shell page, only) registered root starts active so keyboard dispatch works
 * immediately, before any pointer/focus activity. Returns an unregister function. */
export function registerShellActivityRoot(root: HTMLElement): () => void {
  installShellActivityListeners();
  const counts = shellSubscribers.current;
  counts.set(root, (counts.get(root) ?? 0) + 1);
  shellActivityRoots.add(root);
  if (activeShellRootValue.current === null) setActiveShellRoot(root);
  let registered = true;
  return () => {
    if (!registered) return;
    registered = false;
    const remaining = (counts.get(root) ?? 1) - 1;
    if (remaining > 0) {
      counts.set(root, remaining);
      return;
    }
    counts.delete(root);
    shellActivityRoots.delete(root);
    if (activeShellRootValue.current === root) setActiveShellRoot(shellActivityRoots.values().next().value ?? null);
  };
}

/** 👑️ The shell root most recently interacted with, among registered roots — `null` before any
 * shell has registered. */
export function activeShellRoot(): HTMLElement | null {
  return activeShellRootValue.current;
}

/** 🎯️ The innermost editor owns a direct event. Page-level shortcuts follow the active shell. */
export function shellOwnsInputV1(root: HTMLElement | null, target: EventTarget | null): boolean {
  if (!root || !target) return false;
  const page = root.ownerDocument;
  if (target === page.defaultView || target === page || target === page.body || target === page.documentElement) return activeShellRoot() === root;
  const owner = resolveActiveShellRoot(target);
  if (owner) return owner === root;
  if (!(target instanceof Element)) return false;
  const scope = target.closest("[data-shell-id]");
  return scope ? scope === root.closest("[data-shell-id]") : root.contains(target);
}

/** 🧭️ Resolve a direct target before falling back to the active editor for page-level events. */
export function shellInputRootV1(target: EventTarget | null): HTMLElement | null {
  if (!target || typeof document === "undefined") return null;
  if (target === document || target === document.body || target === document.documentElement || target === document.defaultView) return activeShellRoot();
  return resolveActiveShellRoot(target) ?? (target instanceof Element ? target.closest<HTMLElement>("[data-shell-id]") : null);
}

/** 🪟️ Observe which editor receives page-level input. */
export function subscribeShellActivityV1(listener: () => void): () => void {
  shellActivitySubscribers.add(listener);
  return () => void shellActivitySubscribers.delete(listener);
}

/** 🪟️ Collect local floating layers, falling back to page-level layers when the editor has none. */
export function shellInputLayersV1(target: EventTarget | null, selector: string): HTMLElement[] {
  if (typeof document === "undefined") return [];
  const root = shellInputRootV1(target);
  const page = root?.ownerDocument ?? (target instanceof Node ? target.ownerDocument : null) ?? document;
  const local: HTMLElement[] = [];
  const global: HTMLElement[] = [];
  for (const layer of page.querySelectorAll<HTMLElement>(selector)) {
    const owner = shellInputRootV1(layer);
    if (owner === root) local.push(layer);
    else if (!owner) global.push(layer);
  }
  return local.length ? local : global;
}
