/** 🧭️ Only enabled triggers owned by this list participate in keyboard traversal. */
export function enabledTabs(list: Element): HTMLButtonElement[] {
  return Array.from(list.querySelectorAll<HTMLButtonElement>('[role="tab"]:not(:disabled)')).filter(tab => tab.closest('[role="tablist"]') === list);
}

type TabKey = Pick<KeyboardEvent, "key" | "altKey" | "ctrlKey" | "metaKey" | "shiftKey" | "preventDefault" | "stopPropagation"> & { currentTarget: HTMLButtonElement };

/** ⌨️ Moves focus within the current strip, leaving activation to the owning control. */
export function focusTabByKey(event: TabKey, orientation: "horizontal" | "vertical", dir: "ltr" | "rtl"): HTMLButtonElement | undefined {
  if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
  const previous = orientation === "vertical" ? "ArrowUp" : dir === "rtl" ? "ArrowRight" : "ArrowLeft";
  const next = orientation === "vertical" ? "ArrowDown" : dir === "rtl" ? "ArrowLeft" : "ArrowRight";
  if (![previous, next, "Home", "End"].includes(event.key)) return;
  const list = event.currentTarget.closest('[role="tablist"]');
  if (!list) return;
  const tabs = enabledTabs(list);
  const index = tabs.indexOf(event.currentTarget);
  if (index < 0) return;
  const offset = event.key === previous ? -1 : 1;
  const target = event.key === "Home" ? tabs[0] : event.key === "End" ? tabs.at(-1) : tabs[(index + offset + tabs.length) % tabs.length];
  event.preventDefault();
  event.stopPropagation();
  target?.focus();
  return target;
}
