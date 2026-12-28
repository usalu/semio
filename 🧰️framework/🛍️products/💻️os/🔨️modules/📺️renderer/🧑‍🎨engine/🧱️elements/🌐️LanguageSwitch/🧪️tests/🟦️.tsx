/** 🌐️ The language selector identifies each choice in its own language. */
import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { renderToStaticMarkup } from "react-dom/server";
import { ShellLanguageSwitchV1 } from "../🟦️.tsx";

for (const locale of ["de", "en"] as const) {
  for (const locked of [false, true]) {
    test(`language picker ${locale} locked=${locked}`, () => {
      const markup = renderToStaticMarkup(<ShellLanguageSwitchV1 locale={locale} locked={locked} onChange={() => {}} />);
      const select = JSDOM.fragment(markup).querySelector("select")!;
      expect(select.getAttribute("aria-label")).toBe(locale === "de" ? "Sprache" : "Language");
      expect(select.value).toBe(locale);
      expect(select.disabled).toBe(locked);
      expect(Array.from(select.options, option => [option.lang, option.value, option.text])).toEqual([["en", "en", "English"], ["de", "de", "Deutsch"]]);
    });
  }
}
