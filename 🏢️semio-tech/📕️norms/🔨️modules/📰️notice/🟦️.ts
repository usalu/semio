/** 📰️ What the landing page says besides the norms: the notice that the checks are under development, and the imprint and privacy
 * links the person who publishes the site writes into its `site.json`. @see ../../🧬️schema/🔣️.json */
import type { ShellLocale } from "@semio-tech/framework";

export const NORMS_NOTICE: Readonly<Record<ShellLocale, string>> = {
  en: "These checks are under development. Some values have not been verified against the standard. They do not replace the printed standard or the review by a qualified engineer.",
  de: "Die Nachweise sind in Entwicklung. Einige Werte sind nicht gegen die Norm geprüft. Sie ersetzen weder die gedruckte Norm noch die Prüfung durch eine Fachplanerin oder einen Fachplaner.",
};

export const NORMS_LEGAL_TITLES = {
  imprint: { en: "Legal notice", de: "Impressum" },
  privacy: { en: "Privacy", de: "Datenschutz" },
} as const;

export const NORMS_SITE_CONFIGURATION_FILE = "site.json";

export type NormsLegalLink = Readonly<{ id: keyof typeof NORMS_LEGAL_TITLES; title: string }> & (Readonly<{ address: string }> | Readonly<{ text: string; lang: ShellLocale }>);

const ADDRESS = /^(?:https?:\/\/|mailto:|\.{0,2}\/)/iu;

const filled = (value: unknown): string => (typeof value === "string" ? value.trim() : "");

/** 🔗️ The links a configuration asks for: an address, else the text in the active language, else the text in the other one. */
export function normsLegalLinks(configuration: unknown, locale: ShellLocale): readonly NormsLegalLink[] {
  return (Object.keys(NORMS_LEGAL_TITLES) as (keyof typeof NORMS_LEGAL_TITLES)[]).flatMap((id): NormsLegalLink[] => {
    const entry = (configuration as Record<string, { address?: unknown; text?: Record<string, unknown> } | undefined> | null)?.[id];
    const title = NORMS_LEGAL_TITLES[id][locale], address = filled(entry?.address);
    if (ADDRESS.test(address)) return [{ id, title, address }];
    const lang = ([locale, locale === "en" ? "de" : "en"] as const).find((language) => filled(entry?.text?.[language]) !== "");
    return lang ? [{ id, title, text: filled(entry?.text?.[lang]), lang }] : [];
  });
}
