const focusable = 'button:not([disabled]),input:not([disabled]),textarea:not([disabled]),select:not([disabled]),a[href],[tabindex]:not([tabindex="-1"]),[contenteditable]:not([contenteditable="false"])';

type FocusOwner = { target: HTMLElement; id: string; path: readonly string[] };

/** 🎯️ Retains local focus through row replacement without overriding a deliberate focus move. */
export function retainTreeFocus(root: HTMLElement): () => void {
  const document = root.ownerDocument;
  let owner: FocusOwner | undefined;
  const remember = (event: FocusEvent) => {
    if (!(event.target instanceof HTMLElement)) return;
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
    if (event.target instanceof Node && !root.contains(event.target)) owner = undefined;
  };
  const candidate = (element: HTMLElement | null): HTMLElement | undefined => {
    if (!element || !root.contains(element) || element.closest('[hidden],[inert],[aria-hidden="true"]')) return;
    if (element.matches(focusable)) return element;
    return Array.from(element.querySelectorAll<HTMLElement>(focusable)).find(control => !control.closest('[hidden],[inert],[aria-hidden="true"]'));
  };
  const observer = new MutationObserver(() => {
    if (!owner || owner.target.isConnected || !root.isConnected) return;
    if (document.activeElement && document.activeElement !== document.body) { owner = undefined; return; }
    let target = owner.id ? candidate(document.getElementById(owner.id)) : undefined;
    for (let index = owner.path.length - 1; !target && index >= 0; index--) {const id=owner.path[index];if(id!==undefined)target=candidate(document.getElementById(id));}
    owner = undefined;
    (target ?? root).focus({preventScroll:true});
  });
  root.addEventListener("focusin", remember);
  root.addEventListener("focusout", release);
  document.addEventListener("focusin", leave);
  document.addEventListener("pointerdown", leave, true);
  observer.observe(root, {childList:true, subtree:true});
  return () => {
    observer.disconnect();
    root.removeEventListener("focusin", remember);
    root.removeEventListener("focusout", release);
    document.removeEventListener("focusin", leave);
    document.removeEventListener("pointerdown", leave, true);
    owner = undefined;
  };
}

/** 🪟️ Carries a keyboard move across a virtual window: scrolls the unmounted edge into view, then focuses the addressed row once the host has mounted it; a pointer press or focus outside the tree cancels the pending move. */
export function retainTreeWindowFocus(root: HTMLElement): { seek: (owner: HTMLElement, position: number) => boolean; dispose: () => void } {
  const document = root.ownerDocument;
  let pending: { path: string; position: number } | undefined;
  const cancel = (event: Event) => {
    if (event.type === "pointerdown" || !(event.target instanceof Node) || !root.contains(event.target)) pending = undefined;
  };
  const observer = new MutationObserver(() => {
    if (!pending) return;
    const target = Array.from(root.querySelectorAll<HTMLElement>("[data-tree-window-path]"))
      .filter(owner => owner.dataset.treeWindowPath === pending?.path)
      .flatMap(owner => Array.from(owner.querySelectorAll<HTMLElement>("[data-tree-window-row]")))
      .find(row => row.getAttribute("aria-posinset") === String(pending?.position));
    if (!target) return;
    pending = undefined;
    target.focus({preventScroll:true});
  });
  const seek = (owner: HTMLElement, position: number): boolean => {
    const path = owner.dataset.treeWindowPath;
    if (path === undefined) return false;
    const mounted = Array.from(owner.querySelectorAll<HTMLElement>("[data-tree-window-row]"), row => Number(row.getAttribute("aria-posinset")));
    const trailing = position > Math.max(...mounted);
    const spacer = owner.querySelector<HTMLElement>(`[data-tree-window-spacer="${trailing ? "trailing" : "leading"}"]`);
    if (!spacer) return false;
    pending = {path, position};
    spacer.scrollIntoView({block:trailing ? "start" : "end"});
    return true;
  };
  document.addEventListener("focusin", cancel);
  document.addEventListener("pointerdown", cancel, true);
  observer.observe(root, {childList:true, subtree:true});
  return {
    seek,
    dispose: () => {
      observer.disconnect();
      document.removeEventListener("focusin", cancel);
      document.removeEventListener("pointerdown", cancel, true);
      pending = undefined;
    },
  };
}
