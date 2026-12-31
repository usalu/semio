/** 🔎️ An app's declared find: reveal its panel tab, move the keyboard into its query field, and give the keyboard back to the canvas on Escape. */
import { SEARCH_LINE_REVEAL_EVENT_V1 } from "../../../../../../../../🔨️modules/🖱️ui/🧱️elements/🔍️WindowSearch/🟦️.tsx";
import { type AppFindPanelV1 } from "../../../../../../../../🔨️modules/🛂️manifest/⌨️shortcuts/🟦️.ts";
import { findPanelTabInDock, findPanelTabPath, shellOwnsInputV1, type Anchor, type PanelDock, type PanelTabNode } from "@semio-tech/ui-react";

const SURFACE = "[data-window-instance-id][tabindex=\"0\"]";
const FIELD = "data-ui-node-key";

/** 🧭️ A presented panel tab's dock anchor and path. A null anchor denotes the mobile drawer. */
export type PanelTabLocationV1 = { readonly anchor: Anchor | null; readonly path: readonly string[] };

/** 🗺️ Resolves the current arrangement, including moved and nested desktop tabs. */
export function panelTabLocationV1(dock: PanelDock, mobileTabs: readonly PanelTabNode[] | null, tab: string): PanelTabLocationV1 | null {
  const anchor = mobileTabs ? null : findPanelTabInDock(dock, tab)?.anchor;
  const tabs = anchor ? dock.anchors[anchor] : mobileTabs;
  const path = tabs && findPanelTabPath(tabs, tab);
  return path ? { anchor: anchor ?? null, path } : null;
}

/** 🗓️ Runs `work` after the next paint. */
export type AppFindSchedulerV1 = (work: () => void) => void;

const afterPaint: AppFindSchedulerV1 = (work) => void requestAnimationFrame(work);

/** 🎯️ Focuses and selects an owned query field while waiting for its panel to mount. */
export function focusAppFindFieldV1(root: HTMLElement, fieldKey: string, {
  panel = () => root, schedule = afterPaint, current = () => true,
}: {
  readonly panel?: () => HTMLElement | null;
  readonly schedule?: AppFindSchedulerV1;
  readonly current?: () => boolean;
} = {}): void {
  const focus = (attempts: number) => {
    if (!root.isConnected || !current()) return;
    const mounted = panel();
    const field = mounted && [...mounted.querySelectorAll<HTMLElement>(`[${FIELD}]`)].find(
      (element) => element.getAttribute(FIELD) === fieldKey && !element.matches(":disabled") && shellOwnsInputV1(root, element),
    );
    if (field) {
      field.focus();
      if (field === field.ownerDocument.activeElement) {
        if (field instanceof HTMLInputElement || field instanceof HTMLTextAreaElement) field.select();
        return;
      }
    }
    if (attempts > 1) schedule(() => focus(attempts - 1));
  };
  focus(60);
}

/** ⌨️ Admits a worksheet surface, its clean cell editor, or its own Find query. */
export function windowFindOwnsTargetV1(root: HTMLElement, windowId: string, inputPrefix: string, target: EventTarget | null, editable: boolean): boolean {
  if (!(target instanceof Element) || !shellOwnsInputV1(root, target) || target.closest('[data-slot="window"]')?.id !== windowId) return false;
  if (!editable) return true;
  if (!(target instanceof HTMLInputElement)) return false;
  if (target.dataset.slot === "input" && target.id.startsWith(inputPrefix) && target.closest('[data-slot="search"]')) return true;
  return target.hasAttribute("data-ui-node-id") && target.dataset.draftDirty !== "true" && target.closest('[role="gridcell"][data-table-column-index]') !== null;
}

/** 🪟️ Focuses one originating window's published query while its request remains current. */
export function focusWindowFindV1(root: HTMLElement, windowId: string, inputPrefix: string, current: () => boolean, schedule: AppFindSchedulerV1 = afterPaint, attempts = 60): void {
  if (!root.isConnected || !current()) return;
  const window = [...root.querySelectorAll<HTMLElement>('[data-slot="window"]')].find((entry) => entry.id === windowId && shellOwnsInputV1(root, entry));
  const search = window?.querySelector<HTMLElement>('[data-slot="search"]');
  const field = search?.querySelector<HTMLInputElement>('[data-slot="input"]');
  if (search?.dataset.active === "true" && field && !field.disabled && field.id.startsWith(inputPrefix)) {
    field.focus({ preventScroll: true });
    return;
  }
  if (search && field?.id.startsWith(inputPrefix)) window?.querySelector('[data-slot="window-body"]')?.dispatchEvent(new CustomEvent(SEARCH_LINE_REVEAL_EVENT_V1));
  if (attempts > 1) schedule(() => focusWindowFindV1(root, windowId, inputPrefix, current, schedule, attempts - 1));
}

/** ⎋️ Returns Escape from the declared panel query to a canvas in the owning shell after the field handles the key. */
export function installAppFindEscapeV1(owner: HTMLElement, find: AppFindPanelV1, later: AppFindSchedulerV1 = (work) => void setTimeout(work)): () => void {
  let surface: HTMLElement | null = null;
  let installed = true;
  const remember = (event: Event) => {
    const held = event.target instanceof Element ? event.target.closest<HTMLElement>(SURFACE) : null;
    if (held && shellOwnsInputV1(owner, held)) surface = held;
  };
  const leave = (event: Event) => {
    if (!("key" in event) || event.key !== "Escape" || !(event.target instanceof Element) || event.target.getAttribute(FIELD) !== find.fieldKey) return;
    if (!shellOwnsInputV1(owner, event.target)) return;
    const panel = event.target.closest<HTMLElement>('[data-panel-visible="true"][data-active-tab-id]');
    if (panel?.dataset.activeTabId !== find.panelTabId) return;
    later(() => {
      if (!installed || !owner.isConnected) return;
      const target = surface?.isConnected && shellOwnsInputV1(owner, surface) ? surface
        : [...owner.querySelectorAll<HTMLElement>(SURFACE)].find((entry) => shellOwnsInputV1(owner, entry));
      target?.focus();
    });
  };
  owner.addEventListener("focusin", remember, true);
  owner.addEventListener("keydown", leave, true);
  return () => {
    installed = false;
    owner.removeEventListener("focusin", remember, true);
    owner.removeEventListener("keydown", leave, true);
  };
}
