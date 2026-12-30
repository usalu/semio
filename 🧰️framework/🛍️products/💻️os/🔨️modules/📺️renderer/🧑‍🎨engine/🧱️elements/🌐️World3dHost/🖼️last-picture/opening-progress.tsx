import { SharedBorderRow } from "@semio-tech/ui-react";
import type { ReactNode } from "../../⚛️react-port/🟦️.ts";
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";

export const LAST_PICTURE_TEXT_V1 = {
  opening: { en: "Opening…", de: "Wird geöffnet…" },
  view: { en: "This is your last saved view, read only. You can orbit, pan and zoom.", de: "Das ist Ihre zuletzt gespeicherte Ansicht, nur zum Ansehen. Drehen, Verschieben und Zoomen sind möglich." },
  notYet: { en: "The document is still opening. Objects, tools and commands work in a moment.", de: "Das Dokument wird noch geöffnet. Objekte, Werkzeuge und Befehle gehen gleich." },
  region: { en: "Last saved view while the document opens", de: "Zuletzt gespeicherte Ansicht, während das Dokument geöffnet wird" },
  progress: { en: "Reading the document", de: "Dokument wird gelesen" },
  rebuilding: { en: "Almost every record is read. Rebuilding the model.", de: "Fast alle Datensätze sind gelesen. Das Modell wird neu aufgebaut." },
  seconds: { en: "{seconds} s", de: "{seconds} s" },
} as const satisfies Readonly<Record<string, Readonly<Record<"en" | "de", string>>>>;

/** 📖️ The loading strip can scroll independently of the read-only camera underneath. */
export function OpeningProgress({ locale, percent, seconds, rebuilding, notice, children }: Readonly<{
  locale: string;
  percent: number | null;
  seconds: number | null;
  rebuilding: boolean;
  notice: boolean;
  children?: ReactNode;
}>) {
  const text = (label: Readonly<Record<string, string>>) => localizedLabelTextV1(label, locale);
  return (
    <div data-opening-progress="" className="pointer-events-auto absolute inset-x-0 top-0 z-50 mx-auto flex max-h-[60%] w-full max-w-md flex-col bg-background text-center text-sm">
      <SharedBorderRow orientation="vertical" scrollable aria-label={text(LAST_PICTURE_TEXT_V1.progress)} role="region">
        <p data-shared-border-cell="" className="m-0 px-double py-single font-medium">
          <span role="status" aria-live="polite">{text(LAST_PICTURE_TEXT_V1.opening)}</span>
          {percent === null ? null : <span aria-hidden="true">{` ${percent} %`}</span>}
          {seconds === null ? null : <span aria-hidden="true" data-semio-last-picture-seconds="">{` · ${text(LAST_PICTURE_TEXT_V1.seconds).replace("{seconds}", String(seconds))}`}</span>}
        </p>
        {percent === null ? <progress data-shared-border-cell="" className="w-full" aria-label={text(LAST_PICTURE_TEXT_V1.progress)} /> : <progress data-shared-border-cell="" className="w-full" aria-label={text(LAST_PICTURE_TEXT_V1.progress)} value={percent} max={100} />}
        {rebuilding ? <p data-shared-border-cell="" className="m-0 px-double py-single" aria-live="polite">{text(LAST_PICTURE_TEXT_V1.rebuilding)}</p> : null}
        <p data-shared-border-cell="" className="m-0 px-double py-single text-muted-foreground">{text(LAST_PICTURE_TEXT_V1.view)}</p>
        <p data-shared-border-cell="" role="status" aria-live="polite" data-semio-last-picture-notice="" className={!notice ? "sr-only" : "m-0 px-double py-single font-medium"}>{!notice ? "" : text(LAST_PICTURE_TEXT_V1.notYet)}</p>
        {children}
      </SharedBorderRow>
    </div>
  );
}
