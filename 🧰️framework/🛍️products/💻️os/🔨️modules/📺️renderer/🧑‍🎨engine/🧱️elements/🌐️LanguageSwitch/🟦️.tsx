import type { ReactElement } from "react";
import type { UiLocale } from "@semio-tech/ui-react";
import LANGUAGE_CHOICES from "./🔣️.json" with { type: "json" };

/** 🗣️ The shell languages, each named in its own language. */
export const SHELL_LANGUAGES_V1 = (["en", "de"] as const).map((locale) => ({ locale, short: locale.toUpperCase(), name: LANGUAGE_CHOICES[locale].name }));

/** 🌐️ An explicit, keyboard-accessible language preference switch. */
export function ShellLanguageSwitchV1({ locale, mobile, locked, onChange }: { readonly locale: UiLocale; readonly mobile: boolean; readonly locked: boolean; readonly onChange: (locale: "de" | "en") => void }): ReactElement | null {
  if (locked || (locale !== "de" && locale !== "en")) return null;
  return (
    <div role="group" aria-label={LANGUAGE_CHOICES[locale].label} data-slot="language-switch" className="flex h-full shrink-0 items-center">
      {SHELL_LANGUAGES_V1.map((language) => (
        <button key={language.locale} type="button" lang={language.locale} aria-label={`${language.name} (${language.short})`} title={language.name} aria-pressed={locale === language.locale} style={mobile ? { minInlineSize: "2.75rem" } : undefined} onClick={() => locale !== language.locale && onChange(language.locale)} className={`h-full px-single text-xs text-muted-foreground focus-visible:outline focus-visible:outline-2 aria-pressed:font-semibold aria-pressed:text-foreground${locale === language.locale ? " max-[360px]:hidden" : ""}`}>
          {language.short}
        </button>
      ))}
    </div>
  );
}
