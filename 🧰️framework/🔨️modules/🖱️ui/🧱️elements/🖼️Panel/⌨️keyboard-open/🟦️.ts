import type { KeyboardEvent } from "react";
import { ESCAPE_OWNING_POPUPS_V1 } from "../../../🔨️modules/🪟️window-pane-exclusivity/🟦️.ts";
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

/** 🎯️ Transfers one still-valid activation to the matching newly mounted panel tab. */
export function focusPanelKeyboardOpenV1(shell: Document | HTMLElement, anchor: string, panel: HTMLElement): boolean {
  const record = pending.get(shell)?.get(anchor);
  if (!record) return false;
  record.cancel();
  const doc = panel.ownerDocument;
  if (!shell.contains(panel) || (doc.activeElement !== record.source && !(doc.activeElement === doc.body && !record.source.isConnected))) return false;
  const button = Array.from(panel.querySelectorAll<HTMLButtonElement>("button[data-tab-id]")).find((item) => item.dataset.tabId === record.tabId && !item.disabled);
  if (!button) return false;
  button.focus();
  return doc.activeElement === button;
}

/** 🪟️ Transfers a keyboard-open activation and returns Escape handling to the panel. */
export function usePanelKeyboardOpenV1({ root, anchor, visible, tabId, body, onClose }: {
  readonly root?: HTMLElement;
  readonly anchor: string;
  readonly visible: boolean;
  readonly tabId?: string;
  readonly body: { readonly current: HTMLElement | null };
  readonly onClose?: () => void;
}): (event: KeyboardEvent) => void {
  const opened = reactHostPort.useRef(false);
  const restore = reactHostPort.useRef(false);
  reactHostPort.useLayoutEffect(() => {
    const shell = root ?? document;
    if (!visible) {
      if (restore.current) {
        restore.current = false;
        Array.from(shell.querySelectorAll<HTMLButtonElement>('[data-anchor] button[data-tab-id]'))
          .find(button => button.closest("[data-anchor]")?.getAttribute("data-anchor") === anchor && button.dataset.tabId === tabId)?.focus();
      }
      opened.current = false;
      return;
    }
    const panel = body.current?.closest<HTMLElement>('[data-slot="panel"]');
    if (panel) opened.current = focusPanelKeyboardOpenV1(shell, anchor, panel);
  }, [root, anchor, visible, tabId, body]);
  return event => {
    if (!visible || !onClose || event.key !== "Escape" || event.defaultPrevented || event.nativeEvent.isComposing || (root ?? event.currentTarget.ownerDocument).querySelector(ESCAPE_OWNING_POPUPS_V1)) return;
    const target = event.target;
    if (target instanceof HTMLElement && (target.isContentEditable || target.closest("textarea,select,[role=dialog],[role=menu],[role=listbox]"))) return;
    if (target instanceof HTMLInputElement && (target.value || !target.matches('input[type="search"],[role="searchbox"]'))) return;
    event.preventDefault();
    event.stopPropagation();
    restore.current = opened.current;
    onClose();
  };
}
