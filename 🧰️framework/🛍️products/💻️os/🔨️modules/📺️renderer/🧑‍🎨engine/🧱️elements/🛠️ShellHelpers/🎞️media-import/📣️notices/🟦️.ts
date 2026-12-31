/** 📣️ What a video import tells the person, in every shell language.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | media-import}.
 */

import { localizedLabelTextV1 } from "../../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";

/** 📣️ One notice about one picked video. */
export type MediaImportNoticeV1 =
  | { readonly code: "frames-spread"; readonly file: string; readonly kept: number; readonly eligible: number; readonly seconds: number }
  | { readonly code: "codec-unsupported"; readonly file: string; readonly codec: string }
  | { readonly code: "unreadable"; readonly file: string }
  | { readonly code: "interrupted"; readonly file: string };

/** 🌐️ Notice templates per language; `{name}` marks a value. */
export const MEDIA_IMPORT_NOTICE_LABELS_V1: Readonly<Record<MediaImportNoticeV1["code"], { readonly en: string; readonly de: string }>> = {
  "frames-spread": {
    en: "“{file}”: {kept} frames are spread over the whole {seconds} s video (the frame limit is reached, {eligible} would fit the sampling step).",
    de: "„{file}“: {kept} Einzelbilder werden über das gesamte Video von {seconds} s verteilt (Bildlimit erreicht, die Abtastschrittweite ergäbe {eligible}).",
  },
  "codec-unsupported": {
    en: "“{file}” was not imported: this browser cannot decode its video codec ({codec}). Export it as H.264 (iPhone: Settings, Camera, Formats, Most Compatible) and try again.",
    de: "„{file}“ wurde nicht importiert: Dieser Browser kann den Videocodec ({codec}) nicht dekodieren. Exportiere das Video als H.264 (iPhone: Einstellungen, Kamera, Formate, Maximale Kompatibilität) und versuche es erneut.",
  },
  unreadable: {
    en: "“{file}” was not imported: it could not be read as a video.",
    de: "„{file}“ wurde nicht importiert: Die Datei konnte nicht als Video gelesen werden.",
  },
  interrupted: {
    en: "The import of “{file}” stopped with an error. Check the imported frames before trying again.",
    de: "Der Import von „{file}“ wurde mit einem Fehler abgebrochen. Prüfe die importierten Einzelbilder, bevor du es erneut versuchst.",
  },
};

/** 📣️ The notice in `locale`. */
export function mediaImportNoticeTextV1(notice: MediaImportNoticeV1, locale: string): string {
  const values = notice as unknown as Readonly<Record<string, string | number>>;
  return localizedLabelTextV1(MEDIA_IMPORT_NOTICE_LABELS_V1[notice.code], locale).replace(/\{(\w+)\}/g, (_, key: string) => String(values[key] ?? ""));
}

/** 🚨️ How loud a notice is. */
export function mediaImportNoticeSeverityV1(notice: MediaImportNoticeV1): "info" | "error" {
  return notice.code === "frames-spread" ? "info" : "error";
}
