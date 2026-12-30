/** 📰️ The landing page footer: the notice in one paragraph, then the configured imprint and privacy links. */
import { SharedBorderRow } from "@semio-tech/ui-react";
import { useUiEffect as useEffect, useUiState as useState } from "@semio-tech/ui-react/runtime";
import type { ShellLocale } from "@semio-tech/framework";
import { NORMS_NOTICE, NORMS_SITE_CONFIGURATION_FILE, normsLegalLinks, type NormsLegalLink } from "./🟦️.ts";

const CLOSE = { en: "Close", de: "Schließen" } as const;

const FILES = [
  { file: "licences.txt", title: { en: "Licences", de: "Lizenzen" } },
  { file: "LICENSE.txt", title: { en: "Project licence (AGPL)", de: "Projektlizenz (AGPL)" } },
] as const;

const cell = "min-h-6 max-w-full flex-auto px-single py-1 underline [overflow-wrap:anywhere] pointer-coarse:min-h-11";
type LegalText = Extract<NormsLegalLink, { text: string }>;

export function NormsFooter({ locale }: { readonly locale: ShellLocale }) {
  const [active, setActive] = useState<LegalText | null>(null);
  const [dialog, setDialog] = useState<HTMLDialogElement | null>(null);
  useEffect(() => { if (active && dialog && !dialog.open) dialog.showModal(); }, [active, dialog]);
  const [configuration, setConfiguration] = useState<unknown>(null);
  useEffect(() => {
    const controller = new AbortController();
    fetch(new URL(NORMS_SITE_CONFIGURATION_FILE, new URL(import.meta.env.BASE_URL, window.location.origin)), { cache: "no-cache", signal: controller.signal })
      .then((response) => (response.ok ? response.json() : null))
      .then(setConfiguration)
      .catch(() => {});
    return () => controller.abort();
  }, []);
  return (
    <div className="bg-background text-center text-xs leading-snug text-foreground">
      <SharedBorderRow orientation="vertical" edges={["top"]}>
        <p data-shared-border-cell="" className="px-single py-single">{NORMS_NOTICE[locale]}</p>
        <SharedBorderRow as="nav" data-slot="legal-links" wrap framed={false}>
          {FILES.map(({ file, title }) => <a data-shared-border-cell="" key={file} className={cell} href={`${import.meta.env.BASE_URL}${file}`} target="_blank" rel="noreferrer">{title[locale]}</a>)}
          {normsLegalLinks(configuration, locale).map(link => "address" in link
            ? <a key={link.id} data-shared-border-cell="" className={cell} href={link.address} target="_blank" rel="noreferrer">{link.title}</a>
            : <button key={link.id} data-shared-border-cell="" type="button" className={cell} onClick={() => setActive(link)}>{link.title}</button>)}
        </SharedBorderRow>
      </SharedBorderRow>
      <dialog ref={setDialog} onClose={() => setActive(null)} aria-label={active?.title} className="m-auto max-h-[80dvh] w-[min(90vw,36rem)] overflow-hidden border-0 bg-background p-0 text-left text-sm text-foreground">
        {active && <SharedBorderRow orientation="vertical" className="max-h-[80dvh]">
          <p data-shared-border-cell="" tabIndex={0} lang={active.lang} className="min-h-0 overflow-y-auto overscroll-contain whitespace-pre-wrap px-double py-single [overflow-wrap:anywhere]">{active.text}</p>
          <form data-shared-border-cell="" method="dialog" className="shrink-0"><button type="submit" className="w-full px-double py-single">{CLOSE[locale]}</button></form>
        </SharedBorderRow>}
      </dialog>
    </div>
  );
}
