import { treeOwns, treeElementById } from "../ownership.ts";

const focusable = 'button:not([disabled]),input:not([disabled]),textarea:not([disabled]),select:not([disabled]),a[href],[tabindex]:not([tabindex="-1"]),[contenteditable]:not([contenteditable="false"])';

type FocusOwner = { target: HTMLElement; id: string; path: readonly string[] };

/** 🪟️ A materialised row or spacer belongs to its nearest virtual window and tree. */
function windowElements(root: HTMLElement, window: HTMLElement, selector: string): HTMLElement[] {
  return Array.from(window.querySelectorAll<HTMLElement>(selector)).filter(element =>
    treeOwns(root, element) && element.closest("[data-tree-window-path]") === window
  );
}

/** 🎯️ Restore local focus after replacement or deliver a requested virtual row, until the user moves on. */
export function retainTreeWindowFocus(root: HTMLElement) {
  const document = root.ownerDocument;
  let owner: FocusOwner | undefined;
  let pending: { path: string; position: number } | undefined;
  const remember = (event: FocusEvent) => {
    if (!(event.target instanceof HTMLElement) || !treeOwns(root, event.target)) return;
    const row = event.target.closest<HTMLElement>('[data-tree-focus-path]');
    let path: string[] = [];
    try {
      const value: unknown = JSON.parse(row?.dataset.treeFocusPath ?? "[]");
      if (Array.isArray(value)) path = value.slice(-64).filter((id): id is string => typeof id === "string");
    } catch { path = []; }
    owner = {target:event.target, id:event.target.id, path};
  };
  const release = (event: FocusEvent) => {
    if (event.target !== owner?.target) return;
    const previous = owner;
    if (event.relatedTarget) { owner = undefined; return; }
    queueMicrotask(() => {
      if (owner === previous && previous?.target.isConnected) owner = undefined;
    });
  };
  const leave = (event: Event) => {
    pending = undefined;
    if (!(event.target instanceof Element) || !treeOwns(root, event.target)) owner = undefined;
  };
  const candidate = (element: HTMLElement | null): HTMLElement | undefined => {
    if (!element || !root.contains(element) || element.closest('[hidden],[inert],[aria-hidden="true"]')) return;
    if (element.matches('[role="treeitem"][tabindex]') || element.matches(focusable)) return element;
    return Array.from(element.querySelectorAll<HTMLElement>(focusable)).find(control => treeOwns(root, control) && !control.closest('[hidden],[inert],[aria-hidden="true"]'));
  };
  const seek = (window: HTMLElement, position: number): boolean => {
    const path = window.dataset.treeWindowPath;
    if (path === undefined || !treeOwns(root, window)) return false;
    const mounted = windowElements(root, window, "[data-tree-window-row]");
    const trailing = mounted.every(row => Number(row.getAttribute("aria-posinset")) < position);
    const edge = trailing ? "trailing" : "leading";
    const [spacer] = windowElements(root, window, `[data-tree-window-spacer="${edge}"]`);
    if (!spacer) return false;
    pending = { path, position };
    spacer.scrollIntoView({ block: trailing ? "start" : "end" });
    return true;
  };
  const observer = new MutationObserver(() => {
    if (!root.isConnected) return;
    if (pending) {
      const { path, position } = pending;
      for (const window of root.querySelectorAll<HTMLElement>("[data-tree-window-path]")) {
        if (window.dataset.treeWindowPath !== path || !treeOwns(root, window)) continue;
        const [row] = windowElements(root, window, `[data-tree-window-row][aria-posinset="${position}"]`);
        if (!row) continue;
        pending = undefined;
        row.focus({ preventScroll: true });
        return;
      }
      return;
    }
    if (!owner || owner.target.isConnected) return;
    if (document.activeElement && document.activeElement !== document.body) { owner = undefined; return; }
    let target = owner.id ? candidate(treeElementById(root, owner.id)) : undefined;
    for (let index = owner.path.length - 1; !target && index >= 0; index--) {
      const id = owner.path[index];
      if (id !== undefined) target = candidate(treeElementById(root, id));
    }
    owner = undefined;
    (target ?? root).focus({preventScroll:true});
  });
  root.addEventListener("focusin", remember);
  root.addEventListener("focusout", release);
  document.addEventListener("focusin", leave, true);
  document.addEventListener("pointerdown", leave, true);
  observer.observe(root, { childList: true, subtree: true, attributes: true, attributeFilter: ["aria-posinset", "data-tree-window-row"] });
  return {
    seek,
    dispose: () => {
      observer.disconnect();
      root.removeEventListener("focusin", remember);
      root.removeEventListener("focusout", release);
      document.removeEventListener("focusin", leave, true);
      document.removeEventListener("pointerdown", leave, true);
      pending = undefined;
      owner = undefined;
    },
  };
}
