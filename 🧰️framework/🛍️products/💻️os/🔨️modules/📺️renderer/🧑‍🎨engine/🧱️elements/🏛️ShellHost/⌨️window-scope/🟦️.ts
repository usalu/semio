// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/ShellHost/window-scope/component.ts
/** ⌨️ Seed the active window from its layout and bind shortcuts to the mounted instance that receives input. */
// #endregion 🧲️Header

import { type WindowLayoutNode, windowIdOf } from "@semio-tech/ui-layout";
import { activeRunIdV1 } from "../../🛠️ShellHelpers/⏯️tool-run-window/🟦️.ts";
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

/** 🧰️ A utility shortcut affects only its mounted window. Repeating the shortcut keeps the current utility armed. */
export function resolveUtilityChordV1(
  kinds: readonly { readonly id: string; readonly utilities?: readonly string[] }[],
  mounted: readonly WindowScopeInstanceV1[],
  windowId: string | null | undefined,
  utilityId: string,
  armed: (id: string) => boolean,
): { readonly kind: "unowned" } | { readonly kind: "arm" | "keep"; readonly windowId: string } {
  const instance = mounted.find(entry => entry.id === windowId);
  if (!instance || !kinds.find(kind => kind.id === instance.windowKindId)?.utilities?.includes(utilityId)) return { kind: "unowned" };
  return { kind: armed(instance.id) ? "keep" : "arm", windowId: instance.id };
}

/** ⌨️ The action ids ONE window kind declares (`window_kind_action_refs` in a plugin manifest). */
export type WindowScopeKindV1 = { readonly id: string; readonly actionIds: readonly string[] };

/** 🎯️ The addressed window owns the action or the shortcut is unavailable in this window. */
export type WindowScopeTargetKindV1 = "focused" | "unowned";
export type WindowScopeTargetV1 = { readonly kind: WindowScopeTargetKindV1; readonly windowId: string | null };

export type WindowScopeQueryV1 = {
  readonly kinds: readonly WindowScopeKindV1[];
  readonly mounted: readonly WindowScopeInstanceV1[];
  readonly focusedWindowId: string | null | undefined;
  readonly actionId: string;
};

/** 🪟️ A local shortcut can only invoke an action declared for the receiving window’s kind. */
export function resolveKeybindingTargetWindowV1(query: WindowScopeQueryV1): WindowScopeTargetV1 {
  const instance = query.mounted.find(entry => entry.id === query.focusedWindowId);
  if (instance && query.kinds.some(kind => kind.id === instance.windowKindId && kind.actionIds.includes(query.actionId))) {
    return { kind: "focused", windowId: instance.id };
  }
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

//#endregion ⌨️KeybindingTarget

/** 🖱️ The innermost hovered surface owned by this shell root. */
export function hoveredWindowIdV1(root: Element | null): string | null {
  if (!root) return null;
  const hovered = root.querySelectorAll("[data-window-instance-id]:hover");
  for (let i = hovered.length - 1; i >= 0; i--) {
    const id = hovered[i]?.getAttribute("data-window-instance-id");
    if (id) return id;
  }
  return null;
}

//#region 🛡️ReservedShellChords
/** 🔙️ These shell controls yield their chords to an app that binds them: `mod+[` and `mod+]` restack layers in a canvas editor and `mod+alt+v` pastes its style; everywhere else they navigate and switch to the viewer. */
export const APP_YIELDING_SHELL_CONTROL_IDS: ReadonlySet<string> = new Set(["ui.nav.back", "ui.nav.forward", "ui.nav.up", "playground.navbar.roles.viewer"]);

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
export function reservedShellChordsV1(shellTable: Readonly<Record<string, string>>, overrides: Readonly<Record<string, string>> = {}): ReadonlySet<string> {
  const reserved = new Set<string>();
  for (const controlId of Object.keys(shellTable)) {
    if (APP_YIELDING_SHELL_CONTROL_IDS.has(controlId)) continue;
    const keys = overrides[controlId] ?? shellTable[controlId] ?? "";
    for (const chord of keys.split(",").map((key) => key.trim().toLowerCase()).filter(Boolean)) {
      if (chordCarriesAcceleratorV1(chord)) reserved.add(chord);
    }
  }
  return reserved;
}
//#endregion 🛡️ReservedShellChords

//#region 🗣️UnownedHint
/** 🚦️ An unavailable shortcut shows the primary language or all translations when no language matches. */
export type WindowScopeLabelV1 = { readonly en: string; readonly de: string };
export const KEYBINDING_UNOWNED_LABEL: WindowScopeLabelV1 = { en: "not available in this window", de: "in diesem Fenster nicht verfügbar" };
export const KEYBINDING_UNOWNED_CODE = "shell.window-scope.unowned-chord";

/** 🚦️ `⌘⇧G · Add Generation — not available in this window`, in the reader's language. `label` is the
 * verb's already-localized label; `chord` is the chord as the app declared it. */
export function keybindingUnownedTextV1(locale: string, chord: string, label: string): string {
  return `${chord} · ${label} — ${localizedLabelTextV1(KEYBINDING_UNOWNED_LABEL, locale)}`;
}
//#endregion 🗣️UnownedHint

//#region ▶️ToolRunStart
/** ▶️ The framework's reserved action that starts a tool run; its tool is a required argument. */
export const TOOL_RUN_START_ACTION_ID_V1 = "toolRunStart";

/** ▶️ Start a bound run, the pane's active utility, the app's active tool or its only runnable mode tool. */
export function toolRunStartArgsV1(query: {
  readonly actionId: string;
  readonly args: unknown;
  readonly tools: Parameters<typeof activeRunIdV1>[2];
  readonly activeToolId: string | null;
  readonly utilities: Parameters<typeof activeRunIdV1>[0];
  readonly allowed: readonly string[];
  readonly activeUtilityId: string | null | undefined;
}): Readonly<Record<string, unknown>> | null {
  if (query.actionId !== TOOL_RUN_START_ACTION_ID_V1) return null;
  const args = typeof query.args === "object" && query.args !== null ? (query.args as Record<string, unknown>) : {};
  if (typeof args.toolId === "string") return args;
  const runs = query.tools.filter(tool => tool.run != null);
  const local = query.utilities.filter(entry => query.allowed.includes(entry.id));
  const toolId = activeRunIdV1(local, query.activeUtilityId, runs, query.activeToolId) ?? (runs.length === 1 ? runs[0]!.id : undefined);
  return toolId ? { ...args, toolId } : null;
}
//#endregion ▶️ToolRunStart

//#region ⏪️HistoryChords
/** ⏪️ The chords of the two history verbs when an app declares none of its own (`mod` is ctrl or meta, as everywhere). */
export const HISTORY_VERB_CHORDS_V1 = { undo: "mod+z", redo: "mod+shift+z,mod+y" } as const;

/** ⌨️ The chords one control currently answers to: the user's override of its control id (Settings ▸ Hotkeys writes it under the action id) wins over the declared default; both are comma-separated alternatives, compared lower-cased. An override of `""` unbinds the control. */
export function effectiveChordsV1(declared: string, controlId: string, overrides: Readonly<Record<string, string>> = {}): readonly string[] {
  return (overrides[controlId] ?? declared).split(",").map((key) => key.trim().toLowerCase()).filter(Boolean);
}

/** 🎛️ The chords that run one command: the user's override for its id, else the manifest's chords for this platform. */
export function commandChordsV1(command: Readonly<{ id: string; keybindings: readonly Readonly<{ chord: string; platform?: string }>[] }>, platform: string | undefined, overrides: Readonly<Record<string, string>>): readonly string[] {
  return effectiveChordsV1(command.keybindings.filter((binding) => binding.platform === undefined || binding.platform === platform).map((binding) => binding.chord).join(","), command.id, overrides);
}

/** ⏪️ The history verb a keydown asks for under the user's overrides, or `null`; `matches` is the shell's chord matcher. */
export function historyVerbForChordV1<E>(event: E, overrides: Readonly<Record<string, string>>, matches: (event: E, chord: string) => boolean): "undo" | "redo" | null {
  for (const verb of ["undo", "redo"] as const) {
    if (effectiveChordsV1(HISTORY_VERB_CHORDS_V1[verb], verb, overrides).some((chord) => matches(event, chord))) return verb;
  }
  return null;
}
//#endregion ⏪️HistoryChords
