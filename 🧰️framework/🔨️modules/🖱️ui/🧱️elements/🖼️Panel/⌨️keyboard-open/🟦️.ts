import type { KeyboardEvent } from "react";
import { ESCAPE_RANK_FOCUSED_V1, registerEscapeSurfaceV1 } from "../../../🔨️modules/🪟️window-pane-exclusivity/🟦️.ts";
import { reactHostPort } from "../../🔌️Ports/⚛️react/🟦️.ts";

type Pending = { readonly source: HTMLButtonElement; readonly tabId: string; readonly cancel: () => void };
const pending = new WeakMap<Document | HTMLElement, Map<string, Pending>>();

/** ⌨️ Records a focused keyboard activation before folded chrome unmounts. */
export function notePanelKeyboardOpenV1(event: Pick<MouseEvent, "detail" | "target" | "currentTarget">, shell: Document | HTMLElement, anchor: string): void {
  const target = event.target;
  const current = event.currentTarget;
  const doc = shell instanceof Document ? shell : shell.ownerDocument;
  if (event.detail !== 0 || !(target instanceof Element) || !(current instanceof Element)) return;
  const source = target.closest<HTMLButtonElement>("button[data-tab-id]");
  if (!source || !current.contains(source) || !shell.contains(source) || doc.activeElement !== source || !source.dataset.tabId) return;
  let scopes = pending.get(shell);
  if (!scopes) pending.set(shell, scopes = new Map());
  scopes.get(anchor)?.cancel();
  let timer: ReturnType<typeof setTimeout>;
  const cancel = () => {
    if (scopes!.get(anchor)?.cancel !== cancel) return;
    scopes!.delete(anchor);
    doc.removeEventListener("focusin", onFocus, true);
    doc.removeEventListener("pointerdown", onPointer, true);
    clearTimeout(timer);
  };
  const onFocus = (next: FocusEvent) => { if (next.target !== source) cancel(); };
  const onPointer = () => cancel();
  scopes.set(anchor, { source, tabId: source.dataset.tabId, cancel });
  doc.addEventListener("focusin", onFocus, true);
  doc.addEventListener("pointerdown", onPointer, true);
  timer = setTimeout(cancel, 1000);
}

const CONTROLS = 'input,textarea,select,button,a[href],summary,[contenteditable="true"],[tabindex]';
const UNREACHABLE = ':disabled,[tabindex="-1"],[role="separator"],[type="hidden"],[data-slot="scroll-area"]';

/** 🎯️ The first control of the panel body a Tab would reach. */
function firstControl(body: HTMLElement): HTMLElement | undefined {
  return Array.from(body.querySelectorAll<HTMLElement>(CONTROLS)).find((element) => !element.matches(UNREACHABLE) && element.closest('[inert],[hidden],[aria-hidden="true"]') === null);
}

/** 🚪️ Transfers one still-valid activation into the newly mounted panel: to the first control of its body, else to its open tab. Answers the pressed tab. */
export function focusPanelKeyboardOpenV1(shell: Document | HTMLElement, anchor: string, tabId: string | undefined, body: HTMLElement): HTMLButtonElement | null {
  const record = pending.get(shell)?.get(anchor);
  if (!record) return null;
  record.cancel();
  const doc = body.ownerDocument;
  if (record.tabId !== tabId || !shell.contains(body) || (doc.activeElement !== record.source && !(doc.activeElement === doc.body && !record.source.isConnected))) return null;
  const tabs = body.closest('[data-slot="panel"]')?.querySelectorAll<HTMLButtonElement>("button[data-tab-id]") ?? [];
  const target = firstControl(body) ?? Array.from(tabs).find((item) => item.dataset.tabId === tabId && !item.disabled);
  target?.focus();
  return target !== undefined && doc.activeElement === target ? record.source : null;
}

let keyboardLast = false;
if (typeof document !== "undefined") {
  document.addEventListener("keydown", () => { keyboardLast = true; }, true);
  document.addEventListener("pointerdown", () => { keyboardLast = false; }, true);
}

/** 🫧️ Whether something inside the panel takes this Escape first: an open menu, list or dialog, or a field with text still to give up. A field holding an uncommitted draft says so with `data-draft-dirty`, which the arbiter honours itself. */
function panelEscapeYieldsV1(target: Element, scope: Element): boolean {
  const layer = target.closest('[role="menu"],[role="listbox"],[role="dialog"]');
  if (layer !== null && layer !== scope && scope.contains(layer)) return true;
  if (target.getAttribute("aria-expanded") === "true" && target.matches('[role="combobox"]')) return true;
  return target.matches('input[type="search"],[role="searchbox"]') && (target as HTMLInputElement).value !== "";
}

/** 🪟️ Serves the keyboard of a panel: a keyboard opening moves the focus into it, one Escape pressed inside closes it ahead of the window and the drawing, and the focus returns to the tab that opened it. */
export function usePanelKeyboardOpenV1({ root, anchor, visible, tabId, body, onClose }: {
  readonly root?: HTMLElement;
  readonly anchor: string;
  readonly visible: boolean;
  readonly tabId?: string;
  readonly body: { readonly current: HTMLElement | null };
  readonly onClose?: () => void;
}): void {
  const opened = reactHostPort.useRef<HTMLButtonElement | null>(null);
  const escaped = reactHostPort.useRef<string | null>(null);
  const close = reactHostPort.useRef(onClose);
  close.current = onClose;
  reactHostPort.useEffect(() => {
    const shell = root ?? document;
    if (!visible) {
      const source = opened.current, left = escaped.current;
      const lost = document.activeElement === null || document.activeElement === document.body;
      opened.current = null;
      escaped.current = null;
      if (left === null && (source === null || !lost)) return;
      const remounted = Array.from(shell.querySelectorAll<HTMLButtonElement>("[data-anchor] button[data-tab-id]"))
        .find((button) => button.closest("[data-anchor]")?.getAttribute("data-anchor") === anchor && button.dataset.tabId === (left ?? source?.dataset.tabId));
      (source?.isConnected ? source : remounted)?.focus();
      return;
    }
    if (body.current) opened.current = focusPanelKeyboardOpenV1(shell, anchor, tabId, body.current) ?? opened.current;
  }, [root, anchor, visible, tabId, body]);
  const dismissible = visible && onClose !== undefined;
  reactHostPort.useEffect(() => {
    if (!dismissible) return;
    return registerEscapeSurfaceV1(ESCAPE_RANK_FOCUSED_V1, (event) => {
      const scope = body.current?.closest('[data-slot="panel"]') ?? body.current;
      const target = event.target;
      if (!(target instanceof Element) || !scope?.contains(target) || panelEscapeYieldsV1(target, scope) || !close.current) return false;
      escaped.current = tabId ?? "";
      close.current();
      return true;
    });
  }, [dismissible, tabId, body]);
}

/** 📱️ Serves the keyboard of the phone's panel sheet: opened from the keyboard it takes the focus, and one Escape closes it and gives the focus back to the control that opened it. */
export function usePanelSheetKeyboardV1({ body, sheetRef, mounted, onClose }: { readonly body: { readonly current: HTMLElement | null }; readonly sheetRef: { readonly current: HTMLElement | null }; readonly mounted: boolean; readonly onClose?: () => void }): void {
  const close = reactHostPort.useRef(onClose);
  close.current = onClose;
  reactHostPort.useEffect(() => {
    const content = body.current;
    const sheet = sheetRef.current;
    if (!mounted || !sheet) return;
    const active = sheet.ownerDocument.activeElement;
    const layout = sheet.closest('[data-slot="layout"]');
    const opener = active instanceof HTMLElement && layout !== null && active.closest('[data-slot="layout"]') === layout && !sheet.contains(active) ? active : null;
    if (keyboardLast && opener) ((content && firstControl(content)) || firstControl(sheet))?.focus();
    return registerEscapeSurfaceV1(ESCAPE_RANK_FOCUSED_V1, (event) => {
      const target = event.target;
      if (!(target instanceof Element) || !(sheet.contains(target) || target === opener) || panelEscapeYieldsV1(target, sheet) || !close.current) return false;
      if (opener?.isConnected) opener.focus({ preventScroll: true });
      close.current();
      return true;
    });
  }, [mounted, body, sheetRef]);
}
