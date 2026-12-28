/** ⌨️ Holds keys and button clicks while a command that can change what they mean is unsettled, in one order with the viewport's pointer input. Cancelling never waits for longer than the command itself. */
import { shellOwnsInputV1 } from "@semio-tech/ui-react";
import { captureEditorInputOwner, isEditableEventTarget } from "../../⌨️editor-input/🟦️.ts";
import { useEffect } from "../../⚛️react-port/🟦️.ts";
import { bindInputBarrierToEventV1, inputBarrierForRootV1, type HeldDeliveryV1, type InputBarrierV1 } from "../../🚦️input-order/🟦️.ts";
import { useHeldInputFlushV1 } from "../../🚦️input-order/⚛️use/🟦️.ts";
import type { RaiseTransientNotice } from "../🍞️transient-notice/📣️port/🟦️.ts";

const CONTROL_SELECTOR = 'button,a[href],[role="button"],[role="menuitem"],[role="menuitemcheckbox"],[role="menuitemradio"],[role="option"],[role="tab"],[role="switch"],input[type="checkbox"],input[type="radio"]';
const PASSING_SELECTOR = '[data-semio-world-3d],.semio-world-3d-host,[data-slot*="cancel"],[data-semio-cancel],[data-semio-browser-recovery]';
const HELD_KEYS: ReadonlySet<string> = new Set(["Enter", "Escape", "Backspace", "Delete"]);
const KEY_FIELDS = ["bubbles", "cancelable", "composed", "key", "code", "location", "repeat", "ctrlKey", "shiftKey", "altKey", "metaKey"] as const;
const CLICK_FIELDS = ["bubbles", "cancelable", "composed", "detail", "button", "ctrlKey", "shiftKey", "altKey", "metaKey"] as const;

/** 🔑️ Whether this key is a shell input: a chord or a plain character outside a text field, or a key that submits or leaves one. Focus movement and arrows stay with the browser. */
export function heldKeyV1(event: KeyboardEvent, target: EventTarget | null): boolean {
  if (event.isComposing || event.defaultPrevented) return false;
  const editable = isEditableEventTarget(target) && !(target instanceof HTMLInputElement && (target.type === "checkbox" || target.type === "radio"));
  if (editable) return event.key === "Enter" || event.key === "Escape";
  return event.key.length === 1 || HELD_KEYS.has(event.key);
}

const ARROW_KEYS: ReadonlySet<string> = new Set(["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "Home", "End"]);
const NAVIGATED_SELECTOR = '[role="application"],[role="tree"],[role="treegrid"],[role="grid"],[role="listbox"],[role="menu"],[role="menubar"],[role="tablist"]';

/** 🧭️ Whether this key moves inside a widget that handles arrows itself. It may not overtake a held Enter, which acts on where the arrows are then. */
const navigatesV1 = (event: KeyboardEvent, target: Element): boolean => ARROW_KEYS.has(event.key) && !isEditableEventTarget(target) && target.closest(NAVIGATED_SELECTOR) !== null;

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
  element instanceof HTMLTextAreaElement || (element instanceof HTMLInputElement && element.selectionStart !== null) ? element : null;

/** ⌨️ Whether a captured key has the native button activation default that replay must restore. */
export const activatesButtonV1 = (event: Pick<KeyboardEvent, "isTrusted" | "key" | "ctrlKey" | "shiftKey" | "altKey" | "metaKey">): boolean =>
  event.isTrusted && event.key === "Enter" && !event.ctrlKey && !event.shiftKey && !event.altKey && !event.metaKey;

/** 🍔️ What a menu row would do, published by the row itself: a held choice keeps this and not the row, which is gone once its menu closes. */
type MenuActivationV1 = Readonly<{ run(): void; close(): void }>;
const menuActivationV1 = (control: Element | null): MenuActivationV1 | undefined => (control as (Element & { [key: symbol]: MenuActivationV1 | undefined }) | null)?.[Symbol.for("semio.menu-activation")];

export function useShellHeldControlsV1(rootRef: { readonly current: HTMLElement | null }, language: string | undefined, raise: RaiseTransientNotice, barrier: InputBarrierV1 = inputBarrierForRootV1(rootRef)): void {
  const queue = useHeldInputFlushV1(barrier, language, raise);

  useEffect(() => {
    const ours = (target: EventTarget | null): target is Element => target instanceof Element && shellOwnsInputV1(rootRef.current, target);
    const hold = (event: Event, press: boolean, deliver: () => HeldDeliveryV1): boolean => {
      if (!queue.held.offer({ press, turns: true, deliver }, false)) return false;
      event.stopImmediatePropagation();
      event.preventDefault();
      return true;
    };
    const choose = (event: Event, activation: MenuActivationV1) => {
      if (hold(event, true, () => (activation.run(), "used"))) activation.close();
    };
    const key = (event: KeyboardEvent) => {
      const target = event.target;
      if (event.isComposing || event.defaultPrevented || !ours(target)) return;
      const writes = writesV1(event);
      const typedBehind = writes && textFieldV1(target) !== null && queue.held.size() > 0;
      const movedBehind = queue.held.size() > 0 && navigatesV1(event, target);
      if (!typedBehind && !movedBehind && !heldKeyV1(event, target)) return;
      const chosen = event.key === "Enter" || event.key === " " ? menuActivationV1(target) : undefined;
      if (chosen) return choose(event, chosen);
      const init = Object.fromEntries(KEY_FIELDS.map((field) => [field, event[field]]));
      const key = event.key;
      const button = activatesButtonV1(event) && target instanceof HTMLButtonElement && document.activeElement === target && !target.matches(":disabled") ? target : null;
      const owns = captureEditorInputOwner(target);
      const original = writes ? textFieldV1(target) : null;
      hold(event, true, () => {
        if (!target.isConnected || !ours(target) || !owns(target)) return "gone";
        const focused = writes && !original ? textFieldV1(document.activeElement) : null;
        const field = original ?? (focused && ours(focused) && owns(focused) ? focused : null);
        if (field) {
          if (field.matches(":disabled") || field.readOnly || !textFieldV1(field)) return "off";
          writeIntoV1(field, key);
        } else {
          let clicked = false;
          const observeClick = () => { clicked = true; };
          button?.addEventListener("click", observeClick, true);
          let accepted: boolean;
          try {
            accepted = target.dispatchEvent(new KeyboardEvent("keydown", init));
          } finally {
            button?.removeEventListener("click", observeClick, true);
          }
          if (accepted && !clicked && button?.isConnected && !button.matches(":disabled") && button.getAttribute("aria-disabled") !== "true") button.click();
        }
        return "used";
      });
    };
    const click = (event: MouseEvent) => {
      const target = event.target;
      if (!ours(target) || target.closest(PASSING_SELECTOR)) return;
      const control = target.closest<HTMLElement>(CONTROL_SELECTOR);
      if (!control) return;
      const activation = menuActivationV1(control);
      if (activation) return choose(event, activation);
      const owns = captureEditorInputOwner(control);
      const init = Object.fromEntries(CLICK_FIELDS.map((field) => [field, event[field]]));
      hold(event, true, () => {
        if (!control.isConnected || !ours(control) || !owns(control)) return "gone";
        if ((control as HTMLButtonElement).disabled) return "off";
        control.dispatchEvent(new MouseEvent("click", init));
        return "used";
      });
    };
    const observePress = (event: MouseEvent) => {
      if (event.button === 0 && ours(event.target)) bindInputBarrierToEventV1(event, barrier);
    };
    window.addEventListener("mousedown", observePress, true);
    window.addEventListener("keydown", key, true);
    window.addEventListener("click", click, true);
    return () => {
      window.removeEventListener("mousedown", observePress, true);
      window.removeEventListener("keydown", key, true);
      window.removeEventListener("click", click, true);
    };
  }, [rootRef, queue, barrier]);
}
