/** 🪪️ The picker's name follows the one name the shell shows, through renames by any way, their undoing, a reload and a language change. */
// @vitest-environment jsdom
import { cleanup, render } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import * as React from "react";
import { afterEach, describe, expect, it } from "vitest";
import { createShellScope, ShellScopeProvider, UiI18nProvider } from "@semio-tech/ui-react";
import { createMemoryStoragePort } from "@semio-tech/framework";
import { ShownDocumentContextV1, ShownDocumentPickerV1 } from "../🟦️.tsx";
import law from "./🔣️.json" with { type: "json" };

function Shell({ name, locale, scope }: { name: string; locale: "en" | "de"; scope: ReturnType<typeof createShellScope> }) {
  const [example, setExample] = React.useState(() => scope.storage.get("shown") ?? "");
  return (
    <ShellScopeProvider scope={scope}>
      <UiI18nProvider instance={scope.i18n}>
        <ShownDocumentContextV1.Provider value={{ name, program: "block.editor", locale }}>
          <ShownDocumentPickerV1 id="picker" value={example} options={[{ id: "flowers", label: "Flowers", icon: "file" }]} includeNoExample={false} onValueChange={(next) => { scope.storage.set("shown", next); setExample(next); }} />
        </ShownDocumentContextV1.Provider>
      </UiI18nProvider>
    </ShellScopeProvider>
  );
}

afterEach(cleanup);

describe("the picker's name of the document on screen", () => {
  for (const story of law.stories) {
    it(story.name, async () => {
      const storage = createMemoryStoragePort(), user = userEvent.setup();
      let locale = story.locale as "en" | "de", name = "", scope = createShellScope({ storage, initialLocale: locale });
      let view = render(<Shell name={name} locale={locale} scope={scope} />);
      for (const step of story.steps as readonly Readonly<{ name?: string; locale?: string; choose?: string; reload?: boolean; shown: string }>[]) {
        name = step.name ?? name;
        if (step.reload || step.locale) {
          view.unmount();
          locale = (step.locale ?? locale) as "en" | "de";
          scope = createShellScope({ storage, initialLocale: locale });
          view = render(<Shell name={name} locale={locale} scope={scope} />);
        } else view.rerender(<Shell name={name} locale={locale} scope={scope} />);
        if (step.choose) {
          await user.click(view.getByRole("combobox"));
          await user.click(view.getByRole("option", { name: step.choose }));
        }
        expect(view.getByRole("combobox").textContent?.trim(), JSON.stringify(step)).toBe(step.shown);
      }
    });
  }
});

describe("the picker over the browser library", () => {
  for (const row of law.library) {
    it(row.name, () => {
      const storage = createMemoryStoragePort(), scope = createShellScope({ storage, initialLocale: "en" });
      const view = render(
        <ShellScopeProvider scope={scope}>
          <UiI18nProvider instance={scope.i18n}>
            <ShownDocumentContextV1.Provider value={{ name: row.document, program: "block.editor", locale: "en", origin: row.origin }}>
              <ShownDocumentPickerV1 id="picker" value="flowers" options={[{ id: "flowers", label: "Flowers", icon: "file" }]} includeNoExample={false} onValueChange={() => {}} />
            </ShownDocumentContextV1.Provider>
          </UiI18nProvider>
        </ShellScopeProvider>,
      );
      expect(view.getByRole("combobox").textContent?.trim()).toBe(row.shown);
    });
  }
});
