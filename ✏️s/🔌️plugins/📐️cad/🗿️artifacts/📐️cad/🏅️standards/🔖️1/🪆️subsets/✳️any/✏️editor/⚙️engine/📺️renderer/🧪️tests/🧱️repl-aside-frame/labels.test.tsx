import { createShellI18nInstance, UiI18nProvider } from "@semio-tech/ui-react";
import { cleanup, render } from "@semio-tech/ui-react/test";
import { afterEach, expect, it } from "vitest";
import { useCadReplLabels } from "../../🗣️labels/🟦️.ts";
import cases from "./suggestions.json" with { type: "json" };

afterEach(cleanup);

function SearchLabels() {
  const { action, actionActive, suggestions, noMatches } = useCadReplLabels();
  return <output>{JSON.stringify([action, actionActive, suggestions, noMatches])}</output>;
}

for (const locale of ["en", "de"] as const) {
  it(`renders the shared search labels in ${locale}`, () => {
    const view = render(<UiI18nProvider instance={createShellI18nInstance(locale)}><SearchLabels /></UiI18nProvider>);
    expect(JSON.parse(view.getByRole("status").textContent!)).toEqual(cases.labels[locale]);
  });
}
