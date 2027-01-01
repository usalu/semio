/** ⌨️ Holds keys and button clicks while a command that can change what they mean is unsettled, in one order with the viewport's pointer input. Cancelling never waits for longer than the command itself. */
import { shellOwnsInputV1 } from "@semio-tech/ui-react";
import { isPlainActivationKey } from "@semio-tech/ui/modules/dom-event-binding";
import { captureEditorInputOwner, captureInputIdentity, isEditableEventTarget, isEditorElement } from "../../⌨️editor-input/🟦️.ts";
import { useEffect } from "../../⚛️react-port/🟦️.ts";
import { bindInputBarrierToEventV1, heldEventCopyV1, inputBarrierForRootV1, type HeldDeliveryV1, type InputBarrierV1 } from "../../🚦️input-order/🟦️.ts";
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
  const editable = isEditableEventTarget(target) && !(isEditorElement(target) && target.matches('input[type="checkbox"],input[type="radio"]'));
  if (editable) return event.key === "Enter" || event.key === "Escape";
  return event.key.length === 1 || HELD_KEYS.has(event.key);
}

const DIRECTION_KEYS: ReadonlySet<string> = new Set(["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"]);
const ARROW_KEYS: ReadonlySet<string> = new Set([...DIRECTION_KEYS, "Home", "End"]);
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
  isEditorElement(element) && (element.tagName === "TEXTAREA" || (element.tagName === "INPUT" && (element as HTMLInputElement).selectionStart !== null)) ? element as HTMLInputElement | HTMLTextAreaElement : null;

/** ⌨️ Whether a captured key has the native button activation default that replay must restore. */
export const activatesButtonV1 = (event: Pick<KeyboardEvent, "isTrusted" | "key" | "ctrlKey" | "shiftKey" | "altKey" | "metaKey">): boolean =>
  event.isTrusted && event.key === "Enter" && isPlainActivationKey(event);

/** 🔐 Replay an activation only while the same enabled control still represents the same action. */
function captureControl(control: Element) {
  const current = captureInputIdentity(control, ["data-menu-action", "data-gesture-command", "data-semio-action", "data-semio-focus"]);
  const disabled = () => control.matches(':disabled,[aria-disabled="true"]');
  const unavailable = disabled();
  return () => !unavailable && !disabled() && current();
}

/** 🍔️ What a menu row would do, published by the row itself: a held choice keeps this and not the row, which is gone once its menu closes. */
type MenuActivationV1 = Readonly<{ owner(): HTMLElement | null; accepts(event: MouseEvent): boolean; run(): void; close(): void }>;
const menuActivationV1 = (control: Element | null): MenuActivationV1 | undefined => (control as (Element & { [key: symbol]: MenuActivationV1 | undefined }) | null)?.[Symbol.for("semio.menu-activation")];

export function useShellHeldControlsV1(rootRef: { readonly current: HTMLElement | null }, language: string | undefined, raise: RaiseTransientNotice, barrier: InputBarrierV1 = inputBarrierForRootV1(rootRef)): void {
  const queue = useHeldInputFlushV1(barrier, language, raise);

  useEffect(() => {
    const page = rootRef.current?.ownerDocument;
    const view = page?.defaultView;
    if (!page || !view) return;
    const ours = (target: EventTarget | null): target is Element => isEditorElement(target) && shellOwnsInputV1(rootRef.current, target);
    type HeldSpace = { target: Element; owns: (target: Element) => boolean; released: boolean; cancelled: boolean; pointers: Map<number, Element> };
    let space: HeldSpace | null = null;
    const canvasArrows = new Map<string, { target: Element; current(): boolean }>();
    let focusEpoch = 0;
    const replayed = new WeakSet<Event>();
    const hold = (event: Event, press: boolean, deliver: () => HeldDeliveryV1, hover = false): boolean => {
      if (!queue.held.offer({ press, turns: true, deliver }, hover)) return false;
      event.stopImmediatePropagation();
      event.preventDefault();
      return true;
    };
    const choose = (event: Event, activation: MenuActivationV1) => {
      const owner = activation.owner();
      const owns = owner && captureEditorInputOwner(owner);
      if (hold(event, true, () => {
        if (owner && (!owner.isConnected || !ours(owner) || !owns?.(owner))) return "gone";
        activation.run();
        return "used";
      })) activation.close();
    };
    const key = (event: KeyboardEvent) => {
      const target = event.target;
      if (event.isComposing || event.defaultPrevented || !ours(target)) return;
      const writes = writesV1(event);
      const typedBehind = writes && textFieldV1(target) !== null && queue.held.size() > 0;
      const movedBehind = queue.held.size() > 0 && navigatesV1(event, target);
      const canvasArrow = (queue.committing.now || barrier.busy() || queue.held.size() > 0)
        && target === page.activeElement && target.matches("[data-drawing-surface]")
        && !event.ctrlKey && !event.metaKey && DIRECTION_KEYS.has(event.key);
      if (!canvasArrow && !typedBehind && !movedBehind && !heldKeyV1(event, target)) return;
      const activates = isPlainActivationKey(event);
      const chosen = activates ? menuActivationV1(target) : undefined;
      if (chosen) return choose(event, chosen);
      const init = Object.fromEntries(KEY_FIELDS.map((field) => [field, event[field]]));
      const key = event.key;
      const button = activatesButtonV1(event) && target.tagName === "BUTTON" && page.activeElement === target && !target.matches(":disabled") ? target as HTMLButtonElement : null;
      const owns = captureEditorInputOwner(target);
      const epoch = focusEpoch;
      const canvasCurrent = () => focusEpoch === epoch && page.activeElement === target
        && target.isConnected && ours(target) && owns(target);
      const control = activates && target.closest(CONTROL_SELECTOR);
      const available = control && captureControl(control);
      const original = writes ? textFieldV1(target) : null;
      let heldSpace: HeldSpace | null = null;
      const held = hold(event, true, () => {
        if (heldSpace?.cancelled || (canvasArrow && !canvasCurrent())) return "gone";
        if (!target.isConnected || !ours(target) || !owns(target)) return "gone";
        if (available && !available()) return "off";
        const focused = writes && !original ? textFieldV1(page.activeElement) : null;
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
            accepted = target.dispatchEvent(new view.KeyboardEvent("keydown", init));
          } finally {
            button?.removeEventListener("click", observeClick, true);
          }
          if (accepted && !clicked && button?.isConnected && !button.matches(":disabled") && button.getAttribute("aria-disabled") !== "true") button.click();
        }
        return "used";
      });
      if (held && canvasArrow) canvasArrows.set(event.code || event.key, { target, current: canvasCurrent });
      if (held && event.code === "Space" && !event.repeat && !event.ctrlKey && !event.altKey && !event.metaKey && target.closest("[data-pixel-editing]")) {
        heldSpace = space = { target, owns, released: false, cancelled: false, pointers: new Map() };
      }
    };
    const gesture = (event: KeyboardEvent | PointerEvent) => {
      if (event.type === "keyup" && "key" in event) {
        const id = event.code || event.key;
        const arrow = canvasArrows.get(id);
        if (arrow) {
          canvasArrows.delete(id);
          if (event.target !== arrow.target || !arrow.current()) return;
          const init = Object.fromEntries(KEY_FIELDS.map((field) => [field, event[field]]));
          hold(event, false, () => {
            if (!arrow.current()) return "gone";
            arrow.target.dispatchEvent(new view.KeyboardEvent("keyup", init));
            return "used";
          });
          return;
        }
      }
      const current = space;
      if (!current || replayed.has(event)) return;
      let target: Element | undefined;
      if (event.type === "keyup") {
        if (!("code" in event) || event.code !== "Space" || current.released) return;
        current.released = true;
        target = current.target;
      } else {
        const pointer = event as PointerEvent;
        if (event.type === "pointerdown") {
          if (current.released || !ours(event.target) || !(event.target as Element).closest("[data-pixel-editing]")) return;
          current.pointers.set(pointer.pointerId, event.target as Element);
        } else if (!current.pointers.has(pointer.pointerId)) return;
        target = current.pointers.get(pointer.pointerId);
        if (event.type === "pointerup" || event.type === "pointercancel") current.pointers.delete(pointer.pointerId);
      }
      if (target) {
        const destination = target;
        const copy = heldEventCopyV1(event);
        replayed.add(copy);
        hold(event, event.type === "pointerdown", () => {
          if (current.cancelled || !destination.isConnected || !ours(destination) || !current.owns(destination)) return "gone";
          destination.dispatchEvent(copy);
          return "used";
        }, event.type === "pointermove");
      }
      if (current.released && current.pointers.size === 0) space = null;
    };
    const click = (event: MouseEvent) => {
      const target = event.target;
      if (!ours(target) || target.closest(PASSING_SELECTOR)) return;
      const control = target.closest<HTMLElement>(CONTROL_SELECTOR);
      if (!control) return;
      const activation = menuActivationV1(control);
      if (activation && !activation.accepts(event)) return;
      if (activation) return choose(event, activation);
      const owns = captureEditorInputOwner(control);
      const available = captureControl(control);
      const init = Object.fromEntries(CLICK_FIELDS.map((field) => [field, event[field]]));
      hold(event, true, () => {
        if (!control.isConnected || !ours(control) || !owns(control)) return "gone";
        if (!available()) return "off";
        control.dispatchEvent(new view.MouseEvent("click", init));
        return "used";
      });
    };
    const observePress = (event: MouseEvent) => {
      if (event.button === 0 && ours(event.target)) bindInputBarrierToEventV1(event, barrier);
    };
    const blur = () => {
      if (space) space.cancelled = true;
      space = null;
      canvasArrows.clear();
      focusEpoch += 1;
    };
    view.addEventListener("mousedown", observePress, true);
    view.addEventListener("blur", blur);
    view.addEventListener("keydown", key, true);
    for (const type of ["keyup", "pointerdown", "pointermove", "pointerup", "pointercancel"]) view.addEventListener(type, gesture as EventListener, true);
    view.addEventListener("click", click, true);
    return () => {
      view.removeEventListener("mousedown", observePress, true);
      view.removeEventListener("blur", blur);
      view.removeEventListener("keydown", key, true);
      for (const type of ["keyup", "pointerdown", "pointermove", "pointerup", "pointercancel"]) view.removeEventListener(type, gesture as EventListener, true);
      view.removeEventListener("click", click, true);
    };
  }, [rootRef, queue, barrier]);
}
