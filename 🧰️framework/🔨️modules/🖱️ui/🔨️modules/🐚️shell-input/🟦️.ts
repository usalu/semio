import { ephemeralBox, ephemeralSet } from "@semio-tech/framework-transient";

interface ShellPage {
  readonly roots: Map<HTMLElement, number>;
  readonly ancestors: Map<HTMLElement, readonly HTMLElement[]>;
  active: HTMLElement | null;
}

const pages = ephemeralBox("framework.ui.shell.pages", new WeakMap<Document, ShellPage>());
const shellActivitySubscribers = ephemeralSet<() => void>("framework.modules.ui.elements.core.ShellScope.component.tsx.shellActivitySubscribers");

function pageOf(target: EventTarget | null): Document | null {
  if (!target) return null;
  if ((target as Node).nodeType === 9) return target as Document;
  return (target as Node).ownerDocument ?? (target as Window).document ?? null;
}

function pageTarget(page: Document, target: EventTarget): boolean {
  return target === page.body || target === page.documentElement || target === page || (target as Window).document === page;
}

function setActiveShellRoot(state: ShellPage, next: HTMLElement | null): void {
  if (state.active === next) return;
  state.active = next;
  shellActivitySubscribers.forEach(notify => notify());
}

function resolveActiveShellRoot(target: EventTarget | null, state: ShellPage | undefined): HTMLElement | null {
  if (!state) return null;
  for (let node = target as HTMLElement | null; node; node = node.parentElement) {
    if (state.roots.has(node)) return node;
  }
  return null;
}

function ancestorsOf(root: HTMLElement): HTMLElement[] {
  const ancestors: HTMLElement[] = [];
  for (let node = root.parentElement; node; node = node.parentElement) ancestors.push(node);
  return ancestors;
}

function onActivity(event: Event): void {
  const state = pages.current.get(event.currentTarget as Document);
  const root = resolveActiveShellRoot(event.target, state);
  if (state && root) { state.ancestors.set(root, ancestorsOf(root)); setActiveShellRoot(state, root); }
}

/** 📌️ Keep one pair of activity listeners per document while its shells are mounted. */
export function registerShellActivityRoot(root: HTMLElement): () => void {
  const page = root.ownerDocument;
  let state = pages.current.get(page);
  if (!state) {
    state = { roots: new Map(), ancestors: new Map(), active: null };
    pages.current.set(page, state);
    page.addEventListener("pointerdown", onActivity, true);
    page.addEventListener("focusin", onActivity, true);
  }
  const { roots } = state;
  roots.set(root, (roots.get(root) ?? 0) + 1);
  state.ancestors.set(root, ancestorsOf(root));
  if (!state.active) setActiveShellRoot(state, root);
  let registered = true;
  return () => {
    if (!registered) return;
    registered = false;
    const count = roots.get(root) ?? 0;
    if (count > 1) {
      roots.set(root, count - 1);
      return;
    }
    const ancestors = root.parentElement ? ancestorsOf(root) : state.ancestors.get(root) ?? [];
    roots.delete(root);
    state.ancestors.delete(root);
    if (!roots.size) {
      page.removeEventListener("pointerdown", onActivity, true);
      page.removeEventListener("focusin", onActivity, true);
      pages.current.delete(page);
    }
    if (state.active === root) setActiveShellRoot(state, ancestors.find(candidate => candidate.isConnected && roots.has(candidate)) ?? [...roots.keys()].find(candidate => candidate.isConnected) ?? null);
  };
}

/** 👑️ Most recently active registered shell on a page. */
export function activeShellRoot(page: Document | undefined = globalThis.document): HTMLElement | null {
  return page ? pages.current.get(page)?.active ?? null : null;
}

/** 🎯️ The innermost editor owns a direct event. Page-level shortcuts follow the active shell. */
export function shellOwnsInputV1(root: HTMLElement | null, target: EventTarget | null): boolean {
  if (!root || !target || pageOf(target) !== root.ownerDocument) return false;
  const page = root.ownerDocument;
  if (pageTarget(page, target)) return activeShellRoot(page) === root;
  const owner = resolveActiveShellRoot(target, pages.current.get(page));
  if (owner) return owner === root;
  if ((target as Node).nodeType !== 1) return false;
  const scope = (target as Element).closest("[data-shell-id]");
  return scope ? scope === root.closest("[data-shell-id]") : root.contains(target as Node);
}

/** 🧭️ Resolve a direct target before falling back to the active editor for page-level events. */
export function shellInputRootV1(target: EventTarget | null): HTMLElement | null {
  const page = pageOf(target);
  if (!page || !target) return null;
  if (pageTarget(page, target)) return activeShellRoot(page);
  return resolveActiveShellRoot(target, pages.current.get(page)) ?? ((target as Node).nodeType === 1 ? (target as Element).closest<HTMLElement>("[data-shell-id]") : null);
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
  const page = root?.ownerDocument ?? pageOf(target) ?? document;
  const local: HTMLElement[] = [];
  const global: HTMLElement[] = [];
  for (const layer of page.querySelectorAll<HTMLElement>(selector)) {
    const owner = shellInputRootV1(layer);
    if (owner === root) local.push(layer);
    else if (!owner) global.push(layer);
  }
  return local.length ? local : global;
}
