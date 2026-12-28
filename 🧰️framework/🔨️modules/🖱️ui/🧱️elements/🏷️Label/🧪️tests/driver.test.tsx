import { cleanup, render } from "@testing-library/react";
import { afterEach, expect, it } from "vitest";
import { createUiI18nInstance } from "../../../🌐️i18n/🔡️instance/🟦️.ts";
import { UiI18nProvider } from "../../📚️I18n/⚛️context/🟦️.ts";
import { activeUiDriver, COMPACT_UI_DRIVER, UiDriverProvider } from "../../🚗️UiDriver/🟦️.tsx";
import { useControlAccessibleLabel, useIdLabel, useLabel, useLabelFormatter } from "../🟦️.tsx";
import captions from "./driver.json";

afterEach(cleanup);

function Caption({ text }: { text?: string }) {
  const key = "ui.common.save";
  const label = useLabel(key);
  const format = useLabelFormatter(key);
  const dynamic = useIdLabel(key);
  const accessible = useControlAccessibleLabel(key, text);
  return <output>{[label, format(), dynamic, accessible].join("|")}</output>;
}

it.each(["en", "de"] as const)("keeps %s labels scoped to the nearest display preferences", language => {
  const instance = createUiI18nInstance({ language, supportedLanguages: Object.keys(captions) });
  const label = captions[language];
  instance.addBundle(language, { ui: { common: { save: { label } } } });
  const ambient = activeUiDriver();
  const driver = { ...COMPACT_UI_DRIVER, labelTier: ambient.labelTier === "normal" ? "beginner" as const : "normal" as const };
  const page = (text?: string) => <UiI18nProvider instance={instance}>
    <Caption />
    <UiDriverProvider driver={driver}><Caption text={text} /></UiDriverProvider>
  </UiI18nProvider>;
  const view = render(page());
  const normal = label[ambient.labelTier];
  const scoped = label[driver.labelTier];
  const output = () => view.getAllByRole("status").map(el => el.textContent);
  expect(output()).toEqual([Array(4).fill(normal).join("|"), Array(4).fill(scoped).join("|")]);
  expect(activeUiDriver()).toEqual(ambient);
  view.rerender(page(normal));
  expect(output()[1]).toBe([scoped, scoped, scoped, normal].join("|"));
  view.rerender(page());
  expect(output()[1]).toBe(Array(4).fill(scoped).join("|"));
});
