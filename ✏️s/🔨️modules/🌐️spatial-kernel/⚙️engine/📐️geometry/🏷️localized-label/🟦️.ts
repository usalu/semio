/** 🏷️ The localized text of model-definition assets: every terminology row names every language, there is no default language. Twin of Rust `LocalizedLabel` (`🧰️framework/🔨️modules/🖱️ui/🌐️locale/🏷️label/🦀️.rs`). */

/** 🌐️ The languages every shipped label carries. */
export const LABEL_LOCALES = ["en", "de"] as const;
export type LabelLocale = (typeof LABEL_LOCALES)[number];

/** 🗣️ The terminologies every shipped label carries. */
export const LABEL_TERMINOLOGIES = ["native", "reuse"] as const;
export type LabelTerminology = (typeof LABEL_TERMINOLOGIES)[number];

/** 🗺️ One text in every terminology and language. */
export type LocalizedLabel = Readonly<Record<LabelTerminology, Readonly<Record<LabelLocale, string>>>>;

const isRecord = (value: unknown): value is Readonly<Record<string, unknown>> => typeof value === "object" && value !== null && !Array.isArray(value);

/** 🧾️ Admits exactly one complete, non-blank label matrix; anything else, a plain string included, is `null`. */
export function parseLocalizedLabel(raw: unknown): LocalizedLabel | null {
  if (!isRecord(raw) || Object.keys(raw).length !== LABEL_TERMINOLOGIES.length) return null;
  const rows: Partial<Record<LabelTerminology, Record<LabelLocale, string>>> = {};
  for (const terminology of LABEL_TERMINOLOGIES) {
    const row = raw[terminology];
    if (!isRecord(row) || Object.keys(row).length !== LABEL_LOCALES.length) return null;
    const cells: Partial<Record<LabelLocale, string>> = {};
    for (const locale of LABEL_LOCALES) {
      const text = row[locale];
      if (typeof text !== "string" || text.trim().length === 0) return null;
      cells[locale] = text;
    }
    rows[terminology] = cells as Record<LabelLocale, string>;
  }
  return rows as LocalizedLabel;
}

/** 🏷️ The text of a label for the viewer's terminology and language. */
export function resolveLocalizedLabel(label: LocalizedLabel, terminology: LabelTerminology, locale: LabelLocale): string {
  return label[terminology][locale];
}

/** 🗣️ Authored copy in both languages, identical in every terminology; the TypeScript counterpart of Rust `LocalizedLabel::native`. */
export function localizedLabel(en: string, de: string): LocalizedLabel {
  const row = { en, de };
  return { native: row, reuse: row };
}

/** 📣️ Locale-invariant runtime data (an id, a file name) broadcast to every cell; never authored copy. */
export function dataLabel(text: string): LocalizedLabel {
  const row = { en: text, de: text };
  return { native: row, reuse: row };
}

/** 🪪️ The language-independent name an asset id is derived from (the native English wording); never rendered. */
export function localizedLabelAssetName(label: LocalizedLabel): string {
  return label.native.en;
}
