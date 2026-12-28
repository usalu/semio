/** 🧊️ Whether this build is the self-contained static website: no hub, no local server, documents kept in the browser. */
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
export function staticSiteV1(): boolean {
  try {
    return (import.meta as unknown as { readonly env?: Readonly<Record<string, string | undefined>> }).env?.VITE_SEMIO_STATIC_SITE === "1";
  } catch {
    return false;
  }
}

/** 🗣️ What the sync tab of the static website says instead of offering hub, folder and file targets. */
export function staticSiteSyncNoticeV1(locale: string): string {
  return localizedLabelTextV1({ en: "This website keeps documents only in this browser and cannot share them. Use “Export Document” to keep a copy as a file.", de: "Diese Website speichert Dokumente nur in diesem Browser und kann sie nicht teilen. Mit „Dokument exportieren“ sicherst du eine Kopie als Datei." }, locale);
}
