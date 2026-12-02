/** 🌐️ Every string the site itself shows, in English and German; there is no default language.
 *
 * The reader's language is the stored explicit choice, else the first language of the browser's list the site speaks (a preselection the gate shows and asks to confirm), else none: then the site asks in every language at once. Catalog texts are data and arrive as `{ en, de }`; only the site's own chrome lives in the bundles.
 * Counts are written as "Label: n", so no sentence needs a plural form.
 *
 * @see ./🔠️english/🟦️.ts — the key set every language repeats
 * @see ./🔡️german/🟦️.ts — German, checked key for key against English by the compiler
 */
import { ENGLISH } from "./🔠️english/🟦️.ts";
import { GERMAN } from "./🔡️german/🟦️.ts";

/** 🔃️ The offered languages in order: English, then German. */
export const LANGUAGES = ["en", "de"] as const;
/** 🗣️ One of {@link LANGUAGES}. */
export type Language = (typeof LANGUAGES)[number];
/** 🌍️ A text in every language. */
export type Text = Readonly<Record<Language, string>>;
/** 🔑️ Every key of the site chrome. */
export type Key = keyof typeof ENGLISH;
/** 🔤️ Values that fill `{name}` placeholders of a bundle string. */
export type Params = Readonly<Record<string, string | number>>;
/** 🗣️ A translator bound to one language; an unknown key (library captions) reads as the key itself. */
export type Translate = (key: Key | (string & {}), params?: Params) => string;

/** 🏷️ Each language's own name, shown in its own language. */
export const LANGUAGE_NAMES: Readonly<Record<Language, string>> = { en: "English", de: "Deutsch" };

/** 📚️ The bundles, one per language. */
export const BUNDLES: Readonly<Record<Language, Readonly<Record<Key, string>>>> = { en: ENGLISH, de: GERMAN };

/** ❓️ Whether `value` names an offered language. */
export function isLanguage(value: unknown): value is Language {
  return typeof value === "string" && (LANGUAGES as readonly string[]).includes(value);
}

/** 🧭️ The first of the browser's BCP 47 tags (preference order) the site speaks; none when no tag matches, so nothing is assumed. */
export function preferredLanguage(languages: readonly string[]): Language | undefined {
  for (const tag of languages) {
    const primary = tag.toLowerCase().split("-")[0];
    if (isLanguage(primary)) return primary;
  }
  return undefined;
}

/** 🧭️ How the reader's language was found: `stored` is a confirmed choice, `browser` a suggestion that still needs confirming. */
export type LanguageResolution = { readonly language: Language | undefined; readonly source: "stored" | "browser" | "none" };

/** 🧭️ Stored choice first, then the browser's list as a suggestion, else none. */
export function resolveLanguage(stored: unknown, browser: readonly string[]): LanguageResolution {
  if (isLanguage(stored)) return { language: stored, source: "stored" };
  const suggested = preferredLanguage(browser);
  return suggested === undefined ? { language: undefined, source: "none" } : { language: suggested, source: "browser" };
}

/** 🗣️ The translator of a language: `{name}` placeholders are replaced from `params`. */
export function translator(language: Language): Translate {
  const bundle = BUNDLES[language] as Readonly<Record<string, string>>;
  return (key, params) => {
    const text = bundle[key];
    if (text === undefined) return key;
    return params === undefined ? text : text.replace(/\{(\w+)\}/gu, (whole, name: string) => (name in params ? String(params[name]) : whole));
  };
}

/** 🌈️ The same key in every offered language, English first, for the question no language is assumed for. */
export function inEveryLanguage(key: Key): readonly { readonly language: Language; readonly text: string }[] {
  return LANGUAGES.map((language) => ({ language, text: BUNDLES[language][key] }));
}

/** 🌍️ A catalog text in a language. */
export const localized = (text: Text, language: Language): string => text[language];

/** 📏️ A length in metres written in the reader's unit with its symbol. */
export function formatLength(metres: number, units: "m" | "ft", language: Language): string {
  const value = units === "ft" ? metres / 0.3048 : metres;
  const digits = Math.abs(value) < 10 ? 2 : 1;
  return `${new Intl.NumberFormat(language, { maximumFractionDigits: digits, minimumFractionDigits: 0 }).format(value)} ${units}`;
}
