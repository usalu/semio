/** ⌨️ The live shell-owned shortcut announcement for its reserved history body. */
import { createContext, useContext } from "../../⚛️react-port/🟦️.ts";
import { ariaKeyshortcutsText } from "@semio-tech/ui-react";
import type { UiNodeRecord } from "@semio-tech/framework";
import { effectiveChordsV1, HISTORY_VERB_CHORDS_V1 } from "../../🏛️ShellHost/⌨️window-scope/🟦️.ts";

export const HistoryShortcutSettingsContext = createContext<{ readonly controllerId: string; readonly overrides: Readonly<Record<string, string>> } | null>(null);
export const HistoryBodyScopeContext = createContext(false);

export function historyShortcutAriaV1(verb: "undo" | "redo", overrides: Readonly<Record<string, string>>, platform?: string): string | undefined {
  return ariaKeyshortcutsText(effectiveChordsV1(HISTORY_VERB_CHORDS_V1[verb], verb, overrides).join(","), platform);
}

/** 🧭️ Resolves history controls before the tree chooses a row activation target. */
export function historyActionVerbV1(record: Pick<UiNodeRecord, "component" | "bindings">, controllerId?: string | null): "undo" | "redo" | undefined {
  if (!controllerId || record.component.type !== "button") return undefined;
  const bindings = (record.bindings ?? []).filter(binding => binding.trigger === "activate");
  const action = bindings.length === 1 ? bindings[0]?.action : undefined;
  return action?.scope === controllerId && action.version === 1 && (action.name === "undo" || action.name === "redo") ? action.name : undefined;
}

export function useHistoryShortcutV1(record: UiNodeRecord): string | null | undefined {
  const settings = useContext(HistoryShortcutSettingsContext);
  const historyBody = useContext(HistoryBodyScopeContext);
  const verb = historyActionVerbV1(record, historyBody ? settings?.controllerId : undefined);
  return verb && settings ? historyShortcutAriaV1(verb, settings.overrides) ?? null : undefined;
}
