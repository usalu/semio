/** ⌨️ Shortcut catalogue of an app and its shell: one row per control with the chords in force, derived from the manifest's keybindings and utility, tool, action and command keys. Twin of `🦀️.rs`; neutral cases: `🧪️tests/🧫️fixtures/🔣️.json`; the shell's own rows: `🔣️shell.json`. */

/** 🗂️ The heading one row is listed under. */
export type ShortcutTopicV1 = "tools" | "edit" | "view" | "application";

/** 🌐️ A label in both authored languages. */
export type ShortcutLabelV1 = { readonly en: string; readonly de: string };

/** 📇️ One control and the chords that reach it, comma-separated; `contexts` names the window kinds (`window:`) or modes (`mode:`) a utility or tool key is limited to. */
export type ShortcutRowV1 = {
  readonly controlId: string;
  readonly label: ShortcutLabelV1;
  keys: string;
  readonly topic: ShortcutTopicV1;
  readonly scope: "app" | "shell";
  readonly yields: boolean;
  readonly contexts: readonly string[];
};

/** 💥️ Two rows one chord would reach. */
export type ShortcutConflictV1 = { readonly chord: string; readonly first: string; readonly second: string };

/** 🪪️ The id a user override is stored under: the action id, followed by `:name=value` for every text argument. */
export function keybindingControlIdV1(action: string, args?: unknown): string {
  if (typeof args !== "object" || args === null || Array.isArray(args)) return action;
  const parts = Object.entries(args).flatMap(([name, value]) => (typeof value === "string" ? [`:${name}=${value}`] : []));
  return `${action}${parts.sort().join("")}`;
}

/** 🔎️ The action of an app's own find: an app declares it as a keybinding with the panel tab that holds its search and the key of the field to focus. */
export const APP_FIND_ACTION_ID = "openAppFind";
/** 🪪️ The shell's own find control. */
export const SHELL_FIND_CONTROL_ID = "ui.find.toggle";
/** ⌨️ The chord the shell's own find moves to while an app declares a find. */
export const SHELL_FIND_YIELD_KEYS = "mod+shift+f";

export type AppFindPanelV1 = { readonly panelTabId: string; readonly fieldKey: string };
export type AppFindToolV1 = { readonly toolId: string; readonly windowKindId: string; readonly inputIdPrefix: string };
export type AppFindV1 = AppFindPanelV1 | AppFindToolV1;

/** 🔎️ The find one binding declares, `null` for every other binding. */
export function appFindV1(action: string, args?: unknown): AppFindV1 | null {
  if (action !== APP_FIND_ACTION_ID || typeof args !== "object" || args === null || Array.isArray(args)) return null;
  const entry = args as Record<string, unknown>;
  const keys = Object.keys(entry);
  const text = (name: string): string | null => typeof entry[name] === "string" && entry[name].length > 0 ? entry[name] : null;
  const panelTabId = text("panelTabId"), fieldKey = text("fieldKey");
  if (keys.length === 2 && panelTabId !== null && fieldKey !== null) return { panelTabId, fieldKey };
  const toolId = text("toolId"), windowKindId = text("windowKindId"), inputIdPrefix = text("inputIdPrefix");
  return keys.length === 3 && toolId !== null && windowKindId !== null && inputIdPrefix !== null ? { toolId, windowKindId, inputIdPrefix } : null;
}

/** 🗺️ The find an app declares among its keybindings. */
export function declaredAppFindV1(app: { readonly keybindings: readonly { readonly action: { readonly action: string; readonly args?: unknown } }[] } | null | undefined): AppFindV1 | null {
  for (const binding of app?.keybindings ?? []) {
    const found = appFindV1(binding.action.action, binding.action.args);
    if (found) return found;
  }
  return null;
}

/** 🤝️ The user's shell overrides, with the shell's find moved aside while the app declares its own; a user override wins. */
export function shellOverridesForAppV1(overrides: Readonly<Record<string, string>>, declaresFind: boolean): Readonly<Record<string, string>> {
  return declaresFind && overrides[SHELL_FIND_CONTROL_ID] === undefined ? { ...overrides, [SHELL_FIND_CONTROL_ID]: SHELL_FIND_YIELD_KEYS } : overrides;
}

/** ✂️ The comma-separated alternatives of one declaration. */
export function shortcutChordsV1(keys: string): readonly string[] {
  return keys.split(",").map((chord) => chord.trim()).filter(Boolean);
}

const KEY_NAMES: Readonly<Record<string, string>> = { up: "arrowup", down: "arrowdown", left: "arrowleft", right: "arrowright", esc: "escape", return: "enter" };
const MODIFIER_NAMES: Readonly<Record<string, string>> = { control: "ctrl", cmd: "meta", super: "meta", win: "meta", option: "alt" };

/** 🧮️ One spelling per physical chord on a platform: `mod` resolved, modifiers ordered, arrow names unified. */
export function canonicalShortcutChordV1(chord: string, apple: boolean): string {
  const parts = chord.trim().toLowerCase().split("+").map((part) => part.trim());
  const key = parts.pop() ?? "";
  const modifiers = new Set(parts.map((part) => (part === "mod" ? (apple ? "meta" : "ctrl") : (MODIFIER_NAMES[part] ?? part))));
  return [...[...modifiers].sort(), KEY_NAMES[key] ?? key].join("+");
}

function disjointContexts(left: ShortcutRowV1, right: ShortcutRowV1): boolean {
  const kinds = (row: ShortcutRowV1) => [...new Set(row.contexts.map((context) => context.split(":")[0]))].sort().join();
  return left.contexts.length > 0 && right.contexts.length > 0 && kinds(left) === kinds(right) && !left.contexts.some((context) => right.contexts.includes(context));
}

/** 💥️ Every chord two controls claim on a platform. A shell chord only competes when it carries Command or Control, and an app may take it over when the shell row yields. */
export function shortcutConflictsV1(rows: readonly ShortcutRowV1[], apple: boolean): readonly ShortcutConflictV1[] {
  const claims = new Map<string, ShortcutRowV1[]>();
  for (const row of rows.filter((entry) => !entry.controlId.startsWith("gesture:"))) {
    for (const chord of new Set(shortcutChordsV1(row.keys).map((entry) => canonicalShortcutChordV1(entry, apple)))) claims.set(chord, [...(claims.get(chord) ?? []), row]);
  }
  const conflicts = new Map<string, ShortcutConflictV1>();
  for (const [chord, claimants] of claims) {
    const accelerator = chord.split("+").slice(0, -1).some((part) => part === "ctrl" || part === "meta");
    claimants.forEach((left, index) => {
      for (const right of claimants.slice(index + 1)) {
        const shells = [left, right].filter((row) => row.scope === "shell");
        const competes = shells.length === 0 ? !disjointContexts(left, right) : shells.length === 1 ? accelerator && !shells[0]!.yields : accelerator;
        if (!competes || left.controlId === right.controlId) continue;
        const [first, second] = [left.controlId, right.controlId].sort() as [string, string];
        conflicts.set(`${chord} ${first} ${second}`, { chord, first, second });
      }
    });
  }
  return [...conflicts.keys()].sort().map((key) => conflicts.get(key)!);
}

/** ➕️ Adds one declaration: the same control collects its chords and contexts in one row. */
export function declareShortcutV1(rows: ShortcutRowV1[], declared: ShortcutRowV1): void {
  const index = rows.findIndex((row) => row.controlId === declared.controlId && row.scope === declared.scope);
  if (index < 0) {
    rows.push({ ...declared });
    return;
  }
  const row = rows[index]!;
  const known = new Set(shortcutChordsV1(row.keys).map((chord) => chord.toLowerCase()));
  const keys = [...shortcutChordsV1(row.keys), ...shortcutChordsV1(declared.keys).filter((chord) => !known.has(chord.toLowerCase()))].join(",");
  rows[index] = { ...row, keys, contexts: [...new Set([...row.contexts, ...declared.contexts])] };
}

type ManifestOption = { readonly value: string; readonly label: unknown };
type ManifestArg = { readonly id: string; readonly schema?: unknown };
type ManifestAction = { readonly id: string; readonly label: unknown; readonly kind?: string; readonly args?: readonly ManifestArg[]; readonly keys?: string | null };
type ManifestCommand = Omit<ManifestAction, "keys"> & { readonly keybindings?: readonly { readonly chord: string; readonly platform?: string | null }[] };
type ManifestKeyed = { readonly id: string; readonly label: unknown; readonly keys?: string | null };

/** 📦️ The manifest fields the catalogue reads. */
export type ShortcutManifestV1 = {
  readonly keybindings?: readonly { readonly keys: string; readonly action: { readonly action: string; readonly args?: unknown } }[];
  readonly actions?: readonly ManifestAction[];
  readonly commands?: readonly ManifestCommand[];
  readonly windowKinds?: readonly { readonly id: string; readonly actions?: readonly ManifestAction[]; readonly utilities?: readonly string[] }[];
  readonly modes?: readonly { readonly id: string; readonly tools?: readonly string[] }[];
  readonly utilities?: readonly ManifestKeyed[];
  readonly tools?: readonly ManifestKeyed[];
};

const humanized = (id: string): string => (id.charAt(0).toUpperCase() + id.slice(1)).replace(/(?<=.)(\p{Lu})/gu, " $1");

/** 🏷️ The headings, in the order they are listed. */
export const SHORTCUT_TOPICS_V1: readonly { readonly topic: ShortcutTopicV1; readonly label: ShortcutLabelV1 }[] = [
  { topic: "tools", label: { en: "Tools", de: "Werkzeuge" } },
  { topic: "edit", label: { en: "Editing", de: "Bearbeiten" } },
  { topic: "view", label: { en: "View", de: "Ansicht" } },
  { topic: "application", label: { en: "Application", de: "Programm" } },
];

/** 🔍️ The rows that match `query` in their label or chords, grouped by topic and sorted by label; empty topics are left out. */
export function shortcutOverviewV1(rows: readonly ShortcutRowV1[], query: string, locale: "en" | "de"): readonly { readonly topic: ShortcutTopicV1; readonly label: ShortcutLabelV1; readonly rows: readonly ShortcutRowV1[] }[] {
  const needle = query.trim().toLowerCase();
  const matches = rows.filter((row) => !needle || row.label[locale].toLowerCase().includes(needle) || row.keys.toLowerCase().includes(needle));
  return SHORTCUT_TOPICS_V1.map((group) => ({ ...group, rows: matches.filter((row) => row.topic === group.topic).sort((left, right) => left.label[locale].localeCompare(right.label[locale]) || left.controlId.localeCompare(right.controlId)) })).filter((group) => group.rows.length > 0);
}

/** 📚️ Every shortcut `app` declares, one row per control; `text` resolves a manifest label into one authored language. */
export function appShortcutRowsV1(app: ShortcutManifestV1, text: (label: unknown, locale: "en" | "de") => string): ShortcutRowV1[] {
  const rows: ShortcutRowV1[] = [];
  const labelOf = (label: unknown): ShortcutLabelV1 => ({ en: text(label, "en"), de: text(label, "de") });
  const named = (label: unknown, id: string): ShortcutLabelV1 => (label === undefined ? { en: humanized(id), de: humanized(id) } : labelOf(label));
  const actions = [...(app.actions ?? []), ...(app.windowKinds ?? []).flatMap((window) => window.actions ?? [])];
  const keyed = (action: "setActiveUtility" | "setActiveTool", argument: "utilityId" | "toolId", id: string, keys: string, controlId = `${action}:${argument}=${id}`): void => {
    const utility = action === "setActiveUtility";
    const label = (utility ? app.utilities : app.tools)?.find((entry) => entry.id === id)?.label;
    const contexts = utility
      ? (app.windowKinds ?? []).filter((window) => window.utilities?.includes(id)).map((window) => `window:${window.id}`)
      : (app.modes ?? []).filter((mode) => mode.tools?.includes(id)).map((mode) => `mode:${mode.id}`);
    declareShortcutV1(rows, { controlId, label: named(label, id), keys, topic: "tools", scope: "app", yields: false, contexts });
  };
  const bound = (id: string, args: unknown, keys: string): void => {
    const record = (typeof args === "object" && args !== null ? args : {}) as Record<string, unknown>;
    if (id === "setActiveUtility" && typeof record.utilityId === "string") return keyed("setActiveUtility", "utilityId", record.utilityId, keys, keybindingControlIdV1(id, args));
    if (id === "setActiveTool" && typeof record.toolId === "string") return keyed("setActiveTool", "toolId", record.toolId, keys, keybindingControlIdV1(id, args));
    const declared = app.commands?.find((command) => command.id === id) ?? actions.find((action) => action.id === id);
    const base = named(declared?.label, id);
    const options = Object.entries(record).flatMap(([name, value]) => {
      if (typeof value !== "string") return [];
      const option = (declared?.args?.find((arg) => arg.id === name)?.schema as { readonly options?: readonly ManifestOption[] } | undefined)?.options?.find((entry) => entry.value === value);
      return [named(option?.label, value)];
    });
    const label = options.length === 0 ? base : { en: `${base.en}: ${options.map((option) => option.en).join(", ")}`, de: `${base.de}: ${options.map((option) => option.de).join(", ")}` };
    declareShortcutV1(rows, { controlId: keybindingControlIdV1(id, args), label, keys, topic: declared?.kind === "view" ? "view" : "edit", scope: "app", yields: false, contexts: [] });
  };
  for (const binding of app.keybindings ?? []) bound(binding.action.action, binding.action.args, binding.keys);
  for (const command of app.commands ?? []) for (const binding of command.keybindings ?? []) if (!binding.platform) bound(command.id, undefined, binding.chord);
  const taken = (id: string, keys: string): boolean => shortcutChordsV1(keys).some((chord) => rows.some((row) => row.controlId !== id && shortcutChordsV1(row.keys).some((known) => known.toLowerCase() === chord.toLowerCase())));
  for (const action of actions) if (action.keys && !((action.id === "clearSelection" || action.id === "selectAll") && taken(action.id, action.keys))) bound(action.id, undefined, action.keys);
  for (const utility of app.utilities ?? []) if (utility.keys) keyed("setActiveUtility", "utilityId", utility.id, utility.keys);
  for (const tool of app.tools ?? []) if (tool.keys) keyed("setActiveTool", "toolId", tool.id, tool.keys);
  return rows;
}
