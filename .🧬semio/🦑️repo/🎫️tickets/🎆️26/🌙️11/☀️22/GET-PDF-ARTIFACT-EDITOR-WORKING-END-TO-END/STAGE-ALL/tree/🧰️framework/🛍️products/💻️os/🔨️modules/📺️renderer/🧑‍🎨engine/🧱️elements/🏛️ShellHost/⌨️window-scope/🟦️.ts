// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/ShellHost/window-scope/component.ts
/** ⌨️ Which window a mode opens ACTIVE, and which window an app-wide chord addresses — as an
 * OWNED unit: no React, no shell imports, so a law can drive both decisions without building the
 * shell's element graph (the same separation `🔀️surface-switch` keeps).
 *
 * 🏁️ What this exists for: a seeded mode layout left `activeWindowId` at `null` until the user
 * clicked, and the keybinding loop resolved a chord against the FOCUSED window kind alone. Together
 * those made every window-owned verb unreachable by keyboard — `mod+shift+g` (Add Generation) on
 * `generation3d` reached nothing at boot in either mode, because no window was active AND, once one
 * was, the active window was not the one that owns the verb.
 * Ticket 26/09/09/PROCEDURAL-3D-END-TO-END. */
// #endregion 🧲️Header

import { type WindowLayoutNode, windowIdOf } from "@semio-tech/ui-layout";
import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";

//#region 🪟️DockSeed
/** 🪟️ One tab stack of a seeded mode layout, in layout order: the window instance ids it holds and
 * the one its tab bar shows. Deliberately a projection and not the contract `WindowLayoutNode`, so
 * the wgpu shell's Rust twin and a fixture row describe the same thing. */
export type WindowScopeStackV1 = { readonly windowIds: readonly string[]; readonly activeWindowId?: string | null };

/** 🪟️ Flattens a mode layout (the contract `WindowLayoutNode`) into its tab stacks, in layout order. A bare window leaf counts as a
 * one-window stack, which is what the contract `reconcileWindows` makes of it downstream. */
export function modeLayoutStacksV1(node: WindowLayoutNode | null | undefined): readonly WindowScopeStackV1[] {
  if (!node) return [];
  if (node.kind === "window") return [{ windowIds: [windowIdOf(node)], activeWindowId: windowIdOf(node) }];
  if (node.kind === "stack") return [{ windowIds: node.children.map(windowIdOf), activeWindowId: node.activeWindowId ?? (node.children[0] && windowIdOf(node.children[0])) ?? null }];
  return node.children.flatMap((child) => modeLayoutStacksV1(child));
}

/** 🪟️ The window a freshly seeded mode layout opens ACTIVE, or `null` when the seed must be left
 * alone: a mode with windows always has exactly one active window, so that every window-scoped verb,
 * chord badge and Actions rail has an owner before the user's first click. Answers `null` — meaning
 * "keep what you have" — when the layout is empty or when `activeWindowId` already names one of its
 * windows, which is what keeps an explicit canvas-background deactivation from being re-seeded. */
export function dockSeedActiveWindowIdV1(stacks: readonly WindowScopeStackV1[], activeWindowId: string | null | undefined): string | null {
  const windowIds = stacks.flatMap((stack) => [...stack.windowIds]);
  if (windowIds.length === 0) return null;
  if (activeWindowId != null && windowIds.includes(activeWindowId)) return null;
  for (const stack of stacks) {
    const active = stack.activeWindowId ?? stack.windowIds[0];
    if (active != null && stack.windowIds.includes(active)) return active;
  }
  return windowIds[0] ?? null;
}
//#endregion 🪟️DockSeed

//#region ⌨️KeybindingTarget
/** ⌨️ A live window instance of the active mode, with the kind whose declaration owns its verbs. */
export type WindowScopeInstanceV1 = { readonly id: string; readonly windowKindId: string };

/** ⌨️ The action ids ONE window kind declares (`window_kind_action_refs` in a plugin manifest). */
export type WindowScopeKindV1 = { readonly id: string; readonly actionIds: readonly string[] };

/** ⌨️ Where an app-wide chord lands.
 * - `focused` — the focused window's kind declares the verb; nothing moves.
 * - `owner` — another window MOUNTED IN THE ACTIVE MODE declares it; the chord addresses (and
 *   activates) that window, whether or not it is focused — the one under the pointer when it declares
 *   the verb, else the first in layout order. This is what makes a chord table that
 *   names an app-wide key usable for a window-owned verb without naming the window twice.
 * - `unowned` — no window of the active mode declares it. The chord is a deliberate no-op with a
 *   visible hint; it must never be a silently dead key. */
export type WindowScopeTargetKindV1 = "focused" | "owner" | "unowned";
export type WindowScopeTargetV1 = { readonly kind: WindowScopeTargetKindV1; readonly windowId: string | null };

export type WindowScopeQueryV1 = {
  readonly kinds: readonly WindowScopeKindV1[];
  readonly mounted: readonly WindowScopeInstanceV1[];
  readonly focusedWindowId: string | null | undefined;
  readonly hoveredWindowId?: string | null | undefined;
  readonly actionId: string;
};

/** ⌨️ Resolves the window an app-wide chord addresses. `mounted` is the active mode's window
 * instances in layout order — NOT every window kind the app declares, because a verb owned by a
 * window the current mode does not mount has no reachable owner and must say so. */
export function resolveKeybindingTargetWindowV1(query: WindowScopeQueryV1): WindowScopeTargetV1 {
  const actionIdsByKind = new Map(query.kinds.map((kind) => [kind.id, new Set(kind.actionIds)] as const));
  const declares = (windowKindId: string): boolean => actionIdsByKind.get(windowKindId)?.has(query.actionId) === true;
  const focused = query.focusedWindowId == null ? undefined : query.mounted.find((instance) => instance.id === query.focusedWindowId);
  if (focused && declares(focused.windowKindId)) return { kind: "focused", windowId: focused.id };
  const hovered = query.hoveredWindowId == null ? undefined : query.mounted.find((instance) => instance.id === query.hoveredWindowId);
  const owner = hovered && declares(hovered.windowKindId) ? hovered : query.mounted.find((instance) => declares(instance.windowKindId));
  if (owner) return { kind: "owner", windowId: owner.id };
  return { kind: "unowned", windowId: null };
}

/** ⌨️ Where an app chord goes: `suppressed` — an editable field owns the key; `command` — the bound id is a declared command of the program, dispatched app-wide through the funnel with no window; `window`/`unowned` — the window-owner rule of {@link resolveKeybindingTargetWindowV1}. Fixture shared with the wgpu twin `route_app_keybinding_v1`: `🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️keybinding-route/🔣️.json`. */
export type AppKeybindingRouteV1 = { readonly kind: "suppressed" } | { readonly kind: "command" } | { readonly kind: "window" | "unowned"; readonly target: WindowScopeTargetV1 };

/** ⌨️ Routes one matched app chord; `isCommand` is whether {@link resolveProgramCommandAddressV1} resolves the bound id and `editableFocused` whether an editable field holds focus. */
export function routeAppKeybindingV1(query: WindowScopeQueryV1 & { readonly isCommand: boolean; readonly editableFocused: boolean }): AppKeybindingRouteV1 {
  if (query.editableFocused) return { kind: "suppressed" };
  if (query.isCommand) return { kind: "command" };
  const target = resolveKeybindingTargetWindowV1(query);
  return { kind: target.windowId === null ? "unowned" : "window", target };
}

/** 🖱️ The window instance the pointer rests over, read from the browser's own `:hover` state (the last pointer position, no listener, no focus), or `null` when it rests over none. */
export function hoveredWindowIdV1(root: ParentNode | null): string | null {
  const hovered = root?.querySelectorAll<HTMLElement>("[data-slot=\"window\"]:hover");
  return hovered && hovered.length > 0 ? (hovered[hovered.length - 1]?.id || null) : null;
}
//#endregion ⌨️KeybindingTarget

//#region 🛡️ReservedShellChords
/** 🛡️ Whether a chord carries the platform ACCELERATOR (`mod`/`ctrl`/`meta`). The shell reserves only
 * accelerator-carrying chords from app dispatch, which is the rule the wgpu shell's
 * `is_reserved_shell_chord` already applies: a bare key (`escape`, `enter`, `arrowleft`) belongs to
 * whichever surface has focus — it is what lets a node-graph canvas own bare arrows — while an
 * accelerator chord the shell's own chrome answers is never an app's to shadow. */
export function chordCarriesAcceleratorV1(chord: string): boolean {
  return chord
    .toLowerCase()
    .split("+")
    .slice(0, -1)
    .some((segment) => segment === "mod" || segment === "ctrl" || segment === "meta" || segment === "cmd");
}

/** 🛡️ The chords the shell's own chrome owns, as the app-keybinding loop must see them: every
 * accelerator-carrying alternative of every SHELL control binding, after the user's overrides.
 *
 * 🏁️ Why this exists: `build_definition` mints a keybinding for each framework-reserved action a
 * declared tool run injects, and `toolRunStep`'s is `mod+alt+arrowright` — the SAME chord as the
 * navbar's `ui.shell.mode.next`. With no window active the app loop never resolved it and the
 * collision was invisible; the moment a mode seeds an active window (see
 * {@link dockSeedActiveWindowIdV1}) the app half swallowed every mode switch. Two owners for one
 * chord is a framework defect either way: the shell's chrome wins, exactly as it does on wgpu. */
export function reservedShellChordsV1(shellTable: Readonly<Record<string, string>>, overrides: Readonly<Record<string, string>> = {}, claimed: ReadonlyMap<string, string> = new Map()): ReadonlySet<string> {
  const reserved = new Set<string>();
  for (const controlId of Object.keys(shellTable)) {
    const keys = overrides[controlId] ?? shellTable[controlId] ?? "";
    for (const chord of keys.split(",").map((key) => key.trim().toLowerCase()).filter(Boolean)) {
      if (chordCarriesAcceleratorV1(chord) && !claimed.has(chord)) reserved.add(chord);
    }
  }
  return reserved;
}
//#endregion 🛡️ReservedShellChords

//#region 🤝️ClaimedShellChords
/** 🤝️ The shell verbs an app may take over by binding their chord: a document editor's own find and print replace the shell's find surface and command palette while it has the keyboard. */
export const APP_CLAIMABLE_SHELL_CONTROLS_V1 = ["ui.find.toggle", "ui.search.toggle"] as const;

/** 🤝️ Every claimable shell chord an app keybinding takes over, mapped to the shell verb it takes it from; an override of the verb or of the action moves the chord. */
export function appClaimedShellChordsV1(
  keybindings: readonly { readonly keys: string; readonly action: { readonly action: string } }[],
  shellTable: Readonly<Record<string, string>>,
  overrides: Readonly<Record<string, string>> = {},
): ReadonlyMap<string, string> {
  const bound = new Set(keybindings.flatMap((binding) => effectiveChordsV1(binding.keys, binding.action.action, overrides)));
  const claimed = new Map<string, string>();
  for (const controlId of APP_CLAIMABLE_SHELL_CONTROLS_V1) {
    for (const chord of effectiveChordsV1(shellTable[controlId] ?? "", controlId, overrides)) if (bound.has(chord)) claimed.set(chord, controlId);
  }
  return claimed;
}

/** 🔎️ Gives the keyboard to the field a claimed find verb belongs to, the one keyed `…-<actionId>`, once it is rendered; gives up after `frames` frames. */
export function focusClaimedFieldV1(root: ParentNode | null, actionId: string, schedule: (next: () => void) => void, frames = 60): void {
  const field = root?.querySelector<HTMLInputElement>(`input[data-ui-node-key$="-${actionId}"], [data-ui-node-key$="-${actionId}"] input`);
  if (field) {
    field.focus();
    field.select();
  } else if (frames > 0) schedule(() => focusClaimedFieldV1(root, actionId, schedule, frames - 1));
}
//#endregion 🤝️ClaimedShellChords

//#region 🗣️UnownedHint
/** 🚦️ The hint the user SEES when a chord's verb is owned by no window of the active mode. Authored
 * here, in the unit that decides the refusal, rather than in the shell's i18n dictionary: no shell
 * import, so the fixture asserts both languages, and there is no default language — `locale` picks,
 * and nothing falls back to English except an unknown locale, which is the only case where a choice
 * has not been made. */
export type WindowScopeLabelV1 = { readonly en: string; readonly de: string };
export const KEYBINDING_UNOWNED_LABEL: WindowScopeLabelV1 = { en: "not available in this mode", de: "in diesem Modus nicht verfügbar" };
export const KEYBINDING_UNOWNED_CODE = "shell.window-scope.unowned-chord";

/** 🚦️ `⌘⇧G · Add Generation — not available in this mode`, in the reader's language. `label` is the
 * verb's already-localized label; `chord` is the chord as the app declared it. */
export function keybindingUnownedTextV1(locale: string, chord: string, label: string): string {
  return `${chord} · ${label} — ${localizedLabelTextV1(KEYBINDING_UNOWNED_LABEL, locale)}`;
}
//#endregion 🗣️UnownedHint

//#region ⏪️HistoryChords
/** ⏪️ The chords of the two history verbs when an app declares none of its own (`mod` is ctrl or meta, as everywhere). */
export const HISTORY_VERB_CHORDS_V1 = { undo: "mod+z", redo: "mod+shift+z,mod+y" } as const;

/** ⌨️ The chords one control currently answers to: the user's override of its control id (Settings ▸ Hotkeys writes it under the action id) wins over the declared default; both are comma-separated alternatives, compared lower-cased. An override of `""` unbinds the control. */
export function effectiveChordsV1(declared: string, controlId: string, overrides: Readonly<Record<string, string>> = {}): readonly string[] {
  return (overrides[controlId] ?? declared).split(",").map((key) => key.trim().toLowerCase()).filter(Boolean);
}

/** ⏪️ The history verb a keydown asks for under the user's overrides, or `null`; `matches` is the shell's chord matcher. */
export function historyVerbForChordV1<E>(event: E, overrides: Readonly<Record<string, string>>, matches: (event: E, chord: string) => boolean): "undo" | "redo" | null {
  for (const verb of ["undo", "redo"] as const) {
    if (effectiveChordsV1(HISTORY_VERB_CHORDS_V1[verb], verb, overrides).some((chord) => matches(event, chord))) return verb;
  }
  return null;
}
//#endregion ⏪️HistoryChords
