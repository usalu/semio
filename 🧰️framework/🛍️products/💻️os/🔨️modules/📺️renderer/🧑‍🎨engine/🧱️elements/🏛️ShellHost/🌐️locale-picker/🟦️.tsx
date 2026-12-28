import * as React from "../../⚛️react-port/🟦️.ts";
import { SHELL_LOCALES, type ShellLocale } from "@semio-tech/framework";

import { SharedBorderRow } from "@semio-tech/ui-react";
import LANGUAGE_CHOICES from "../../🌐️LanguageSwitch/🔣️.json" with {type:"json"};

/** 🌐️ The explicit language choice shown while no lock, stored preference, host option or platform language names a supported locale: every supported language is offered in its own words, none is preselected. */
export function ShellLocalePicker(props: Readonly<{ onChoose(locale: ShellLocale): void }>): React.ReactElement {
  return (
    <main role="group" aria-labelledby="shell-locale-picker-title" data-slot="shell-locale-picker" style={{ display: "grid", placeItems: "center", height: "100%", width: "100%", overflow: "auto" }}>
      <div style={{ display: "grid", minWidth: 0, maxWidth: "100%", textAlign: "center", overflowWrap: "anywhere" }}>
        <h1 id="shell-locale-picker-title" style={{ fontSize: "1.25rem", margin: 0 }}>
          {SHELL_LOCALES.map((locale, index) => (
            <React.Fragment key={locale}>
              {index === 0 ? null : " / "}
              <span lang={locale}>{LANGUAGE_CHOICES[locale].prompt}</span>
            </React.Fragment>
          ))}
        </h1>
        <SharedBorderRow wrap className="w-full">
          {SHELL_LOCALES.map((locale) => (
            <button key={locale} data-shared-border-cell="" className="min-h-[24px] min-w-0 grow px-single pointer-coarse:min-h-[44px]" type="button" lang={locale} data-locale={locale} onClick={() => props.onChoose(locale)}>
              {LANGUAGE_CHOICES[locale].name}
            </button>
          ))}
        </SharedBorderRow>
      </div>
    </main>
  );
}
