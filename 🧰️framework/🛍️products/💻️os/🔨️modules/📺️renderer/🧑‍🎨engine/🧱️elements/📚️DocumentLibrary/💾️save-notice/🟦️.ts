import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";

export type DocumentNoticeV1 = Readonly<{ message: string; kind: "warning" | "error"; code: "document.open-copy" | "document.save-file" }>;
/** 💬️ Names the severity and localized text of a document recovery notice. */
export function documentNoticeV1(locale: string, word: "copyKept" | "copyFailed" | "saveFileFailed"): DocumentNoticeV1 {
  return { message: localizedLabelTextV1(schema.definitions.Words.const[word], locale), kind: word === "copyKept" ? "warning" : "error", code: word === "saveFileFailed" ? "document.save-file" : "document.open-copy" };
}

/** 💾️ Reports a failed file save; a picker returning false is a silent cancellation. */
export async function saveWithNoticeV1(locale: string, save: () => Promise<boolean>, notify: (notice: DocumentNoticeV1) => void): Promise<void> {
  try { await save(); }
  catch (error) { console.error("[os-shell] saving the document as a file failed", error); notify(documentNoticeV1(locale, "saveFileFailed")); }
}
