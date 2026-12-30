/** 🌐️ The language selector identifies each choice in its own language. */
import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { renderToStaticMarkup } from "react-dom/server";
import { ShellLanguageSwitchV1 } from "../🟦️.tsx";

for (const locale of ["en", "de"] as const) {
  for (const mobile of [false, true]) {
    test(`language picker ${locale} mobile=${mobile}`, () => {
      const markup = renderToStaticMarkup(<ShellLanguageSwitchV1 locale={locale} mobile={mobile} locked={false} onChange={() => {}} />);
      const group = JSDOM.fragment(markup).querySelector('[role="group"]')!;
      expect(group.getAttribute("aria-label")).toBe(locale === "de" ? "Sprache" : "Language");
      const choices = Array.from(group.querySelectorAll("button"), button => ({
        language: button.lang,
        label: button.getAttribute("aria-label"),
        pressed: button.getAttribute("aria-pressed"),
        minimum: button.style.minInlineSize,
      }));
      expect(choices).toEqual([
        { language: "en", label: "English (EN)", pressed: String(locale === "en"), minimum: mobile ? "2.75rem" : "" },
        { language: "de", label: "Deutsch (DE)", pressed: String(locale === "de"), minimum: mobile ? "2.75rem" : "" },
      ]);
    });
  }
}

test("a locked preference has no language controls", () => {
  const markup = renderToStaticMarkup(<ShellLanguageSwitchV1 locale="en" mobile={true} locked={true} onChange={() => {}} />);
  expect(JSDOM.fragment(markup).querySelector("button")).toBeNull();
});
