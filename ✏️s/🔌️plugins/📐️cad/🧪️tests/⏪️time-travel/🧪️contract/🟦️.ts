/** 🧾️ Validates the renderer-neutral CAD acceptance matrix against independent oracles before a browser is launched. */
import { expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import { uiChromeTranslationBundles } from "@semio-tech/ui/i18n";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import matrix from "../🧫️witness/🔣️.json" with { type: "json" };
import { timeTravelScenarioV1 } from "../🟦️.ts";

const plugin = new URL("../../../", import.meta.url);
const playgrounds = JSON.parse(readFileSync(new URL("../../../../../🧑‍💻dev/🧩️catalog/🤖️generated/🚀️playgrounds.json", import.meta.url), "utf8")) as { variant: string; pluginId: string; ports: { react: number; wgpu: number } }[];
const asset = (path: string) => JSON.parse(readFileSync(new URL(`${matrix.assetRoot}/${path}`, plugin), "utf8")) as { id: string; label: { native: { en: string; de: string } } };

test("acceptance matrix is closed and bilingual under the independent schema oracle", () => {
  const validate = semioSchemaAjvV1({ strict: true, allErrors: true }).compile(schema);
  expect(validate(matrix), JSON.stringify(validate.errors)).toBe(true);
  expect(validate({ ...matrix, locales: ["en", "en"] })).toBe(false);
  expect(validate({ ...matrix, locales: ["en"] })).toBe(false);
  expect(validate({ ...matrix, families: [] })).toBe(false);
  expect(validate({ ...matrix, families: [{ ...matrix.families[0], outcome: "committed" }] })).toBe(false);
  expect(validate({ ...matrix, families: [{ ...matrix.families[0], steps: [{ pick: [0.1, 0.5] }] }] })).toBe(false);
});

test("the served ports are the generated playground catalog ports of the cad variant", () => {
  expect(playgrounds.find(playground => playground.variant === matrix.variant)!.ports).toEqual(matrix.ports);
  expect(timeTravelScenarioV1.defaultServes.react).toContain(`:${matrix.ports.react}/?plugin=cad`);
  expect(timeTravelScenarioV1.defaultServes.wgpu).toContain(`:${matrix.ports.wgpu}/`);
});

test("every family names a shipped interaction asset with an English and a German label", () => {
  for (const family of matrix.families) {
    expect(existsSync(new URL(`${matrix.assetRoot}/${family.asset}`, plugin)), family.asset).toBe(true);
    const loaded = asset(family.asset);
    expect(loaded.id).toBe(family.id);
    expect(loaded.label.native.en.length).toBeGreaterThan(0);
    expect(loaded.label.native.de.length).toBeGreaterThan(0);
    expect(matrix.surfaces).toContain(family.surface);
  }
  expect(new Set(matrix.families.map(family => family.family))).toEqual(new Set(["shape", "building", "energy"]));
});

test("every family drives at least one ground pick and a pose family selects before it transforms", () => {
  for (const family of matrix.families) {
    expect(family.steps.some(step => "pick" in step), family.id).toBe(true);
    if (family.outcome === "pose") expect(family.preSelect?.length, family.id).toBeGreaterThan(0);
  }
});

test("browser scenario exposes every schema-owned journey step through the public harness", () => {
  const numbers = [1, ...matrix.families.map((_, index) => index + 2)];
  expect(timeTravelScenarioV1.order).toEqual(numbers);
  expect(timeTravelScenarioV1.stepNumbers).toEqual(numbers);
  expect(Object.keys(timeTravelScenarioV1.steps).map(Number)).toEqual(numbers);
  expect(timeTravelScenarioV1.context()).toEqual({});
});

test("the pane chrome copy the scenario matches comes from the UI bundle in both locales", () => {
  const en = uiChromeTranslationBundles.en.translation.ui;
  const de = uiChromeTranslationBundles.de.translation.ui;
  expect(en.windowSearch.action.label.normal).not.toBe(de.windowSearch.action.label.normal);
  expect(en.engagement.actions.label.normal).not.toBe(de.engagement.actions.label.normal);
});
