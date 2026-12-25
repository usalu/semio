/** 🪧️ The lasting notice of documents that are not being saved: why, and the ways out. @see ../🧪️tests/🟦️.tsx */
import { useSyncExternalStore, type ReactElement } from "../../../⚛️react-port/🟦️.ts";
import { Button } from "@semio-tech/ui-react";
import { localizedLabelTextV1 } from "../../📣️replay-refusal/🟦️.ts";
import { NoticeCell, NoticeStack } from "../../🧱️notice-bands/🟦️.tsx";
import { unloadedDocumentsV1, type UnloadedDocumentsV1 } from "../🟦️.ts";

const LABELS_V1 = {
  failed: {
    en: "“{name}” is not being saved: its stored document could not be loaded, and nothing stored was changed. Save a copy of what you see, then load it again (loading replaces what you see).",
    de: "„{name}“ wird nicht gespeichert: Das gespeicherte Dokument konnte nicht geladen werden, und nichts Gespeichertes wurde geändert. Speichere eine Kopie des Angezeigten und lade es dann erneut (das Laden ersetzt das Angezeigte).",
  },
  cancelled: {
    en: "“{name}” is not being saved: loading its stored document did not finish, and nothing stored was changed. Save a copy of what you see, then load it again (loading replaces what you see).",
    de: "„{name}“ wird nicht gespeichert: Das Laden des gespeicherten Dokuments wurde nicht abgeschlossen, und nichts Gespeichertes wurde geändert. Speichere eine Kopie des Angezeigten und lade es dann erneut (das Laden ersetzt das Angezeigte).",
  },
  keepHint: {
    en: "Or keep the stored file and go on here: it stays unchanged under another name, and what you see is saved.",
    de: "Oder behalte die gespeicherte Datei und arbeite hier weiter: Sie bleibt unverändert unter anderem Namen, und das Angezeigte wird gespeichert.",
  },
  keeping: { en: "“{name}”: keeping the stored file…", de: "„{name}“: Die gespeicherte Datei wird beiseitegelegt …" },
  keepFailed: {
    en: "“{name}”: the stored file could not be kept under another name. It is as it was, and nothing was saved over it.",
    de: "„{name}“: Die gespeicherte Datei konnte nicht unter anderem Namen behalten werden. Sie ist unverändert, und nichts wurde darüber gespeichert.",
  },
  kept: {
    en: "“{name}” is being saved again. The stored file that did not load is kept unchanged as “{kept}”.",
    de: "„{name}“ wird wieder gespeichert. Die gespeicherte Datei, die sich nicht laden ließ, ist unverändert als „{kept}“ erhalten.",
  },
  unattached: {
    en: "“{name}”: the stored file is kept unchanged as “{kept}”, but saving has not started. Load again to go on.",
    de: "„{name}“: Die gespeicherte Datei ist unverändert als „{kept}“ erhalten, aber das Speichern hat nicht begonnen. Lade erneut, um weiterzuarbeiten.",
  },
  keep: { en: "Keep the stored file and go on here", de: "Gespeicherte Datei behalten und hier weiterarbeiten" },
  downloadKept: { en: "Download the kept file", de: "Behaltene Datei herunterladen" },
  copy: { en: "Save a copy of what you see", de: "Angezeigtes als Kopie speichern" },
  reload: { en: "Load again", de: "Erneut laden" },
  dismiss: { en: "Hide notice", de: "Hinweis ausblenden" },
} as const;

export function UnloadedDocumentsNotice({ locale, documents = unloadedDocumentsV1 }: Readonly<{ locale: string; documents?: UnloadedDocumentsV1 }>): ReactElement | null {
  const rows = useSyncExternalStore(documents.subscribe, documents.rows, documents.rows).filter((row) => !row.dismissed);
  if (rows.length === 0) return null;
  const text = (label: keyof typeof LABELS_V1): string => localizedLabelTextV1(LABELS_V1[label], locale);
  return (
    <NoticeStack role="alert" data-semio-unloaded-documents={rows.length} className="bottom-double left-1/2 z-[60] max-w-[90vw] -translate-x-1/2">
      {rows.map((row) => {
        const state = row.keeping ? "keeping" : row.kept ? (row.reload ? "unattached" : "kept") : row.keepFailed ? "keepFailed" : row.cancelled ? "cancelled" : "failed";
        const hinted = row.keep && (state === "failed" || state === "cancelled");
        return (
          <NoticeCell key={`${row.documentId}\n${row.folders.join("\n")}`}>
            <span data-semio-unloaded-state={state} data-semio-unloaded-kept={row.kept?.name}>
              {[text(state), ...(hinted ? [text("keepHint")] : [])].join(" ").replaceAll("{name}", row.name).replaceAll("{kept}", row.kept?.name ?? "")}
            </span>
            {row.keep ? (
              <Button icon="save" type="button" variant="outline" data-semio-unloaded-action="keep" disabled={row.keeping} aria-busy={row.keeping} onClick={row.keep}>
                {text("keep")}
              </Button>
            ) : null}
            {row.kept ? (
              <Button icon="download" type="button" variant="outline" data-semio-unloaded-action="download-kept" onClick={row.kept.download}>
                {text("downloadKept")}
              </Button>
            ) : null}
            {row.copy ? (
              <Button icon="download" type="button" variant="outline" data-semio-unloaded-action="copy" onClick={row.copy}>
                {text("copy")}
              </Button>
            ) : null}
            {row.reload ? (
              <Button icon="rotate-cw" type="button" variant="outline" data-semio-unloaded-action="reload" disabled={row.keeping} onClick={row.reload}>
                {text("reload")}
              </Button>
            ) : null}
            <Button icon="x" type="button" variant="outline" data-semio-unloaded-action="dismiss" onClick={() => documents.dismiss(row)}>
              {text("dismiss")}
            </Button>
          </NoticeCell>
        );
      })}
    </NoticeStack>
  );
}
