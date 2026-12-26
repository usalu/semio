/** ⌨️ Holds keys and button clicks while a command that can change what they mean is unsettled, in one order with the viewport's pointer input. Cancelling never waits for longer than the command itself. */
import { useEffect } from "../../⚛️react-port/🟦️.ts";
import { shellInputBarrierV1, type HeldDeliveryV1, type InputBarrierV1 } from "../../🚦️input-order/🟦️.ts";
import { useHeldInputFlushV1 } from "../../🚦️input-order/⚛️use/🟦️.ts";
import type { RaiseTransientNotice } from "../🍞️transient-notice/📣️port/🟦️.ts";

const CONTROL_SELECTOR = 'button,a[href],[role="button"],[role="menuitem"],[role="menuitemcheckbox"],[role="menuitemradio"],[role="option"],[role="tab"],[role="switch"],input[type="checkbox"],input[type="radio"]';
const PASSING_SELECTOR = '[data-semio-world-3d],.semio-world-3d-host,[data-slot*="cancel"],[data-semio-cancel],[data-semio-browser-recovery]';
const EDITABLE_SELECTOR = 'input:not([type="checkbox"]):not([type="radio"]),textarea,select,[contenteditable="true"]';
const HELD_KEYS: ReadonlySet<string> = new Set(["Enter", "Escape", "Backspace", "Delete"]);
const KEY_FIELDS = ["bubbles", "cancelable", "composed", "key", "code", "location", "repeat", "ctrlKey", "shiftKey", "altKey", "metaKey"] as const;
const CLICK_FIELDS = ["bubbles", "cancelable", "composed", "detail", "button", "ctrlKey", "shiftKey", "altKey", "metaKey"] as const;

/** 🔑️ Whether this key is a shell input: a chord or a plain character outside a text field, or a key that submits or leaves one. Focus movement and arrows stay with the browser. */
export function heldKeyV1(event: KeyboardEvent, target: EventTarget | null): boolean {
  const editable = target instanceof Element && target.closest(EDITABLE_SELECTOR) !== null;
  if (editable) return event.key === "Enter" || event.key === "Escape";
  return event.key.length === 1 || HELD_KEYS.has(event.key);
}

const ARROW_KEYS: ReadonlySet<string> = new Set(["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "Home", "End"]);
const NAVIGATED_SELECTOR = '[role="application"],[role="tree"],[role="treegrid"],[role="grid"],[role="listbox"],[role="menu"],[role="menubar"],[role="tablist"]';

/** 🧭️ Whether this key moves inside a widget that handles arrows itself. It may not overtake a held Enter, which acts on where the arrows are then. */
const navigatesV1 = (event: KeyboardEvent, target: Element): boolean => ARROW_KEYS.has(event.key) && target.closest("input,textarea,select,[contenteditable=\"true\"]") === null && target.closest(NAVIGATED_SELECTOR) !== null;

/** ⌨️ Whether this key only writes into a text field. */
const writesV1 = (event: KeyboardEvent): boolean => !event.ctrlKey && !event.metaKey && !event.altKey && (event.key.length === 1 || event.key === "Backspace");

/** ✍️ Does in `field` what the key would have done when it was pressed: a replayed key event types nothing by itself. */
function writeIntoV1(field: HTMLInputElement | HTMLTextAreaElement, key: string): void {
  const start = field.selectionStart ?? field.value.length;
  const end = field.selectionEnd ?? start;
  if (key === "Backspace") field.setRangeText("", start === end ? Math.max(0, start - 1) : start, end, "end");
  else field.setRangeText(key, start, end, "end");
  field.dispatchEvent(new InputEvent("input", { bubbles: true }));
}

const textFieldV1 = (element: EventTarget | null): HTMLInputElement | HTMLTextAreaElement | null =>
  element instanceof HTMLTextAreaElement || (element instanceof HTMLInputElement && element.type !== "checkbox" && element.type !== "radio") ? element : null;

export function useShellHeldControlsV1(rootRef: { readonly current: HTMLElement | null }, language: string | undefined, raise: RaiseTransientNotice, barrier: InputBarrierV1 = shellInputBarrierV1): void {
  const queue = useHeldInputFlushV1(barrier, language, raise);

  useEffect(() => {
    const ours = (target: EventTarget | null): target is Element => target instanceof Element && (rootRef.current?.contains(target) === true || target === document.body || rootRef.current?.closest("[data-shell-id]")?.contains(target) === true);
    const hold = (event: Event, press: boolean, deliver: () => HeldDeliveryV1) => {
      if (!queue.held.offer({ press, turns: true, deliver }, false)) return;
      event.stopImmediatePropagation();
      event.preventDefault();
    };
    const key = (event: KeyboardEvent) => {
      const target = event.target;
      if (!ours(target)) return;
      const writes = writesV1(event);
      const typedBehind = writes && textFieldV1(target) !== null && queue.held.size() > 0;
      const movedBehind = queue.held.size() > 0 && navigatesV1(event, target);
      if (!typedBehind && !movedBehind && !heldKeyV1(event, target)) return;
      const init = Object.fromEntries(KEY_FIELDS.map((field) => [field, event[field]]));
      const key = event.key;
      hold(event, true, () => {
        const field = writes ? (textFieldV1(document.activeElement) ?? textFieldV1(target)) : null;
        if (field?.isConnected) writeIntoV1(field, key);
        else (target.isConnected ? target : document.body).dispatchEvent(new KeyboardEvent("keydown", init));
        return "used";
      });
    };
    const click = (event: MouseEvent) => {
      const target = event.target;
      if (!ours(target) || target.closest(PASSING_SELECTOR)) return;
      const control = target.closest<HTMLElement>(CONTROL_SELECTOR);
      if (!control) return;
      const init = Object.fromEntries(CLICK_FIELDS.map((field) => [field, event[field]]));
      hold(event, true, () => {
        if (!control.isConnected) return "gone";
        if ((control as HTMLButtonElement).disabled) return "off";
        control.dispatchEvent(new MouseEvent("click", init));
        return "used";
      });
    };
    window.addEventListener("keydown", key, true);
    window.addEventListener("click", click, true);
    return () => {
      window.removeEventListener("keydown", key, true);
      window.removeEventListener("click", click, true);
    };
  }, [rootRef, queue]);
}
