import type { UiNodeRecord } from "@semio-tech/framework";
import { ariaKeyshortcutsText } from "@semio-tech/ui-react";
import { createContext, useContext } from "../../⚛️react-port/🟦️.ts";
import { effectiveChordsV1, HISTORY_VERB_CHORDS_V1 } from "../../🏛️ShellHost/⌨️window-scope/🟦️.ts";

type HistorySettings = Readonly<{ controllerId: string; overrides: Readonly<Record<string, string>> }>;

export const HistoryBodyScopeContext = createContext(false);
export const HistoryShortcutSettingsContext = createContext<HistorySettings | null>(null);

/** 🧭 Resolves history controls before the tree chooses a row activation target. */
export function historyActionVerbV1(record: Pick<UiNodeRecord, "bindings">, controllerId?: string | null) {
  const action = record.bindings?.find(binding => binding.trigger === "activate")?.action;
  return controllerId && action?.scope === controllerId && (action.name === "undo" || action.name === "redo") ? action.name : undefined;
}

/** ⏪️ A cleared chord suppresses the authored label. Unrelated controls keep their own shortcuts. */
export function useHistoryShortcutV1(record: Pick<UiNodeRecord, "bindings">): string | null | undefined {
  const panel = useContext(HistoryBodyScopeContext);
  const settings = useContext(HistoryShortcutSettingsContext);
  if (!panel || !settings) return undefined;
  const verb = historyActionVerbV1(record, settings.controllerId);
  if (!verb) return undefined;
  const keys = effectiveChordsV1(HISTORY_VERB_CHORDS_V1[verb], verb, settings.overrides);
  return ariaKeyshortcutsText(keys.join(",")) ?? null;
}
