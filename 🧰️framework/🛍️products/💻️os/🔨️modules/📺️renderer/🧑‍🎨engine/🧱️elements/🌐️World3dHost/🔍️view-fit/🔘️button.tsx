/** 🔘️ The visible fit control of a 3D world: everything back into view. */
export const WORLD_FIT_LABELS = { en: { label: "Fit", title: "Fit everything into view (F)" }, de: { label: "Einpassen", title: "Alles ins Bild einpassen (F)" } } as const;

export function WorldFitButton({ locale, onFit }: { readonly locale: string | undefined; readonly onFit: () => void }) {
  const text = WORLD_FIT_LABELS[locale?.startsWith("de") ? "de" : "en"];
  return (
    <button type="button" data-slot="world-fit" data-glass-chip="" title={text.title} aria-label={text.title} aria-keyshortcuts="F" className="pointer-events-auto absolute right-single z-40 border px-single py-1 text-xs focus-visible:outline focus-visible:-outline-offset-2" style={{ bottom: "calc(var(--window-frame-bottom-clearance, 0px) + 9rem)" }} onClick={onFit} onPointerDown={(event) => event.stopPropagation()}>
      {text.label}
    </button>
  );
}
