/** 📛️ A label without a translation and a radio group without a name fail loudly (oracle: dom-accessibility-api). */
import { computeAccessibleName } from "dom-accessibility-api";
import { render } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import fixture from "./🔣️.json";
import { registerUiTranslationBundles } from "../../../../🌐️i18n/🟦️.ts";
import { Label } from "../../🟦️.tsx";
import { Radio, RadioGroup } from "../../../🔘️Radio/🟦️.tsx";

const { id, en, de } = fixture.translation;
registerUiTranslationBundles({ en: { translation: { [id]: en } }, de: { translation: { [id]: de } } });

it("names a control by its translation", () => {
  const view = render(<Label id={id}><input id={id} /></Label>);
  expect([en, de]).toContain(computeAccessibleName(view.container.querySelector("input")!));
});

it.each(fixture.untranslated)("refuses to invent a name from %s", (missing) => {
  vi.spyOn(console, "error").mockImplementation(() => {});
  expect(() => render(<Label id={missing}><input /></Label>)).toThrow(/no translation/);
});

it("refuses a radio group without a name", () => {
  vi.spyOn(console, "error").mockImplementation(() => {});
  const radio = <Radio value="a" label="A" />;
  expect(() => render(<RadioGroup {...({} as { "aria-label": string })}>{radio}</RadioGroup>)).toThrow(/no accessible name/);
  expect(computeAccessibleName(render(<RadioGroup aria-label="Level">{radio}</RadioGroup>).container.querySelector('[role="radiogroup"]')!)).toBe("Level");
});

it("keeps a running app usable and reports a missing name once", () => {
  vi.stubEnv("NODE_ENV", "production");
  const report = vi.spyOn(console, "error").mockImplementation(() => {});
  report.mockClear();
  const [missing] = fixture.untranslated;
  const shown = [0, 1].map(() => render(<Label id={missing}><input /></Label>).container.textContent);
  expect(shown).toEqual([missing, missing]);
  expect(report.mock.calls.filter(([message]) => String(message).includes(missing))).toHaveLength(1);
  vi.unstubAllEnvs();
});
