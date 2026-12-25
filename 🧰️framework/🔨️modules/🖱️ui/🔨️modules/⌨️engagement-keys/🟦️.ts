/** ⌨️ Decides what typed text and single keys mean while a window runs a keyed tool. Fixture shared with the wgpu twin: `🧪️tests/🧫️fixtures/🔣️.json`. */

import { parseKeybindingChords } from "../🔤️keybinding-text-interpretation/🟦️.ts";

/** 🎛️ One option of an active engagement: its event id, visible label, typed key and the chords that act at once. */
export interface EngagementKeyOption {
  readonly id: string;
  readonly label: string;
  readonly detail?: string;
  readonly shortcut?: string;
}

/** 🎯️ Where a keydown lands: a text field, a focused interactive control, the viewport, or other window chrome. */
export type EngagementKeySurface = "typing" | "control" | "viewport" | "window";

/** 📨️ What a keydown asks the engagement to do. */
export type EngagementKeyCommand = { readonly kind: "select"; readonly id: string } | { readonly kind: "draft"; readonly text: string } | { readonly kind: "submit"; readonly text: string } | { readonly kind: "ignore" };

export interface EngagementKeyEvent {
  readonly key: string;
  readonly ctrlKey?: boolean;
  readonly metaKey?: boolean;
  readonly altKey?: boolean;
  readonly shiftKey?: boolean;
}

export interface EngagementKeyState {
  readonly sessionActive: boolean;
  readonly draft: string;
  readonly options: readonly EngagementKeyOption[];
  readonly surface: EngagementKeySurface;
  readonly overrides?: Readonly<Record<string, string>>;
}

const ENGAGEMENT_NUMBER_PATTERN = /^-?(\d+([.,]\d*)?|[.,]\d+)$/;

/** 🔢️ The value of a typed number with a decimal point or comma, or `null` for any other text. */
export function engagementNumber(text: string): number | null {
  const trimmed = text.trim();
  return ENGAGEMENT_NUMBER_PATTERN.test(trimmed) ? Number(trimmed.replace(",", ".")) : null;
}

/** 🆔️ The keybinding control id under which a user rebinds or unbinds one option's chords. */
export function engagementShortcutControlId(optionId: string): string {
  const segment = optionId
    .split(/[^A-Za-z0-9]+/)
    .filter(Boolean)
    .map((part, index) => (index ? part.charAt(0).toUpperCase() : part.charAt(0).toLowerCase()) + part.slice(1))
    .join("");
  return `engagement.${segment}`;
}

/** 🔑️ Whether any option binds a chord, which makes the engagement a keyed tool. */
export function engagementIsKeyed(options: readonly EngagementKeyOption[]): boolean {
  return options.some((option) => Boolean(option.shortcut));
}

/** 🎹️ Matches the produced character, so a bracket typed with Option or AltGr counts like a plain one. */
function matchesChord(event: EngagementKeyEvent, chord: string): boolean {
  const produced = event.key.toLowerCase();
  if (event.metaKey || produced !== chord) return false;
  if (chord.length === 1 && !/[\p{L}\p{N}]/u.test(chord)) return !event.ctrlKey || Boolean(event.altKey);
  return !event.ctrlKey && !event.altKey && (chord.length === 1 || !event.shiftKey);
}

/** 🔎️ The option whose effective chords the event types. */
export function engagementShortcutOption(event: EngagementKeyEvent, options: readonly EngagementKeyOption[], overrides: Readonly<Record<string, string>> = {}): EngagementKeyOption | undefined {
  return options.find((option) => option.shortcut !== undefined && parseKeybindingChords(overrides[engagementShortcutControlId(option.id)] ?? option.shortcut).some((chord) => matchesChord(event, chord)));
}

/** ↩️ The option that takes a running tool one step back: the one bound to Backspace. */
export function engagementStepBackOption<T extends EngagementKeyOption>(options: readonly T[]): T | undefined {
  return options.find((option) => option.shortcut?.split(",").some((chord) => chord.trim().toLowerCase() === "backspace"));
}

/** 🖱️ The option a right-click in the viewport of a running tool takes: the one the tool binds to the right button,
 * else the one that steps back (bound to Backspace). Without either a right-click ends the tool. */
export function engagementContextOption<T extends EngagementKeyOption>(options: readonly T[]): T | undefined {
  return options.find((option) => option.detail?.toLowerCase() === "rightclick") ?? engagementStepBackOption(options);
}

/**
 * 🧭️ Typed text wins over keys: a digit, minus, point or comma starts a value, and while text exists
 * Enter submits it, Backspace erases from it and Escape drops it. Otherwise a bound chord acts at once.
 * Enter and Backspace are left to a focused control, and Tab is taken in the viewport only. Enter and Backspace
 * without a bound transition are swallowed so they cannot reach a global shortcut; an unbound Escape is left to the
 * shell, which ends the tool.
 */
export function engagementKeyCommand(state: EngagementKeyState, event: EngagementKeyEvent): EngagementKeyCommand | null {
  if (!state.sessionActive || state.surface === "typing" || !engagementIsKeyed(state.options)) return null;
  const { key } = event;
  if (!state.draft && (event.metaKey || event.ctrlKey) && !event.altKey && !event.shiftKey && key.toLowerCase() === "z") {
    const back = engagementStepBackOption(state.options);
    return back ? { kind: "select", id: back.id } : null;
  }
  if ((key === "Enter" || key === "Backspace" || key === " ") && state.surface === "control") return null;
  if (key === " ") return null;
  const arrow = key.startsWith("Arrow");
  if (arrow && state.surface === "control") return null;
  const accelerated = Boolean(event.metaKey || (event.ctrlKey && !event.altKey));
  const printable = key.length === 1 && !accelerated;
  if (state.draft) {
    if (arrow && engagementNumber(state.draft) !== null) {
      const stepped = engagementShortcutOption(event, state.options, state.overrides);
      return stepped ? { kind: "select", id: stepped.id } : null;
    }
    if (key === "Enter") return { kind: "submit", text: state.draft };
    if (key === "Backspace") return { kind: "draft", text: state.draft.slice(0, -1) };
    if (key === "Escape") return { kind: "draft", text: "" };
    return printable ? { kind: "draft", text: state.draft + key } : null;
  }
  if (printable && /[\d.,-]/.test(key)) return { kind: "draft", text: key };
  if (key === "Tab" && (state.surface !== "viewport" || event.shiftKey)) return null;
  const option = engagementShortcutOption(event, state.options, state.overrides);
  if (option) return { kind: "select", id: option.id };
  return (key === "Enter" || key === "Backspace") && !accelerated && !event.altKey ? { kind: "ignore" } : null;
}

/** 🧹️ Keeps only letters and digits of an action name or query, PascalCased per word. */
export function normalizeEngagementActionText(text: string): string {
  const decimalMarker = "\u0001";
  const withProtectedDecimals = text.replace(/(\d)\.(\d)/g, `$1${decimalMarker}$2`);
  return withProtectedDecimals
    .replace(new RegExp(`[^\\p{L}\\p{N}${decimalMarker}]+`, "gu"), " ")
    .trim()
    .split(/\s+/)
    .filter(Boolean)
    .flatMap((word) => word.split(/(?=\p{Lu})/u))
    .filter(Boolean)
    .map((word) => word.split(decimalMarker).join("."))
    .map((word) => word.charAt(0).toUpperCase() + word.slice(1).toLowerCase())
    .join("");
}

/** 🏅️ Exact key, then exact label, then label, key and id prefixes, then any substring; `-1` for no match and for numbers. */
export function engagementRankScore(query: string, item: EngagementKeyOption): number {
  const typed = query.trim().toLowerCase();
  if (!typed || engagementNumber(typed) !== null) return -1;
  const detail = (item.detail ?? "").toLowerCase();
  if (detail === typed) return 5000;
  const needle = normalizeEngagementActionText(query).toLowerCase();
  if (!needle) return -1;
  const label = normalizeEngagementActionText(item.label).toLowerCase();
  const id = item.id.toLowerCase();
  if (label === needle) return 4000;
  if (label.startsWith(needle)) return 3000 - label.length;
  if (detail.startsWith(needle)) return 2000 - detail.length;
  if (id.startsWith(needle)) return 1000 - id.length;
  return `${label} ${detail} ${id}`.includes(needle) ? 500 : -1;
}

/** 🔎️ The options a query selects, best first; an empty query keeps the program's own order. */
export function filterEngagementOptions<T extends EngagementKeyOption>(query: string, items: readonly T[]): T[] {
  if (!query.trim()) return [...items];
  return items
    .map((item) => ({ item, score: engagementRankScore(query, item) }))
    .filter((row) => row.score >= 0)
    .sort((a, b) => b.score - a.score)
    .map((row) => row.item);
}
