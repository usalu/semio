/** ⌨️ Window panes, keyboard chords: the editable-target and keyboard-ownership guards, the canonical chord tokens, the chord matcher and the keybinding intent. */
import { presentValuesStateV1 } from "../../../🏛️ShellHost/📸️present-values/🟦️.ts";
import { type ActionDefinition, effectiveActionArgs, SET_ACTIVE_UTILITY_ACTION_ID, unresolvedActionArgs } from "@semio-tech/framework";
import { actionRequiresStagedForm } from "../📝️staged-args/🟦️.tsx";
import { altTypedBracketV1, chordKeyV1 } from "./🔤️chord-key/🟦️.ts";

//#region ShellHelpers
//#region 🧰️WindowActionPane
/** 🧰️ The decision a bound hotkey makes for one action (P4). */
/** ⌨️ True when a keydown's target is a text-editing surface (input/textarea/select/contenteditable) — hotkeys never fire while the user is typing. */
export function isEditableEventTarget(target: EventTarget | null): boolean {
  if (!(target instanceof Element)) return false;
  if (target instanceof HTMLElement && target.isContentEditable) return true;
  return target.closest('input,textarea,select,[contenteditable]:not([contenteditable="false"]),[role="textbox"],[role="searchbox"]') !== null;
}

/** ⏪️ Whether a chord asks for document history (`mod+z` undo, `mod+shift+z` or `ctrl+y` redo). */
export function isHistoryChord(event: KeyboardEventLike): boolean {
  const key = event.key.toLowerCase();
  const mod = event.ctrlKey || event.metaKey;
  return mod && !event.altKey && (key === "z" || (key === "y" && event.ctrlKey && !event.shiftKey));
}

/** ⏪️ Input types that edit no text: the browser keeps no text undo for them, so a history chord has nothing native to yield to. */
const INPUT_TYPES_WITHOUT_TEXT_HISTORY: ReadonlySet<string> = new Set(["checkbox", "radio", "range", "button", "submit", "reset", "color", "file", "image"]);

/** ⏪️ A Details field with no uncommitted draft has nothing of its own to undo, so history chords reach the editor's history; a dirty draft (`data-draft-dirty`) keeps native text undo. Qualifying fields are the ones the interpreter owns (`data-ui-node-id`) and every field that edits no text (a `select`, a checkbox, a slider, ...), because a focus left there by an earlier edit must never swallow Ctrl+Z. */
export function cleanInterpreterFieldYieldsHistory(event: KeyboardEventLike & { readonly target: EventTarget | null }): boolean {
  if (!isHistoryChord(event) || !(event.target instanceof Element)) return false;
  const field = event.target.closest("input,textarea,select");
  if (field === null) return false;
  if (field.tagName === "SELECT" || (field.tagName === "INPUT" && INPUT_TYPES_WITHOUT_TEXT_HISTORY.has((field as HTMLInputElement).type))) return true;
  return field.hasAttribute("data-ui-node-id") && field.getAttribute("data-draft-dirty") !== "true";
}

/** 🌳️ Keys that remove the selected row: a focused tree row (or a button inside one) does not own them, so they reach the app's Delete binding. */
const ROW_REMOVAL_KEYS: ReadonlySet<string> = new Set(["Delete", "Backspace"]);
const ROW_WIDGET_SELECTOR = 'button,[role="button"],[role="treeitem"],[role="tree"],[role="gridcell"]';
const VALUE_WIDGET_SELECTOR = '[role="checkbox"],[role="radio"],[role="switch"],[role="combobox"],[role="listbox"],[role="slider"],[role="spinbutton"],[role="menu"],[role="menuitem"]';

/** 🌳️ True when a tree row, or a plain button inside one, has the focus: the row-level widgets never consume {@link ROW_REMOVAL_KEYS}. */
function treeRowYieldsRemovalKey(event: KeyboardEventLike, target: Element): boolean {
  if (!ROW_REMOVAL_KEYS.has(event.key) || target.closest('[role="tree"],[role="treeitem"]') === null) return false;
  return target.closest(VALUE_WIDGET_SELECTOR) === null && target.closest(ROW_WIDGET_SELECTOR) !== null;
}

/** ⎋️ The widgets that consume Escape themselves: the ones that open and close (combobox, listbox, menu, dialog, an expanded trigger). A plain button, toggle, radio, checkbox, switch, tab or link does nothing with Escape, so it reaches the app's Escape ladder (end the armed utility, then clear the selection). */
const ESCAPE_OWNER_SELECTOR = '[role="combobox"],[role="listbox"],[role="option"],[role="menu"],[role="menuitem"],[role="menuitemcheckbox"],[role="menuitemradio"],[role="dialog"],[role="alertdialog"],[aria-modal="true"],[aria-expanded="true"],audio[controls],video[controls]';

/** ⎋️ True when a focused control that owns ordinary keys still leaves Escape to the app. */
function controlYieldsEscape(event: KeyboardEventLike, target: Element): boolean {
  return event.key === "Escape" && target.closest(ESCAPE_OWNER_SELECTOR) === null;
}

/** 🗄️ The side panels and the narrow sheet, and in them the widgets that read letters of their own. */
const PANEL_SELECTOR = '[data-slot="panel"],[data-slot="mobile-panel-content"]';
const LETTER_WIDGET_SELECTOR = '[role="combobox"],[role="listbox"],[role="option"],[role="menu"],[role="menuitem"],[role="menuitemcheckbox"],[role="menuitemradio"],[role="slider"],[role="spinbutton"],[role="dialog"],[role="alertdialog"]';
const ELEMENT_KEYS: ReadonlySet<string> = new Set(["Enter", " ", "F2", "Tab", "Escape"]);
const MOVEMENT_KEYS: ReadonlySet<string> = new Set(["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "Home", "End", "PageUp", "PageDown"]);
const MOVEMENT_WIDGET_SELECTOR = '[role="tree"],[role="tablist"],[role="radiogroup"],[role="radio"],[role="grid"],audio,video';

/** 🗄️ True when a row, button or tab of a panel has the focus and does not use this key itself, so tool keys and shortcuts work as on the canvas. */
function panelElementYieldsKey(event: KeyboardEventLike, target: Element): boolean {
  if (target.closest(PANEL_SELECTOR) === null || target.closest(LETTER_WIDGET_SELECTOR) !== null || ELEMENT_KEYS.has(event.key)) return false;
  return !MOVEMENT_KEYS.has(event.key) || target.closest(MOVEMENT_WIDGET_SELECTOR) === null;
}

/** 🎹️ Focused widgets own ordinary keys; text editors also retain modified editing chords. */
export function controlOwnsKeyboardEvent(event: KeyboardEventLike & { readonly target: EventTarget | null; readonly isComposing?: boolean }): boolean {
  if (event.isComposing) return true;
  if (cleanInterpreterFieldYieldsHistory(event)) return false;
  if (isEditableEventTarget(event.target)) return true;
  if (event.ctrlKey || event.metaKey || event.altKey || !(event.target instanceof Element)) return false;
  if (treeRowYieldsRemovalKey(event, event.target)) return false;
  if (controlYieldsEscape(event, event.target)) return false;
  if (panelElementYieldsKey(event, event.target)) return false;
  return event.target.closest('button,a[href],summary,audio[controls],video[controls],[role="button"],[role="link"],[role="checkbox"],[role="radio"],[role="switch"],[role="combobox"],[role="listbox"],[role="option"],[role="menu"],[role="menuitem"],[role="menuitemcheckbox"],[role="menuitemradio"],[role="slider"],[role="spinbutton"],[role="tab"],[role="tree"],[role="treeitem"],[role="gridcell"]') !== null;
}

/** 🩹️ Structural, not `React.KeyboardEvent`/`globalThis.KeyboardEvent` specifically —
 * `keyboardEventMatchesChord` only ever reads the five fields below, which both shapes carry
 * identically, and its real callers legitimately hold either (a native `useShellKeydown` listener vs a
 * React `onKeyDown` handler). */
export type KeyboardEventLike = { readonly key: string; readonly code?: string; readonly ctrlKey: boolean; readonly metaKey: boolean; readonly shiftKey: boolean; readonly altKey: boolean };

/** ⌨️ Punctuation keys whose DOM `event.key` is a single character — chord declarations MUST use the character, never these names. */
export const CHORD_KEY_NAME_ALIASES: Readonly<Record<string, string>> = {
  period: ".",
  comma: ",",
  slash: "/",
  minus: "-",
  equal: "=",
  semicolon: ";",
  quote: "'",
  backquote: "`",
  bracketleft: "[",
  bracketright: "]",
  backslash: "\\",
};

/** ⌨️ The key token `ShellHost` compares against `event.key` for one chord's last `+` segment. */
export function canonicalChordKeyToken(token: string): string {
  const lower = token.toLowerCase();
  return CHORD_KEY_NAME_ALIASES[lower] ?? token;
}

/** ⌨️ False when a chord's key segment spells punctuation as a name (`period`) instead of the character (`.`). */
export function chordKeyTokenIsCanonical(token: string): boolean {
  const lower = token.toLowerCase();
  if (lower in CHORD_KEY_NAME_ALIASES && token !== CHORD_KEY_NAME_ALIASES[lower]) return false;
  return true;
}

/** ⌨️ True when every non-modifier segment of a chord uses canonical key tokens (no `mod+period` dead strings). */
export function chordUsesCanonicalKeyTokens(chord: string): boolean {
  const modifierTokens = new Set(["mod", "ctrl", "meta", "shift", "alt"]);
  const parts = chord.split("+").map((part) => part.trim()).filter(Boolean);
  const key = parts[parts.length - 1] ?? "";
  if (modifierTokens.has(key.toLowerCase())) return true;
  return chordKeyTokenIsCanonical(key);
}

/** ⌨️ The physical keys of the bracket chords: Shift turns a bracket into a brace. */
const BRACKET_CODES: Readonly<Record<string, string>> = { "[": "BracketLeft", "]": "BracketRight" };

/**⌨️ True when a keydown event matches one `+`-joined chord (e.g. `"mod+shift+z"`), where `mod` accepts either ctrl or meta. The Space key reports `event.key === " "`, which a `+`-joined chord cannot spell, so the chord names it `space`. Shift turns a digit key into a layout-dependent symbol (`!`, `+`, …), so a shifted digit chord matches the physical digit key. */
export function keyboardEventMatchesChord(event: KeyboardEventLike, chord: string): boolean {
  const parts = chord.split("+").map((part) => part.trim());
  const key = parts[parts.length - 1] ?? "";
  const needsMod = parts.includes("mod");
  const needsCtrl = parts.includes("ctrl") || parts.includes("control");
  const needsMeta = parts.includes("meta");
  const needsShift = parts.includes("shift");
  const needsAlt = parts.includes("alt");
  if (needsMod && !needsCtrl && !needsMeta) {
    if (event.ctrlKey === event.metaKey) return false;
  } else if (event.ctrlKey !== needsCtrl || event.metaKey !== needsMeta) {
    return false;
  }
  if (needsShift !== event.shiftKey) return false;
  if (needsAlt !== event.altKey) return false;
  if (needsShift && /^[0-9]$/u.test(key) && event.code === `Digit${key}`) return true;
  if (needsShift && event.code !== undefined && BRACKET_CODES[key] === event.code) return true;
  if (altTypedBracketV1(event.key, event.metaKey, event.altKey)) return false;
  return (event.key === " " ? "space" : chordKeyV1(event.key, event.code, event.metaKey, event.ctrlKey, event.altKey).toLowerCase()) === key.toLowerCase();
}

/** 🛠️ Widgets whose own letter keys (typeahead, value stepping) a bare tool shortcut must not steal; plain buttons, tabs, tree rows and grid cells consume no letters, so a tool key reaches the tool while one of them holds focus. */
const TOOL_SHORTCUT_TYPEAHEAD_SELECTOR = '[role="combobox"],[role="listbox"],[role="option"],[role="menu"],[role="menuitem"],[role="menuitemcheckbox"],[role="menuitemradio"],[role="slider"],[role="spinbutton"]';

/** 🛠️ True when focus is in a text-editing surface (or mid-composition) or a typeahead/value widget, so a bare tool shortcut must stay out of the way. */
export function toolShortcutBlockedByFocus(event: { readonly target: EventTarget | null; readonly isComposing?: boolean }): boolean {
  if (event.isComposing) return true;
  if (isEditableEventTarget(event.target)) return true;
  return event.target instanceof Element && event.target.closest(TOOL_SHORTCUT_TYPEAHEAD_SELECTOR) !== null;
}

/** 🛠️ The mode tool a bare keydown activates: the FIRST declared tool (declaration order of the active mode's tools) whose `keys` chord list matches, or `null` — never while focus blocks it (`toolShortcutBlockedByFocus`) and never for an event carrying a modifier the chord does not declare. Twin fixture: `🧪️tests/🧫️fixtures/🛠️tool-shortcuts/🔣️.json`. */
export function resolveToolShortcutIdV1(tools: readonly { readonly id: string; readonly keys?: string | null }[], event: KeyboardEventLike, focusBlocksKey: boolean): string | null {
  if (focusBlocksKey) return null;
  for (const tool of tools) {
    const chords = (tool.keys ?? "").split(",").map((chord) => chord.trim().toLowerCase()).filter((chord) => chord !== "");
    if (chords.some((chord) => keyboardEventMatchesChord(event, chord))) return tool.id;
  }
  return null;
}

/** 🧰️ The window utility a keydown activates through a declared `setActiveUtility` binding, or `null` — never while focus blocks it (`toolShortcutBlockedByFocus`), so a focused button, tab or tree row never swallows a tool key and a text field always keeps it. Twin fixture: `🧪️tests/🧫️fixtures/🧰️utility-shortcuts/🔣️.json`. */
export function resolveUtilityShortcutIdV1(bindings: readonly { readonly keys: string; readonly action: { readonly action: string; readonly args?: unknown } }[], event: KeyboardEventLike, focusBlocksKey: boolean): string | null {
  if (focusBlocksKey) return null;
  for (const binding of bindings) {
    if (binding.action.action !== SET_ACTIVE_UTILITY_ACTION_ID) continue;
    const utilityId = (binding.action.args as { readonly utilityId?: unknown } | null | undefined)?.utilityId;
    const chords = binding.keys.split(",").map((chord) => chord.trim().toLowerCase()).filter((chord) => chord !== "");
    if (typeof utilityId === "string" && chords.some((chord) => keyboardEventMatchesChord(event, chord))) return utilityId;
  }
  return null;
}

export function keybindingInvokesWithArgs(definition: Pick<ActionDefinition, "args">, args: unknown): boolean {
  if (typeof args !== "object" || args === null || Array.isArray(args)) return false;
  return unresolvedActionArgs(definition.args, effectiveActionArgs(definition.args, args as Record<string, unknown>)).length === 0;
}
export type KeybindingIntent = { readonly kind: "fire" } | { readonly kind: "open"; readonly actionId: string } | { readonly kind: "execute"; readonly actionId: string; readonly args: Record<string, unknown> };

/**
 * ✍️ Pure P4 decision: an arg-less action fires directly; an arg-carrying action opens its staged form,
 * unless that form is already the expanded one in the active window AND validation passes, in which case
 * the hotkey executes with the merged effective args. An already-open-but-invalid form stays open.
 */
export function resolveKeybindingIntent(definition: Pick<ActionDefinition, "id" | "args"> | undefined, expandedActionId: string | null, stagedArgs: Readonly<Record<string, unknown>>): KeybindingIntent {
  if (!definition || !actionRequiresStagedForm(definition)) return { kind: "fire" };
  if (expandedActionId === definition.id && presentValuesStateV1(stagedArgs) === undefined) {
    const effective = effectiveActionArgs(definition.args, stagedArgs);
    if (unresolvedActionArgs(definition.args, effective).length === 0) return { kind: "execute", actionId: definition.id, args: effective };
  }
  return { kind: "open", actionId: definition.id };
}
//#endregion 🧰️WindowActionPane
//#endregion ShellHelpers
