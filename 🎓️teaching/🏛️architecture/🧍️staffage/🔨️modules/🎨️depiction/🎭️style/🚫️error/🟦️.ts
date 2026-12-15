/** 🚫️ The refusals of the style dimension, one class with a stable code and its reason in both languages. Dependency-free so evaluation and depiction share it.
 *
 * `style-analytic-view` (thermal, forces and moments are measured views and always the realistic asset), 
 * `style-unavailable` (the style has no representation whose valid range holds the scale: never substituted), `style-symbol` (a symbol is not a rendition), `style-mismatch` (the state was evaluated
 * with another style than the options ask for), `style-swatch-unknown` (a shape names a swatch the style does not have) and `style-pens-missing` (the style has no pens for the denominator).
 *
 * @see ../../../🗂️catalog/🎭️styles/🟦️.ts — the validator codes this extends
 * @see ../../../../📐️style-contract.md
 */
import type { StyleId, Text } from "../../../../🧬️schema/🟦️.ts";

/** 🔖️ The codes of {@link StyleError}. */
export const STYLE_ERROR_CODES = ["style-analytic-view", "style-unavailable", "style-symbol", "style-mismatch", "style-swatch-unknown", "style-pens-missing"] as const;

/** 📤️ One of {@link STYLE_ERROR_CODES}. */
export type StyleErrorCode = (typeof STYLE_ERROR_CODES)[number];

const REASONS: Readonly<Record<StyleErrorCode, (style: string, detail: string) => Text>> = {
  "style-analytic-view": (style, view) => ({ en: `The view "${view}" is a measured view and always shows the realistic asset; the style "${style}" is not offered for it.`, de: `Die Ansicht "${view}" ist eine Messansicht und zeigt immer das realistische Asset; der Stil "${style}" wird dafür nicht angeboten.` }),
  "style-unavailable": (style, detail) => ({ en: `The style "${style}" has no representation for ${detail}; it is never substituted.`, de: `Der Stil "${style}" hat keine Darstellung für ${detail}; er wird nie ersetzt.` }),
  "style-symbol": (style) => ({ en: `A symbol is not drawn in the style "${style}"; symbols are realistic.`, de: `Ein Symbol wird nicht im Stil "${style}" gezeichnet; Symbole sind realistisch.` }),
  "style-mismatch": (style, detail) => ({ en: `The options ask for the style "${style}" but the state was evaluated with ${detail}; evaluate(asset, query, selector, styling) with the matching style first.`, de: `Die Optionen verlangen den Stil "${style}", der Zustand wurde aber mit ${detail} ausgewertet; zuerst evaluate(asset, query, selector, styling) mit dem passenden Stil aufrufen.` }),
  "style-swatch-unknown": (style, detail) => ({ en: `The style "${style}" has no swatch ${detail}.`, de: `Der Stil "${style}" hat keine Farbfläche ${detail}.` }),
  "style-pens-missing": (style, detail) => ({ en: `The style "${style}" has no pens for ${detail}.`, de: `Der Stil "${style}" hat keine Stifte für ${detail}.` }),
};

/** 🚫️ Thrown by evaluation and depiction for a style that cannot be drawn as asked; `reason` carries both languages, `code` is stable. */
export class StyleError extends Error {
  readonly reason: Text;

  readonly code: StyleErrorCode;readonly style: StyleId;
  constructor(code: StyleErrorCode, style: StyleId, detail = "") {
    const reason = REASONS[code](style, detail);
    super(`${code}: ${reason.en}\n${reason.de}`);
    this.code = code;
    this.style = style;
    this.name = "StyleError";
    this.reason = reason;
  }
}
