/** 🔍 Owns the window search line, its completion model and the key routing that focuses it. */
import * as React from "react";
import { activeShellRoot, shellInputRootV1 } from "../../🔨️modules/🐚️shell-input/🟦️.ts";
import { reactHostPort } from "../🔌️Ports/⚛️react/🟦️.ts";
import { cn } from "../../🔨️modules/🏷️class-name-composition/🟦️.ts";
import { engagementContextOption, engagementIsKeyed, engagementKeyCommand, engagementNumber, engagementShortcutOption, filterEngagementOptions, normalizeEngagementActionText, type EngagementKeyCommand, type EngagementKeySurface } from "../../🔨️modules/⌨️engagement-keys/🟦️.ts";
import { interactiveActiveFillClass } from "../../🔨️modules/🖱️interaction-presentation/🟦️.ts";
import { ChevronDownIcon, ChevronLeftIcon, ChevronRightIcon } from "../🔣️Icons/🟦️.tsx";
import { isInternalChromeControlId } from "../🚗️UiDriver/🟦️.tsx";
import { type UiLabel } from "../🎗️UiLabel/🟦️.tsx";
import { type UiTranslationKey } from "../📚️I18n/🟦️.tsx";
import { LevelProvider } from "../🌈️Surface/🟦️.tsx";
import { useFlow } from "../../🔨️modules/🧭️flow-direction-context/🟦️.tsx";
import { Command, CommandEmpty, CommandGroup, CommandItem, CommandList } from "../⌨️Command/🟦️.tsx";
import { Popover, PopoverAnchor, PopoverContent } from "../🗨️Popover/🟦️.tsx";
import { useLabel } from "../🏷️Label/🟦️.tsx";
import { Action } from "../⚡️ActionGroup/🟦️.tsx";
import { Input } from "../✏️Input/🟦️.tsx";
import { SharedBorderRow } from "../🪢️SharedBorderRow/🟦️.tsx";

/** ⌨️ Routes suggestion keys without claiming focus traversal or a composing text input. */
export function searchSuggestionKey(event: Pick<KeyboardEvent, "key" | "keyCode" | "isComposing" | "defaultPrevented" | "altKey" | "ctrlKey" | "metaKey" | "shiftKey">, available: boolean, expanded: boolean, suffix: string | null | undefined): "pass" | "open" | "close" | "complete" | "continue" {
  if (event.defaultPrevented || event.isComposing || event.keyCode === 229) return "pass";
  const plain = !event.shiftKey && !event.ctrlKey && !event.metaKey;
  if (event.key === "Tab") return plain && !event.altKey && !expanded && suffix ? "complete" : "pass";
  if (event.altKey && (event.key === "ArrowUp" || event.key === "ArrowDown")) return plain && available ? event.key === "ArrowDown" ? "open" : "close" : "pass";
  return "continue";
}

/** 🏷️ i18n keys for the window search pane (`ui.windowSearch.*` in {@link uiChromeTranslationBundles}; distinct from the `ui.search.*` command palette). */
export const UI_WINDOW_SEARCH = {
  title: "ui.windowSearch.title",
  action: "ui.windowSearch.action",
  actionActive: "ui.windowSearch.actionActive",
  suggestions: "ui.windowSearch.suggestions",
  noMatches: "ui.windowSearch.noMatches",
} as const satisfies Record<string, UiTranslationKey>;

export { normalizeEngagementActionText };

/** ⌨️ One typed action line for a window's {@link SearchSpec}. */
export interface SearchInput {
  id?: string;
  value?: string;
  placeholder?: UiLabel;
  onChange?: (value: string) => void;
  onSubmit?: (value: string) => void;
  /** 🔁️ Restarts the last finalized engagement when Space is pressed with an empty action. */
  onRepeatLast?: () => void;
  /** 🛑️ ⎋️ Cancels the active engagement session (Escape), e.g. abort interaction or clear action. */
  onAbort?: () => void;
  disabled?: boolean;
}

/** 📕️ One autocomplete row for {@link SearchSpec.possibles} (interaction, transition, …). */
export interface SearchPossible {
  id: string;
  label: string;
  detail?: string;
  /** 🔑️ Comma-separated chords that select this row at once while the window runs the tool. */
  shortcut?: string;
  /** 📚️ A command of the palette listed below the window's own rows. */
  command?: boolean;
  /** 🌐️ The command's names in every language it is declared in. */
  words?: readonly string[];
  /** ⌨️ The keys that run a command row from anywhere, shown beside it. */
  keys?: string;
  onSelect?: () => void;
}

/** 🔤️ A name as it can be typed on any keyboard: umlauts and ß written out, accents dropped, case aside. */
export function foldSearchText(text: string): string {
  return text.toLocaleLowerCase().replaceAll("ä", "ae").replaceAll("ö", "oe").replaceAll("ü", "ue").replaceAll("ß", "ss").normalize("NFD").replace(/\p{M}/gu, "");
}
/** 🗣️ The words of a command name or of a typed query. */
function searchWords(text: string): string[] {
  return foldSearchText(text).split(/[^\p{L}\p{N}]+/u).filter(Boolean);
}
/** 🎯️ How well a typed query names a command: 2 from its start, 1 by the starts of its words, 0 not at all. Stricter than the
 * ranking of the window's own rows, so that a typed line the program reads is not taken for a command. */
export function searchCommandScore(query: string, label: string): number {
  const typed = searchWords(query);
  const words = searchWords(label);
  if (!typed.length) return 0;
  if (words.join("").startsWith(typed.join(""))) return 2;
  return typed.every((part) => words.some((word) => word.startsWith(part))) ? 1 : 0;
}
/** 🌐️ A command is found by its name in every language; a match in the name shown comes before one in another language. */
function searchRowScore(query: string, item: SearchPossible): number {
  const shown = searchCommandScore(query, item.label);
  const other = Math.max(0, ...(item.words ?? []).map((name) => searchCommandScore(query, name)));
  return Math.max(shown ? shown * 2 + 1 : 0, other * 2);
}
/** 🔎️ Filters {@link SearchPossible} rows for the window search action line: the window's own rows ranked by
 * {@link filterEngagementOptions}, then the commands the query names. A command named from its start goes before rows of the
 * window that the query only resembles, so that a command's name never runs something else. */
export function filterSearchPossibles(query: string, items: readonly SearchPossible[]): SearchPossible[] {
  const tools = items.filter((item) => !item.command);
  const ranked = filterEngagementOptions(query, tools);
  const seen = new Set(ranked);
  const own = !query.trim() || engagementNumber(query) !== null ? ranked : [...ranked, ...tools.filter(item => !seen.has(item) && [item.label, ...(item.words ?? [])].some(name => searchCommandScore(query, name) > 0))];
  const commands = items.filter((item) => item.command);
  if (!query.trim()) return [...own, ...commands];
  const found = commands.map((item) => ({ item, score: searchRowScore(query, item) })).filter((row) => row.score > 0).sort((a, b) => b.score - a.score);
  const typed = foldSearchText(query.trim());
  const named = own.filter((item) => [item.label, item.id, item.detail ?? "", ...(item.words ?? [])].some((name) => foldSearchText(name).startsWith(typed)));
  const first = named.length ? [] : found.filter((row) => row.score >= 4).map((row) => row.item);
  return [...named, ...first, ...own.filter((item) => !named.includes(item)), ...found.map((row) => row.item).filter((item) => !first.includes(item))];
}
/** 📛️ Whether the typed text names this row: its label, one of its names, its key or alias — from the start, or each typed
 * word from the start of a word of the name. */
export function searchNamesRow(query: string, item: SearchPossible): boolean {
  return [item.label, ...(item.words ?? []), item.detail ?? "", item.shortcut ?? ""].some((name) => searchCommandScore(query, name) > 0);
}

/** ⏎️ The row Enter or Space takes on its own: the one chosen with the arrow keys, else the first the typed text names. A row
 * that merely resembles the text is offered, never run: a slip of the fingers would start something. An empty line keeps
 * the active row. */
export function searchConfirmedRow(query: string, matches: readonly SearchPossible[], activeIndex: number, chosen: boolean, key: "confirm" | "closed-space" = "confirm"): SearchPossible | undefined {
  const active = matches[activeIndex] ?? matches[0];
  const row = chosen || !query.trim() || (active && searchNamesRow(query, active)) ? active : matches.find(item => searchNamesRow(query, item));
  return key === "closed-space" && row?.command ? undefined : row;
}

/** 🔖️ Inline completion segments for one {@link SearchPossible} using label casing for the matched name prefix. */
export interface SearchInlineCompletion {
  readonly prefix: string;
  readonly suffix: string;
}

/** ↩️ Returns PascalCase inline completion when query prefix-matches the possible's name, detail, or id. */
export function searchInlineCompletion(query: string, item: SearchPossible | undefined): SearchInlineCompletion | null {
  if (!query.trim() || !item) return null;
  const q = query;
  const ql = q.toLowerCase();
  const label = normalizeEngagementActionText(item.label);
  let best: SearchInlineCompletion | null = null;
  const consider = (matched: boolean) => {
    if (!matched || !label.toLowerCase().startsWith(ql)) return;
    const prefix = label.slice(0, q.length);
    const suffix = label.slice(q.length);
    if (!suffix.length) return;
    if (!best || suffix.length > best.suffix.length) best = { prefix, suffix };
  };
  consider(label.toLowerCase().startsWith(ql));
  consider(Boolean(item.detail?.toLowerCase().startsWith(ql)));
  consider(item.id.toLowerCase().startsWith(ql));
  return best;
}

/** ⏮️ First non-empty inline completion across ranked {@link SearchPossible} matches. */
export function searchActiveInlineCompletion(query: string, matches: readonly SearchPossible[], index: number): SearchInlineCompletion | null {
  if (!query.trim() || !matches.length) return null;
  const order = [matches[Math.min(index, matches.length - 1)]!, ...matches];
  const seen = new Set<SearchPossible>();
  for (const item of order) {
    if (seen.has(item)) continue;
    seen.add(item);
    const completion = searchInlineCompletion(query, item);
    if (completion) return completion;
  }
  return null;
}

/** 🖍️ Renders a possible name with the query prefix emphasized using label casing (e.g. **B**ox). */
export function searchHighlightedLabel(label: string, query: string, detail?: string): React.ReactNode {
  const displayLabel = normalizeEngagementActionText(label);
  const trimmed = normalizeEngagementActionText(query);
  if (!trimmed) return displayLabel;
  const ql = trimmed.toLowerCase();
  const ll = displayLabel.toLowerCase();
  let start = ll.startsWith(ql) ? 0 : -1;
  if (start < 0 && detail?.toLowerCase().startsWith(ql)) start = ll.indexOf(ql) >= 0 ? ll.indexOf(ql) : ll.indexOf(ql[0] ?? "");
  if (start < 0) return displayLabel;
  const end = start + trimmed.length;
  return (
    <>
      {start > 0 ? <span>{displayLabel.slice(0, start)}</span> : null}
      <span className="font-semibold text-foreground">{displayLabel.slice(start, end)}</span>
      <span>{displayLabel.slice(end)}</span>
    </>
  );
}

/** 🚫️ React props that disable native browser affordances on editable UI controls. */


/** 🏹️ True when the event target should receive typed characters (skip engagement routing and global REPL capture). */
export function isUiTypingTarget(t: EventTarget | null): boolean {
  if (!(t instanceof HTMLElement)) return false;
  if (t instanceof HTMLTextAreaElement || t instanceof HTMLSelectElement) return true;
  if (t.isContentEditable) return true;
  if (t.closest('[role="textbox"]')) return true;
  if (t instanceof HTMLInputElement) {
    const kind = (t.type || "text").toLowerCase();
    return kind !== "button" && kind !== "checkbox" && kind !== "radio" && kind !== "file" && kind !== "range" && kind !== "color";
  }
  if (t.closest('[data-slot="input-root"], [data-slot="textarea-root"], [data-collapsed="true"], [data-slot="command-input"], [data-slot="select-trigger"], [data-slot="select-content"]')) {
    return true;
  }
  return Boolean(t.closest('[data-slot="search"] input, [data-slot="search"] textarea'));
}

/** 🪟️ True when the event target is already the active window search action field. */
export function isWindowSearchTypingTarget(t: EventTarget | null): boolean {
  if (!(t instanceof HTMLElement)) return false;
  const field = t.closest('[data-slot="input"], textarea');
  const search = field?.closest('[data-slot="search"]');
  const owner = field?.closest(windowSelector);
  return !!owner && search?.matches('[data-active="true"]') === true && search.closest(windowSelector) === owner && searchWindow(field) === owner;
}

/** 🔐️ True when printable keys should route to the active window search action (skip other text fields). */
export function shouldRouteKeysToWindowSearch(t: EventTarget | null): boolean {
  if (isWindowSearchTypingTarget(t)) return false;
  if (t instanceof Element && t.closest(`${KEY_OWNING_LAYER_SELECTOR},${PANEL_SELECTOR}`)) return false;
  const searchField = searchLine(t);
  const active = document.activeElement;
  if (searchField && (active === searchField || searchField.contains(active))) return false;
  if (active instanceof HTMLElement && isUiTypingTarget(active) && !active.closest('[data-slot="search"]')) return false;
  if (isUiTypingTarget(t)) return false;
  return true;
}

const editorKeyOwnerSelector = "[data-editor-key-owner]";
const windowSelector = '[data-slot="window"]';
const shellSelector = "[data-shell-id]";
const activeWindowSelector = windowSelector + '[data-active="true"]';

function sameSearchShell(a: Element, b: Element): boolean {
  return a.closest(shellSelector) === b.closest(shellSelector) && shellInputRootV1(a) === shellInputRootV1(b);
}

function searchWindow(target: EventTarget | null): Element | null {
  const origin = target instanceof Element ? target : document.activeElement;
  const owner = origin?.closest(windowSelector);
  if (owner && origin) return owner.matches(activeWindowSelector) && owner.isConnected && sameSearchShell(owner, origin) ? owner : null;
  if (origin?.closest(editorKeyOwnerSelector)) return null;
  const scope = shellInputRootV1(origin) ?? activeShellRoot() ?? document;
  let candidate: Element | null = null;
  for (const pane of scope.querySelectorAll(activeWindowSelector)) {
    if (scope instanceof Element && !sameSearchShell(scope, pane)) continue;
    if (candidate) return null;
    candidate = pane;
  }
  return candidate;
}

/** 🪟️ A capturing editor may handle keys from its own viewport or a sole standalone page. */
export function ownsEditorKeyTarget(root: HTMLElement | null, target: EventTarget | null): boolean {
  if (!root?.isConnected || root.dataset.editorKeyOwner === "disabled") return false;
  const origin = target instanceof Element ? target : root.ownerDocument.activeElement;
  const pane = root.closest(windowSelector);
  if (!origin || origin === root.ownerDocument.body || origin === root.ownerDocument.documentElement) {
    return !pane && !root.closest("[data-shell-id]") && !root.ownerDocument.querySelector(windowSelector) && root.ownerDocument.querySelectorAll('[data-editor-key-owner]:not([data-editor-key-owner="disabled"])').length === 1;
  }
  if (origin.closest(editorKeyOwnerSelector) !== root || origin.closest(windowSelector) !== pane || !sameSearchShell(root, origin)) return false;
  if (origin.closest(`${KEY_OWNING_LAYER_SELECTOR},${PANEL_SELECTOR},button,input,a[href],[role="button"],[role="slider"],[role="listbox"]`) || isUiTypingTarget(origin)) return false;
  return !pane || searchWindow(origin) === pane;
}

function windowChild<T extends Element>(target: EventTarget | null, selector: string): T | null {
  const owner = searchWindow(target);
  if (!owner) return null;
  for (const element of owner.querySelectorAll<T>(selector)) {
    if (element.closest(windowSelector) === owner && sameSearchShell(element, owner)) return element;
  }
  return null;
}

/** 📥️ Find the editor's own line, including when several shells have active windows. */
export function queryWindowSearchInput(activeOnly = false, target: EventTarget | null = document.activeElement): HTMLInputElement | null {
  const searchActive = activeOnly ? '[data-active="true"]' : "";
  return windowChild<HTMLInputElement>(target, `[data-slot="search"]${searchActive} [data-slot="input"]`);
}

function searchLine(target: EventTarget | null) {
  return queryWindowSearchInput(true, target) ?? queryWindowSearchInput(false, target);
}

/** 🎤️ Focuses the action input in the active window search overlay, if present. */
export function focusActiveSearchInput(target: EventTarget | null = document.activeElement): boolean {
  const active = document.activeElement;
  if (active instanceof HTMLElement && active.closest('[data-slot="engagement-control"]')) return false;
  const field = searchLine(target);
  if (!field || field.disabled) return false;
  field.focus({ preventScroll: true });
  return true;
}

/** 🙋️ The DOM event that asks the active window to unfold its typed line. */
export const SEARCH_LINE_REVEAL_EVENT_V1 = "ui-search-line-reveal";

/** 🎯️ Puts the focus into the active window's typed line, unfolding it first when it is folded away. */
export function revealActiveSearchInput(target: EventTarget | null = document.activeElement): void {
  if (focusActiveSearchInput(target)) return;
  windowChild(target, '[data-slot="window-body"]')?.dispatchEvent(new CustomEvent(SEARCH_LINE_REVEAL_EVENT_V1));
}

/** ✍️ One local edit of a controlled search line: the text the user typed, the published value
 * that stood when the edit began, and every line this edit already dispatched through `onChange` (a
 * program that echoes the line back republishes exactly those). */
export interface SearchLineEdit {
  readonly text: string;
  readonly base: string;
  readonly sent?: readonly string[];
}

/** 🧾️ How many dispatched lines one edit remembers for echo detection — a slow program may still be
 * echoing the first keystrokes of a long verb when the last ones are typed. */
export const SEARCH_LINE_EDIT_SENT_LIMIT = 64;

/**
 * 📃️ Which line a controlled window search field shows. The published value is a program's
 * property, and a program that stores the line without republishing it (or that answers a full round trip
 * later) used to make the field unwritable: every keystroke dispatched `onChange` and the field snapped
 * straight back to the stale `value`, so every submit carried an empty line. The local edit therefore
 * LEADS, and the published value only wins once it moved away from what stood when the edit began — which
 * is exactly the case where the program authored the line itself (a completed submit, an abort, a
 * program-side rewrite) and the user's draft is stale instead. A program that ECHOES each keystroke
 * (the cad engagement input republishes `engagement-input` per `onChange`, one guest round trip behind)
 * publishes lines this edit itself sent; those are not authorship, so a published value the edit
 * already dispatched keeps the typed text — otherwise "PlaceColumn" typed at 40 ms/key collapsed to "Pn".
 */
export function searchControlledLineV1(published: string, edit: SearchLineEdit | null): string {
  if (!edit) return published;
  if (published === edit.base) return edit.text;
  return edit.sent?.includes(published) ? edit.text : published;
}

/** ✅️ True when Space/Enter should pick the active filtered {@link SearchPossible} instead of submitting the raw draft. */
export function shouldActivateSearchPossibleOnConfirm(draft: string, showPossiblesList: boolean, filteredCount: number): boolean {
  if (!filteredCount) return false;
  return showPossiblesList || Boolean(draft.trim());
}

/**
 * 🧲️ ␣️ Whether Space CONFIRMS the line inside the action field instead of typing a separator.
 * An empty line confirms (repeat-last when idle, step submit during a session) and a live engagement
 * session keeps the step-value grammar where each Space commits the typed number. A typed line with no
 * session is prose the program tokenizes itself (`move 50 25`), so Space belongs in the text. A keyed tool takes a
 * value by its name (`width 1.2`), so there only a bare number is confirmed. A line that ends in a separator
 * (`0,`, `5<`, `@`) still waits for its next value, so there Space is text in every session.
 */
export function searchSpaceConfirmsLine(draft: string, sessionActive: boolean, keyed = false): boolean {
  return !draft.trim() || (sessionActive && !/[,;<@]\s*$/u.test(draft) && (!keyed || engagementNumber(draft) !== null));
}

/** 📱️ ␣️ Applies Space on a window search action line (step submit vs repeat-last when idle). */
export function applySearchSpaceAction(input: SearchInput, draft: string, sessionActive: boolean): boolean {
  if (input.disabled) return false;
  if (!draft.trim()) {
    if (sessionActive) {
      if (!input.onSubmit) return false;
      input.onSubmit(draft.trim());
      return true;
    }
    if (!input.onRepeatLast) return false;
    input.onRepeatLast();
    return true;
  }
  if (!input.onSubmit) return false;
  input.onSubmit(draft.trim());
  return true;
}

/** 🌌️ Routes Space outside the search field: idle empty → {@link SearchInput.onRepeatLast}; session or typed draft → {@link SearchInput.onSubmit}. */
export function routeWindowSearchSpace(search: SearchSpec | undefined, event: Pick<KeyboardEvent, "key" | "ctrlKey" | "metaKey" | "altKey" | "defaultPrevented" | "isComposing" | "target">): boolean {
  const input = search?.input;
  if (!input || event.defaultPrevented || event.isComposing) return false;
  if (event.key !== " " || event.ctrlKey || event.metaKey || event.altKey) return false;
  if (!shouldRouteKeysToWindowSearch(event.target)) return false;
  const field = searchLine(event.target);
  const draft = input.value ?? field?.value ?? "";
  return applySearchSpaceAction(input, draft, Boolean(search?.sessionActive));
}

/** 🗺️ Routes a printable key to the active window search action when focus is elsewhere in the window. */
export function routeWindowSearchKeydown(search: SearchSpec | undefined, event: Pick<KeyboardEvent, "key" | "ctrlKey" | "metaKey" | "altKey" | "defaultPrevented" | "isComposing" | "target">): boolean {
  const input = search?.input;
  if (!input || input.disabled || event.defaultPrevented || event.isComposing) return false;
  if (!shouldRouteKeysToWindowSearch(event.target)) return false;
  if (event.key === " ") return false;
  const printable = event.key.length === 1 && !event.ctrlKey && !event.metaKey && !event.altKey;
  if (!printable) return false;
  const field = searchLine(event.target);
  writeSearchDraft(input, `${field?.value || input.value || ""}${event.key}`, field);
  return true;
}

/** 📈️ ⎋️ Routes Escape to {@link SearchInput.onAbort} when window search chrome is active (skips other typing targets). */
export function routeWindowSearchEscape(search: SearchSpec | undefined, event: Pick<KeyboardEvent, "key" | "defaultPrevented" | "isComposing" | "target">, zone: { readonly chromeVisible: boolean; readonly actionActive: boolean }): boolean {
  if (event.key !== "Escape" || event.defaultPrevented || event.isComposing) return false;
  const onAbort = search?.input?.onAbort;
  if (!onAbort) return false;
  if (!search?.sessionActive && !zone.chromeVisible && !zone.actionActive) return false;
  if (event.target instanceof Element && event.target.closest(KEY_OWNING_LAYER_SELECTOR)) return false;
  if (isUiTypingTarget(event.target) && !isWindowSearchTypingTarget(event.target)) return false;
  const focused = document.activeElement;
  if (focused instanceof HTMLElement && isUiTypingTarget(focused) && !focused.closest('[data-slot="search"]')) return false;
  const field = searchLine(event.target);
  if (search.input && (field?.value || search.input.value)) {
    writeSearchDraft(search.input, "", field);
    field?.dispatchEvent(new CustomEvent(SEARCH_LINE_RELEASE_EVENT_V1, { bubbles: true }));
  }
  onAbort();
  return true;
}

/** 🧹️ The DOM event a host sends to the typed line once it has taken its value, so the line empties and keeps the focus. */
export const SEARCH_LINE_RELEASE_EVENT_V1 = "ui-search-line-release";

/** ✍️ The DOM event a host sends to the typed line to fill it with what was typed elsewhere in the window. */
const SEARCH_LINE_DRAFT_EVENT_V1 = "ui-search-line-draft";

/** ✍️ Puts `text` into the typed line, so it leads before the program has echoed it; without a mounted line it goes to the program alone. */
export function writeSearchDraft(input: SearchInput, text: string, field = searchLine(document.activeElement)): void {
  if (field) field.dispatchEvent(new CustomEvent(SEARCH_LINE_DRAFT_EVENT_V1, { bubbles: true, detail: { text, publish: true } }));
  else input.onChange?.(text);
}

/** 🪞️ Shows in a line that has just been mounted the text the program was already sent. */
export function adoptSearchDraft(text: string, target: EventTarget | null = document.activeElement): void {
  const field = searchLine(target);
  if (field && field.value !== text) field.dispatchEvent(new CustomEvent(SEARCH_LINE_DRAFT_EVENT_V1, { bubbles: true, detail: { text, publish: false } }));
}

/** 🔝️ Floating top-middle window search payload: typed action input and autocomplete possibles. */
export interface SearchSpec {
  readonly surface?: "interaction";
  /** 🎯️ Ongoing engagement: chrome stays visible; action input accepts step values. */
  sessionActive?: boolean;
  input?: SearchInput;
  possibles?: SearchPossible[];
}

export interface SearchProps extends SearchSpec {
  readonly focusOnActivate?: boolean;
  readonly describedBy?: string;
  className?: string;
  /** 🎬️ When true, focuses the action input whenever this search pane belongs to the globally active window. */
  active?: boolean;
}

const ENGAGEMENT_VIEWPORT_SELECTOR = "[data-engagement-viewport]";
const KEY_OWNING_LAYER_SELECTOR = '[role="dialog"],[role="alertdialog"],[role="menu"]';
/** 🗄️ Side panels and the narrow sheet never open the window's typed line; a tool's own option keys still act from there. */
const PANEL_SELECTOR = '[data-slot="panel"],[data-slot="mobile-panel-content"]';
const INTERACTIVE_CONTROL_SELECTOR = 'button,a[href],select,summary,[role="button"],[role="menuitem"],[role="tab"],[role="option"],[role="checkbox"],[role="radio"],[role="switch"],[role="slider"],[role="combobox"],[role="treeitem"],[role="gridcell"]';

/** 🎯️ Classifies a keydown target for {@link engagementKeyCommand}; the empty action line counts as window chrome, so keys keep acting after it took the focus. */
export function engagementKeySurface(target: EventTarget | null): EngagementKeySurface {
  if (!(target instanceof Element)) return "window";
  if (target.closest(KEY_OWNING_LAYER_SELECTOR)) return "typing";
  if (target instanceof HTMLInputElement && target.closest('[data-slot="search"]')) return target.value ? "typing" : "window";
  if (isUiTypingTarget(target)) return "typing";
  if (target.matches(ENGAGEMENT_VIEWPORT_SELECTOR)) return "viewport";
  return target.closest(INTERACTIVE_CONTROL_SELECTOR) ? "control" : "window";
}

/** ⌨️ Runs one keydown against the window's keyed tool and answers what it did; `null` leaves the key to everyone else. */
export function routeEngagementKey(search: SearchSpec | undefined, event: Pick<KeyboardEvent, "key" | "ctrlKey" | "metaKey" | "altKey" | "shiftKey" | "defaultPrevented" | "isComposing" | "target">, overrides: Readonly<Record<string, string>> = {}): EngagementKeyCommand | null {
  const input = search?.input;
  if (!search || !input || input.disabled || event.defaultPrevented || event.isComposing) return null;
  const field = searchLine(event.target);
  const abandoned = event.key === "Enter" && field !== null && document.activeElement !== field;
  const command = engagementKeyCommand({ sessionActive: Boolean(search.sessionActive), draft: abandoned ? "" : field?.value || input.value || "", options: search.possibles ?? [], surface: engagementKeySurface(event.target), overrides }, event);
  if (!command) return null;
  if (command.kind === "draft") {
    if (event.target instanceof Element && event.target.closest(PANEL_SELECTOR)) return null;
    if (event.target instanceof HTMLInputElement && event.target.closest('[data-slot="search"]')) return null;
    writeSearchDraft(input, command.text, field);
  } else if (command.kind === "submit") {
    input.onSubmit?.(command.text.trim());
    field?.dispatchEvent(new CustomEvent(SEARCH_LINE_RELEASE_EVENT_V1, { bubbles: true }));
  }
  else if (command.kind === "select") search.possibles?.find((possible) => possible.id === command.id)?.onSelect?.();
  return command;
}

/** 🖱️ What a right-click in the viewport of a running tool does: the option the tool binds to it, else its abort.
 * `false` where no tool runs, so the click stays a context menu. With `probe` it only answers. */
export function routeEngagementContext(search: SearchSpec | undefined, probe = false): boolean {
  if (!search?.sessionActive) return false;
  const option = engagementContextOption(search.possibles ?? []);
  const run = option ? search.possibles?.find((possible) => possible.id === option.id)?.onSelect : search.input?.onAbort;
  if (!run) return false;
  if (!probe) run();
  return true;
}

/** 🏃️ Whether a key typed into the empty line right after Escape is a shortcut: the tool ends only once the program has answered, and until then a quick author has pressed the next tool key. Digits and signs still
 * begin a value, and a keyed tool takes its values by name. */
export function isShortcutAfterEscape(event: Pick<KeyboardEvent, "key" | "ctrlKey" | "metaKey" | "altKey" | "isComposing">, draft: string, keyed: boolean): boolean {
  return !keyed && !draft && !event.isComposing && !event.ctrlKey && !event.metaKey && !event.altKey && /^\p{L}$/u.test(event.key);
}

/** 👑️ Floating top-middle window search pane: action input with optional right chevron for possibles. */
const Search: React.FC<SearchProps> = ({ surface, sessionActive = false, input, possibles, className = "", active = false, focusOnActivate = true, describedBy }) => {
  const { inline } = useFlow();
  const actionPlaceholderLabel = useLabel(UI_WINDOW_SEARCH.action);
  const actionActivePlaceholderLabel = useLabel(UI_WINDOW_SEARCH.actionActive);
  const suggestionsAriaLabel = useLabel(UI_WINDOW_SEARCH.suggestions);
  const noMatchesLabel = useLabel(UI_WINDOW_SEARCH.noMatches);
  const [uncontrolledDraft, setUncontrolledDraft] = reactHostPort.useState("");
  const [controlledEdit, setControlledEdit] = reactHostPort.useState<SearchLineEdit | null>(null);
  const isControlledInput = !!input?.onChange;
  const publishedLine = input?.value ?? "";
  const draft = isControlledInput ? searchControlledLineV1(publishedLine, controlledEdit) : uncontrolledDraft;
  const actionPlaceholder = input?.placeholder ?? (sessionActive ? actionActivePlaceholderLabel : actionPlaceholderLabel);
  const [possiblesExpanded, setPossiblesExpanded] = reactHostPort.useState(false);
  const popupId = reactHostPort.useId();
  const [choice, setChoice] = reactHostPort.useState<{ id: string; query: string; explicit: boolean } | null>(null);
  const searchRef = reactHostPort.useRef<HTMLDivElement>(null);
  const filteredPossibles = reactHostPort.useMemo(() => filterSearchPossibles(draft, possibles ?? []), [draft, possibles]);
  const hasInput = !!input;
  const hasPossibles = !!possibles?.length;

  const chosenIndex = choice?.query === draft ? filteredPossibles.findIndex(row => row.id === choice.id) : -1;
  const activePossibleIndex = Math.max(0, chosenIndex);
  const chosen = chosenIndex >= 0 && choice?.explicit === true;
  const showPossiblesList = hasPossibles && possiblesExpanded;
  const activeOptionId = showPossiblesList && filteredPossibles.length ? `${popupId}-option-${activePossibleIndex}` : undefined;

  reactHostPort.useLayoutEffect(() => {
    setControlledEdit(null);
    setUncontrolledDraft("");
    setChoice(null);
  }, [input?.id, sessionActive, hasInput, isControlledInput]);

  reactHostPort.useLayoutEffect(() => {
    setPossiblesExpanded(false);
  }, [active, hasPossibles, input?.id, sessionActive]);

  reactHostPort.useEffect(() => {
    if (choice && chosenIndex < 0) setChoice(null);
  }, [choice, chosenIndex]);

  const inlineCompletion = reactHostPort.useMemo(() => (showPossiblesList ? null : searchActiveInlineCompletion(draft, filteredPossibles, activePossibleIndex)), [activePossibleIndex, draft, filteredPossibles, showPossiblesList]);

  /** 📝️ The typed line reaches the program VERBATIM: an app whose grammar carries arguments
   * (`move 50 25`, `fill 12`) owns its own tokenization, and a name-token grammar normalizes in its
   * own `onChange` (the cad repl PascalCases there). Squashing separators here made every argument
   * collapse into the verb (`move 50 25` → `Move5025`). */
  const applyDraft = reactHostPort.useCallback(
    (value: string) => {
      if (!isControlledInput) {
        setUncontrolledDraft(value);
        return;
      }
      setControlledEdit((previous) => ({ text: value, base: previous?.base ?? publishedLine, sent: [...(previous?.sent ?? []).slice(-(SEARCH_LINE_EDIT_SENT_LIMIT - 1)), value] }));
      input?.onChange?.(value);
    },
    [input, isControlledInput, publishedLine],
  );
  /** 🧹️ Hands the line back to the program on confirm or abort: the published value leads again from
   * here, so a command line the program empties (`engagement_submit` clears `engagement_input`) clears,
   * and a field the program keeps a standing value in keeps it. Never writes a value of its own — that
   * would leave the field empty forever against a program that publishes one. */
  const releaseDraft = reactHostPort.useCallback(() => {
    setControlledEdit(null);
    setUncontrolledDraft("");
  }, []);

  reactHostPort.useEffect(() => {
    const root = searchRef.current;
    const takeDraft = (event: Event) => {
      const { text, publish } = (event as CustomEvent<{ text: string; publish: boolean }>).detail;
      if (publish) applyDraft(text);
      else setControlledEdit({ text, base: publishedLine, sent: [text] });
    };
    root?.addEventListener(SEARCH_LINE_RELEASE_EVENT_V1, releaseDraft);
    root?.addEventListener(SEARCH_LINE_DRAFT_EVENT_V1, takeDraft);
    return () => {
      root?.removeEventListener(SEARCH_LINE_RELEASE_EVENT_V1, releaseDraft);
      root?.removeEventListener(SEARCH_LINE_DRAFT_EVENT_V1, takeDraft);
    };
  }, [releaseDraft, applyDraft, publishedLine, hasInput]);

  const pickingPossibleIdRef = reactHostPort.useRef<string | null>(null);
  const selectPossible = reactHostPort.useCallback(
    (item: SearchPossible) => {
      if (pickingPossibleIdRef.current === item.id) return;
      pickingPossibleIdRef.current = item.id;
      item.onSelect?.();
      applyDraft("");
      setPossiblesExpanded(false);
      setChoice(null);
      queueMicrotask(() => {
        if (pickingPossibleIdRef.current === item.id) pickingPossibleIdRef.current = null;
      });
    },
    [applyDraft],
  );

  const activateWithSpace = reactHostPort.useCallback((): boolean => {
    const row = searchConfirmedRow(draft, filteredPossibles, activePossibleIndex, chosen, showPossiblesList ? "confirm" : "closed-space");
    if (!row) return false;
    selectPossible(row);
    return true;
  }, [activePossibleIndex, chosen, draft, filteredPossibles, selectPossible, showPossiblesList]);

  const wasActiveRef = reactHostPort.useRef(false);
  reactHostPort.useEffect(() => {
    const becameActive = active && !wasActiveRef.current;
    wasActiveRef.current = active;
    if (!focusOnActivate || !becameActive || !hasInput || input?.disabled) return;
    const focused = document.activeElement;
    if (focused instanceof HTMLElement && isUiTypingTarget(focused) && !focused.closest('[data-slot="search"]')) return;
    const field = searchRef.current?.querySelector<HTMLInputElement>('[data-slot="input"]');
    field?.focus({ preventScroll: true });
  }, [active, focusOnActivate, hasInput, input?.disabled, input?.id]);

  const leavingRef = reactHostPort.useRef(false);
  /** 🚪️ Gives the focus back to the drawing area of this window, so the next key is a shortcut again and not text. */
  const leaveLine = reactHostPort.useCallback(() => {
    leavingRef.current = false;
    const field = searchRef.current?.querySelector<HTMLInputElement>('[data-slot="input"]');
    if (!field || document.activeElement !== field || field.value) return;
    windowChild<HTMLElement>(field, ENGAGEMENT_VIEWPORT_SELECTOR)?.focus({ preventScroll: true });
    if (document.activeElement === field) field.blur();
  }, []);
  reactHostPort.useEffect(() => {
    if (!sessionActive && leavingRef.current) leaveLine();
  }, [sessionActive, leaveLine]);

  if (!hasInput) return null;

  return (
    <LevelProvider level="pane">
      <SharedBorderRow
        orientation="vertical"
        framed={surface !== "interaction"}
        ref={searchRef}
        data-slot="search"
        data-active={active ? "true" : undefined}
        data-shared-border-state={sessionActive ? "active" : undefined}
        data-session-active={sessionActive ? "true" : undefined}
        data-possibles-open={showPossiblesList ? "true" : undefined}
        className={cn("pointer-events-auto w-full max-w-full", sessionActive && "bg-active-base text-active-foreground [&_[data-slot=search-row]_*]:text-active-foreground [&_input]:placeholder:text-active-foreground", className)}
      >
        <Popover
          open={showPossiblesList}
          onOpenChange={(open) => {
            if (!open) setPossiblesExpanded(false);
          }}
        >
          <PopoverAnchor asChild>
            <div data-slot="search-row" className="flex w-full min-w-0 items-stretch">
              <div data-slot="search-input" className="relative grid min-w-0 flex-1 [&_[data-slot=input-root]]:col-start-1 [&_[data-slot=input-root]]:row-start-1 [&_[data-slot=input-root]]:min-w-0">
                <Input
                  id={!input!.id || input!.id === "search-input" || isInternalChromeControlId(input!.id) ? UI_WINDOW_SEARCH.action : input!.id}
                  className="relative z-[1] min-w-0 flex-1 bg-transparent"
                  value={draft}
                  role={hasPossibles ? "combobox" : undefined}
                  aria-autocomplete={hasPossibles ? "both" : undefined}
                  aria-controls={showPossiblesList ? `${popupId}-list` : undefined}
                  aria-expanded={hasPossibles ? showPossiblesList : undefined}
                  aria-activedescendant={activeOptionId}
                  tabIndex={active ? 0 : -1}
                  onChange={(event) => {
                    leavingRef.current = false;
                    applyDraft(event.target.value);
                  }}
                  onKeyDown={(event) => {
                    const intent = searchSuggestionKey(event.nativeEvent, hasPossibles, showPossiblesList, inlineCompletion?.suffix);
                    if (intent === "pass") return;
                    if (intent === "open" || intent === "close") {
                      event.preventDefault();
                      event.stopPropagation();
                      setPossiblesExpanded(intent === "open");
                      return;
                    }
                    if (leavingRef.current && isShortcutAfterEscape(event.nativeEvent, draft, engagementIsKeyed(possibles ?? []))) {
                      event.preventDefault();
                      event.stopPropagation();
                      const root = searchRef.current?.closest<HTMLElement>('[data-slot="window"]') ?? document.body;
                      leaveLine();
                      root.dispatchEvent(new KeyboardEvent("keydown", { key: event.key, code: event.code, shiftKey: event.shiftKey, bubbles: true, cancelable: true }));
                      return;
                    }
                    if (event.key === "Escape") {
                      setPossiblesExpanded(false);
                      if ((draft || showPossiblesList) && sessionActive) {
                        event.preventDefault();
                        event.stopPropagation();
                        applyDraft("");
                        return;
                      }
                      if (draft) applyDraft("");
                      if (input!.onAbort) {
                        event.preventDefault();
                        event.stopPropagation();
                        input!.onAbort();
                        if (!draft) releaseDraft();
                        if (sessionActive) leavingRef.current = true;
                        else queueMicrotask(leaveLine);
                      }
                      return;
                    }
                    if (intent === "complete" && inlineCompletion) {
                      event.preventDefault();
                      applyDraft(inlineCompletion.prefix + inlineCompletion.suffix);
                      return;
                    }
                    if (event.key.startsWith("Arrow") && !showPossiblesList && (!draft.trim() || engagementNumber(draft) !== null)) {
                      if (event.defaultPrevented) return;
                      const stepped = engagementShortcutOption(event, possibles ?? []);
                      if (stepped) {
                        event.preventDefault();
                        possibles?.find((possible) => possible.id === stepped.id)?.onSelect?.();
                        return;
                      }
                    }
                    if ((event.key === "ArrowDown" || event.key === "ArrowUp") && filteredPossibles.length) {
                      event.preventDefault();
                      const delta = event.key === "ArrowDown" ? 1 : -1;
                      const next = (activePossibleIndex + delta + filteredPossibles.length) % filteredPossibles.length;
                      setChoice({ id: filteredPossibles[next]!.id, query: draft, explicit: true });
                      return;
                    }
                    if (event.key === " " && !event.ctrlKey && !event.metaKey && !event.altKey) {
                      const keyed = sessionActive && engagementIsKeyed(possibles ?? []);
                      if ((!keyed || showPossiblesList) && shouldActivateSearchPossibleOnConfirm(draft, showPossiblesList, filteredPossibles.length) && activateWithSpace()) {
                        event.preventDefault();
                        return;
                      }
                      if (!searchSpaceConfirmsLine(draft, sessionActive, keyed)) return;
                      event.preventDefault();
                      if (applySearchSpaceAction(input!, draft, sessionActive)) releaseDraft();
                      return;
                    }
                    if (event.key === "Enter") {
                      event.preventDefault();
                      const text = event.currentTarget.value;
                      const matches = text === draft ? filteredPossibles : filterSearchPossibles(text, possibles ?? []);
                      const row = shouldActivateSearchPossibleOnConfirm(text, showPossiblesList, matches.length) ? searchConfirmedRow(text, matches, text === draft ? activePossibleIndex : 0, text === draft && chosen) : undefined;
                      if (row) {
                        selectPossible(row);
                        return;
                      }
                      input!.onSubmit?.(text.trim());
                      releaseDraft();
                    }
                  }}
                  placeholder={actionPlaceholder}
                  disabled={input!.disabled}
                  aria-label={actionPlaceholder}
                  aria-describedby={describedBy}
                />
                {inlineCompletion ? (
                  <div aria-hidden data-slot="search-inline-completion" className="text-foreground pointer-events-none col-start-1 row-start-1 flex h-medium min-w-0 items-center overflow-hidden p-single text-sm md:text-sm">
                    <span className="relative inline-flex min-w-0 truncate">
                      <span className="truncate text-transparent">{draft}</span>
                      <span className="absolute inset-0 truncate font-semibold text-foreground">{inlineCompletion.prefix}</span>
                    </span>
                    <span data-slot="search-inline-suffix" className="truncate text-muted-foreground">
                      {inlineCompletion.suffix}
                    </span>
                  </div>
                ) : null}
              </div>
              {hasPossibles ? (
                <Action
                  id={UI_WINDOW_SEARCH.suggestions}
                  aria-expanded={possiblesExpanded}
                  aria-label={suggestionsAriaLabel}
                  data-slot="search-possibles-toggle"
                  icon={possiblesExpanded ? <ChevronDownIcon className="size-small" /> : inline === "rtl" ? <ChevronLeftIcon className="size-small" /> : <ChevronRightIcon className="size-small" />}
                  onClick={() => setPossiblesExpanded((open) => !open)}
                />
              ) : null}
            </div>
          </PopoverAnchor>
          {hasPossibles ? (
            <PopoverContent data-slot="search-autocomplete" className="w-[min(100vw-1rem,28rem)] p-0" align="end" onOpenAutoFocus={(event) => event.preventDefault()}>
              <Command id={popupId} activeOptionId={activeOptionId} shouldFilter={false}>
                <CommandList aria-label={suggestionsAriaLabel}>
                  {filteredPossibles.length ? (
                    <CommandGroup>
                      {filteredPossibles.map((item, index) => (
                        <CommandItem
                          key={item.id}
                          value={item.id}
                          id={`${popupId}-option-${index}`}
                          className={cn(index === activePossibleIndex && interactiveActiveFillClass)}
                          onPointerDown={(event) => {
                            event.preventDefault();
                            event.stopPropagation();
                            selectPossible(item);
                          }}
                          onMouseEnter={() => setChoice({ id: item.id, query: draft, explicit: false })}
                          onSelect={() => selectPossible(item)}
                        >
                          <span className="truncate">{item.command ? item.label : searchHighlightedLabel(item.label, draft, item.detail)}</span>
                          {item.keys ? <kbd className="ms-auto truncate text-xs text-muted-foreground">{item.keys}</kbd> : null}
                          {item.detail ? <span className="ms-auto truncate text-xs text-muted-foreground">{item.detail}</span> : null}
                        </CommandItem>
                      ))}
                    </CommandGroup>
                  ) : (
                    <CommandEmpty>{noMatchesLabel}</CommandEmpty>
                  )}
                </CommandList>
              </Command>
            </PopoverContent>
          ) : null}
        </Popover>
      </SharedBorderRow>
    </LevelProvider>
  );
};

export { Search };
