/** ⛔️ Which menu entries cannot take effect while a document is still loading: they are shown disabled with the reason, never silently ignored. */
const REASON = { en: "Document is still loading", de: "Dokument lädt noch" } as const;

/** 🚫️ The entries of a menu, with every one that would change or load into the loading document disabled and its reason said. */
export function disabledWhileLoadingV1<Entry extends Readonly<{ id: string }>>(entries: readonly Entry[], loading: boolean, changes: (entry: Entry) => boolean, locale: "en" | "de"): readonly (Entry & Readonly<{ disabled?: boolean; reason?: string }>)[] {
  return loading ? entries.map((entry) => (changes(entry) ? { ...entry, disabled: true, reason: REASON[locale] } : entry)) : entries;
}
