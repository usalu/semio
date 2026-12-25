/** 🚫️ The shell's words for the refusal of a composed document's publication (`plugin.publication.refused`). */

import notices from "./🔣️.json";

/** 🔎️ The notice of `code`, or `undefined` when the code is not a publication refusal. */
export function publicationRefusalNoticeV1(code: string | undefined): Readonly<{ en: string; de: string }> | undefined {
  return code !== undefined && Object.hasOwn(notices, code) ? (notices as Readonly<Record<string, Readonly<{ en: string; de: string }>>>)[code] : undefined;
}
