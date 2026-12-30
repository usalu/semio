/** 🌐️ One button per shell language: the pressed one is the choice, choosing the other one is kept, by pointer or keyboard. */
import { createMemoryStoragePort } from "@semio-tech/framework";
import { setLocale } from "@semio-tech/framework/config/mutations";
import { cleanup, render } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createElement } from "react";
import { afterEach, expect, it } from "vitest";
import { commitUiPreferencesConfigMutation, readUiPreferences } from "../../🎚️UiPreferences/🟦️.ts";
import { ShellLanguageSwitchV1 } from "../🟦️.tsx";
import cases from "./cases.json" with { type: "json" };
import choices from "./choices.json" with { type: "json" };

afterEach(cleanup);

const names = { en: "English (EN)", de: "Deutsch (DE)" } as const;
type Language = keyof typeof names;

it.each(cases)("$locale language switch, locked=$locked", (row) => {
  const view = render(createElement(ShellLanguageSwitchV1, { locale: row.locale as Language, mobile: false, locked: row.locked, onChange: () => undefined }));
  if (row.locked) return void expect(view.queryAllByRole("button")).toEqual([]);
  expect(view.getByRole("group", { name: row.label })).toBeTruthy();
  expect((["en", "de"] as const).map((language) => [language, view.getByRole("button", { name: names[language] }).getAttribute("lang"), view.getByRole("button", { name: names[language] }).getAttribute("aria-pressed")])).toEqual([["en", "en", String(row.locale === "en")], ["de", "de", String(row.locale === "de")]]);
});

for (const gesture of ["pointer", "Enter", "Space"] as const) {
  it.each(choices)(`keeps $target chosen from $locale by ${gesture}, locked=$locked`, async (row) => {
    const user = userEvent.setup();
    const storage = createMemoryStoragePort();
    commitUiPreferencesConfigMutation(storage, setLocale(row.locale as Language));
    const chosen: string[] = [];
    const view = render(createElement(ShellLanguageSwitchV1, { locale: row.locale as Language, mobile: true, locked: row.locked, onChange: (locale: Language) => { chosen.push(locale); commitUiPreferencesConfigMutation(storage, setLocale(locale)); } }));
    const target = view.queryByRole("button", { name: names[row.target as Language] });
    if (target !== null) {
      if (gesture === "pointer") await user.click(target);
      else {
        for (let step = 0; step < 2 && document.activeElement !== target; step++) await user.tab();
        await user.keyboard(gesture === "Enter" ? "{Enter}" : " ");
      }
      await user.click(view.getByRole("button", { name: names[row.locale as Language] }));
    }
    expect(chosen).toEqual(row.expected);
    expect(readUiPreferences(storage).locale).toBe(row.expected[0] ?? row.locale);
  });
}
