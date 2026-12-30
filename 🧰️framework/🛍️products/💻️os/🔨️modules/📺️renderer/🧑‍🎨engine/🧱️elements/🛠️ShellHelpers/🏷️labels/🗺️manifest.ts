import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";

/** 🗺️ Resolves a manifest terminology cell in the locale's language, or already-resolved/user-authored text. A language the cell has no text in reads every language; malformed cells remain unresolved. */
export function resolveManifestLabel(label: unknown, terminology: string, locale: string): string {
  if (typeof label === "string") return label;
  if (!label || typeof label !== "object" || !("native" in label) || !("reuse" in label)) return "";
  if (terminology !== "native" && terminology !== "reuse") return "";
  const row = label[terminology];
  if (!row || typeof row !== "object" || !("en" in row) || !("de" in row) || typeof row.en !== "string" || typeof row.de !== "string") return "";
  return localizedLabelTextV1({ en: row.en, de: row.de }, locale);
}
