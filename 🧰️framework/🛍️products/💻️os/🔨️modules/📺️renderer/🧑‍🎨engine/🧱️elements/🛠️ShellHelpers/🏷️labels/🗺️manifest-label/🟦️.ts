/** 🗺️ Resolves an exact manifest terminology/locale cell or already-resolved/user-authored text. Malformed cells remain unresolved; no language is selected implicitly. */
export function resolveManifestLabel(label: unknown, terminology: string, locale: string): string {
  if (typeof label === "string") return label;
  if (!label || typeof label !== "object" || !("native" in label) || !("reuse" in label)) return "";
  if (terminology !== "native" && terminology !== "reuse") return "";
  if (locale !== "en" && locale !== "de") return "";
  const row = label[terminology];
  if (!row || typeof row !== "object" || !("en" in row) || !("de" in row)) return "";
  const value = row[locale];
  return typeof value === "string" ? value : "";
}
