/** 🎯️ Routes a printable key only for its active mode window and preserves focus ownership through the microtask. */
import { focusActiveSearchInput, queryWindowSearchInput, routeWindowSearchKeydown, type SearchSpec } from "../../🔍️WindowSearch/🟦️.tsx";

export function routeModeWindowSearchKeydownV1(root: HTMLElement | null, currentRoot: () => HTMLElement | null, search: SearchSpec | undefined, event: KeyboardEvent): boolean {
  const target = event.target;
  if (!root || !(target instanceof Node) || !root.contains(target)) return false;
  const field = queryWindowSearchInput(true, target) ?? queryWindowSearchInput(false, target);
  if (!field || field.disabled || !root.contains(field)) return false;
  const focused = root.ownerDocument.activeElement;
  if (!routeWindowSearchKeydown(search, event)) return false;
  event.preventDefault();
  event.stopPropagation();
  queueMicrotask(() => {
    if (currentRoot() !== root || !root.isConnected || !root.contains(target) || !root.contains(field) || root.ownerDocument.activeElement !== focused) return;
    if ((queryWindowSearchInput(true, target) ?? queryWindowSearchInput(false, target)) !== field) return;
    focusActiveSearchInput(target);
  });
  return true;
}
