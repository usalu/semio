export type LocaleObservation = Readonly<{
  platform: readonly string[]; picker: boolean; buttons: readonly Readonly<{ id: string; name: string; selected: boolean }>[];
  storedBefore: string | null; graphBefore: boolean; chosen: "en" | "de";
  after: Readonly<{ lang: string; stored: string | null; graph: boolean; picker: boolean }>;
  reload: Readonly<{ lang: string; stored: string | null; graph: boolean; picker: boolean }>;
  errors: readonly string[]; requests: readonly string[];
}>;

/** 🌐️ Judges observed candidate facts; no observation is synthesized by this function. */
export function unsupportedLocaleVerdict(o: LocaleObservation): boolean {
  const options = new Map(o.buttons.map(button => [button.id, button]));
  return o.platform.length === 1 && o.platform[0] === "fr-FR" && o.picker && !o.graphBefore && o.storedBefore === null
    && o.buttons.length === 2 && options.get("en")?.name === "English" && options.get("de")?.name === "Deutsch"
    && o.buttons.every(button => !button.selected)
    && [o.after, o.reload].every(state => state.lang === o.chosen && state.stored === o.chosen && state.graph && !state.picker)
    && o.errors.length === 0 && o.requests.length === 0;
}
