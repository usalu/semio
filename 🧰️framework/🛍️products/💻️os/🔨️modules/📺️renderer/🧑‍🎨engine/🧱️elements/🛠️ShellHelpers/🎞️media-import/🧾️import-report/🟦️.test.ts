/** 🧾️ The one import report over its language-neutral cases, counted by the platform's own `Intl.PluralRules`. */
import { expect, test } from "bun:test";
import { heldWarningsV1, importReportV1, importStandingV1 } from "./🟦️.ts";
import fixture from "./🧾️import-report.json";

test("every refusal is told once, in order, with the reduction note in the reader's language", () => {
  for (const { name, refusals, reduced, edge, locale, text, kind } of fixture.reports) {
    const report = importReportV1(refusals, reduced, edge, locale);
    expect(report, name).toEqual(text === null ? null : { text, kind: kind as "warning" | "info" });
    if (reduced > 0) expect(report!.text.split("\n").at(-1)!.includes(new Intl.PluralRules(locale).select(reduced) === "one" ? (locale === "de" ? "Foto wurde" : "photo was") : (locale === "de" ? "Fotos wurden" : "photos were")), name).toBe(true);
  }
});

test("the standing names the file among the picked ones", () => {
  for (const { index, total, file, text } of fixture.standings) expect(importStandingV1(index, total, file)).toBe(text);
});

test("uncoded warnings are held until released, everything else passes", () => {
  const shown: string[] = [];
  const ref = { current: (message: string, _kind?: string, _code?: string) => void shown.push(message) };
  const original = ref.current;
  const held = heldWarningsV1(ref);
  ref.current("a.heic is not supported.", "warning");
  ref.current("saved", "info");
  ref.current("coded", "warning", "x.y");
  expect(held.release()).toEqual(["a.heic is not supported."]);
  expect(shown).toEqual(["saved", "coded"]);
  expect(ref.current).toBe(original);
});
