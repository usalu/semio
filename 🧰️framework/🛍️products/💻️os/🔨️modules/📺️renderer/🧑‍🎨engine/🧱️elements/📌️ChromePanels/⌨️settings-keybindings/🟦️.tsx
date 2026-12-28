/** ⌨️ Settings chrome panel, Keybindings tab: the keybinding capture step and the keybindings settings tree. */
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { Button, Input, SHELL_KEYBINDINGS, SharedBorderRow, type TreePanelConfig, formatKeybindingShortcut, humanizeControlId, keybindingPlatformUsesMetaV1, resolveControlLabelId, uiDataLabel } from "@semio-tech/ui-react";
import { shortcutConflictsV1, shortcutOverviewV1, type ShortcutRowV1 } from "../../../../../../../../🔨️modules/🛂️manifest/⌨️shortcuts/🟦️.ts";
import { APP_YIELDING_SHELL_CONTROL_IDS, effectiveChordsV1 } from "../../🏛️ShellHost/⌨️window-scope/🟦️.ts";
import { controlOwnsKeyboardEvent, keyboardEventMatchesChord } from "../../🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import { useEffect } from "../../⚛️react-port/🟦️.ts";
import { shellLabel, shellLabelIfDefined } from "../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import type { SettingsHostApi } from "../⚙️settings-general/🟦️.tsx";

//#region 🔖️os-chrome-panels
//#region SettingsPanel
/** ⌨️ The keys of one keydown a keybinding capture reads — a DOM `KeyboardEvent` satisfies it. */
export type KeybindingCaptureKeyV1 = Pick<globalThis.KeyboardEvent, "key" | "ctrlKey" | "metaKey" | "altKey" | "shiftKey">;

/** ⌨️ What one keydown does to a running keybinding capture: Escape cancels it, a modifier on its own keeps it waiting
 * for the rest of the chord, anything else completes it as `modifiers+key` in the dispatcher's own spelling.
 *
 * A modifier's own keydown used to end the capture — every chord a hand types starts with one — so no chord with a
 * modifier could ever be recorded: pressing ⌃⌥K on "Undo" left it at ⌘Z (ticket 26/09/23 U5, measured with Playwright's
 * keyboard). Rows: `🧫️fixtures/⌨️keybinding-capture/🔣️.json`. */
export function keybindingCaptureStepV1(event: KeybindingCaptureKeyV1): { readonly kind: "cancel" } | { readonly kind: "pending" } | { readonly kind: "chord"; readonly chord: string } {
  if (event.key === "Escape") return { kind: "cancel" };
  const key = event.key.toLowerCase();
  if (key === "control" || key === "meta" || key === "alt" || key === "shift" || key === "os" || key === "altgraph") return { kind: "pending" };
  const parts: string[] = [];
  if (event.ctrlKey) parts.push("ctrl");
  if (event.metaKey) parts.push("meta");
  if (event.altKey) parts.push("alt");
  if (event.shiftKey) parts.push("shift");
  parts.push(key === " " ? "space" : key);
  return { kind: "chord", chord: parts.join("+") };
}

/** ⌨️ `?` (or the user's remap of `ui.shortcuts.open`) opens the overview, never while a field or control owns the key,
 * the canvas text overlay's textarea included. */
export function useShortcutOverviewKey(open: () => void, overrides: Readonly<Record<string, string>>): void {
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const chords = effectiveChordsV1(SHELL_KEYBINDINGS["ui.shortcuts.open"]!, "ui.shortcuts.open", overrides);
      if (event.defaultPrevented || controlOwnsKeyboardEvent(event) || !chords.some((chord) => keyboardEventMatchesChord(event, chord))) return;
      event.preventDefault();
      open();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [open, overrides]);
}

/** ⌨️ The names of shell controls the chrome bundles do not carry. */
const SHELL_CONTROL_NAMES: Readonly<Record<string, Readonly<Record<"en" | "de", string>>>> = {
  "ui.shortcuts.open": { en: "Keyboard shortcuts", de: "Tastenkürzel" },
  "ui.paint.straightLine": { en: "Paint straight line", de: "Gerade Linie malen" },
  "ui.introduction.next": { en: "Next introduction step", de: "Nächster Einführungsschritt" },
  "ui.introduction.back": { en: "Previous introduction step", de: "Vorheriger Einführungsschritt" },
  "ui.shell.mode.next": { en: "Next mode", de: "Nächster Modus" },
  "ui.shell.mode.previous": { en: "Previous mode", de: "Vorheriger Modus" },
};

/** ⌨️ The localized name of one shell or otherwise app-less control. */
function controlName(host: SettingsHostApi, controlId: string): string {
  const labelId = resolveControlLabelId(controlId);
  const named = SHELL_CONTROL_NAMES[controlId]?.[host.shortcuts.locale] ?? host.controlKeybindingLabel(controlId);
  return named !== null ? uiDataLabel(named) : (shellLabelIfDefined(labelId) ?? uiDataLabel(humanizeControlId(labelId)));
}

/** 📚️ Every control with the chords in force: the app's manifest rows, the shell table, and overridden controls neither declares. */
export function settingsShortcutRowsV1(host: SettingsHostApi): readonly ShortcutRowV1[] {
  const { appRows, overrides } = host.shortcuts;
  const own = (controlId: string): ShortcutRowV1 => {
    const name = controlName(host, controlId);
    return { controlId, label: { en: name, de: name }, keys: SHELL_KEYBINDINGS[controlId] ?? "", topic: "application", scope: controlId in SHELL_KEYBINDINGS ? "shell" : "app", yields: APP_YIELDING_SHELL_CONTROL_IDS.has(controlId), contexts: [] };
  };
  const named = appRows.map((row) => {
    const name = host.controlKeybindingLabel(row.controlId);
    return name === null ? row : { ...row, label: { en: name, de: name } };
  });
  const rows = [...named, ...Object.keys(SHELL_KEYBINDINGS).map(own)];
  const declared = new Set(rows.map((row) => row.controlId));
  return [...rows, ...Object.keys(overrides).filter((controlId) => !declared.has(controlId)).map(own)].map((row) => ({ ...row, keys: overrides[row.controlId] ?? row.keys }));
}

/** 💥️ One chord and the names of the controls that claim it. */
export type ClaimedChordV1 = { readonly chord: string; readonly names: readonly string[] };

/** 💥️ Every chord two controls claim on this platform, once, with all its claimants named. */
export function settingsClaimedChordsV1(host: SettingsHostApi): readonly ClaimedChordV1[] {
  const rows = settingsShortcutRowsV1(host);
  const names = new Map(rows.map((row) => [row.controlId, row.label[host.shortcuts.locale]]));
  const claims = new Map<string, Set<string>>();
  for (const { chord, first, second } of shortcutConflictsV1(rows, keybindingPlatformUsesMetaV1())) claims.set(chord, (claims.get(chord) ?? new Set()).add(names.get(first) ?? first).add(names.get(second) ?? second));
  return [...claims].map(([chord, claimants]) => ({ chord, names: [...claimants] }));
}

export function buildSettingsKeybindingsTree(host: SettingsHostApi): TreePanelConfig {
  const { query, setQuery, locale } = host.shortcuts;
  const rows = settingsShortcutRowsV1(host);
  const names = new Map(rows.map((row) => [row.controlId, row.label[locale]]));
  const rivals = new Map<string, Set<string>>();
  for (const { first, second } of shortcutConflictsV1(rows, keybindingPlatformUsesMetaV1())) {
    rivals.set(first, (rivals.get(first) ?? new Set()).add(second));
    rivals.set(second, (rivals.get(second) ?? new Set()).add(first));
  }
  const item = (row: ShortcutRowV1) => {
    const { controlId, keys } = row;
    const conflicting = [...(rivals.get(controlId) ?? [])].map((rival) => names.get(rival) ?? rival).join(", ");
    const capturing = host.keybindingCaptureControlId === controlId;
    return {
      id: `framework.settings.keybindings.${controlId}`,
      label: conflicting ? uiDataLabel(`${row.label[locale]} (${shellLabel("settings.keybindings.conflict")}: ${conflicting})`) : uiDataLabel(row.label[locale]),
      control: (
        <div className="flex items-stretch">
          <span className="flex min-w-[5rem] items-center px-single font-mono text-xs text-muted-foreground">{formatKeybindingShortcut(keys)}</span>
          <SharedBorderRow className="shrink-0">
            <Button
              id={`framework.settings.keybindings.capture.${controlId}`}
              icon={{ kind: "emoji", emoji: "⌨️" }}
              text={capturing ? shellLabel("settings.keybindings.pressKeys") : shellLabel("settings.keybindings.capture")}
              data-keybinding-capture={controlId}
              onClick={() => host.setKeybindingCaptureControlId(capturing ? null : controlId)}
              onKeyDown={(event) => {
                if (!capturing) return;
                event.preventDefault();
                event.stopPropagation();
                const step = keybindingCaptureStepV1(event.nativeEvent);
                if (step.kind === "pending") return;
                if (step.kind === "chord") host.setKeybindingOverride(controlId, step.chord);
                host.setKeybindingCaptureControlId(null);
              }}
            />
            <Button id={`framework.settings.keybindings.reset.${controlId}`} variant="ghost" icon="rotate-ccw" text={shellLabel("settings.keybindings.reset")} onClick={() => host.resetKeybindingOverride(controlId)} />
          </SharedBorderRow>
        </div>
      ),
    };
  };
  const search = localizedLabelTextV1({ en: "Search shortcuts", de: "Tastenkürzel suchen" }, locale);
  return {
    sections: [
      {
        id: "framework.settings.keybindings.search",
        label: shellLabel("ui.settings.tab.keybindings"),
        defaultOpen: true,
        items: [{ id: "framework.settings.keybindings.query", label: uiDataLabel(search), control: <Input id="framework.settings.keybindings.query.input" type="search" aria-label={search} value={query} onChange={(event) => setQuery(event.target.value)} /> }],
      },
      ...shortcutOverviewV1(rows, query, locale).map((group) => ({ id: `framework.settings.keybindings.${group.topic}`, label: uiDataLabel(group.label[locale]), defaultOpen: true, items: group.rows.map(item) })),
    ],
  };
}
//#endregion SettingsPanel
//#endregion 🔖️os-chrome-panels
