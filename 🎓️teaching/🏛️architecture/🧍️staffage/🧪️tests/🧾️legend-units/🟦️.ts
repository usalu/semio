/** 🧾️ Every analytic scene carries legends with unit, sign convention and interpretation in English and German. The subject draws the scenes and checks the claims with its own assertions; the oracle lets ajv judge the same scenes with an independent JSON Schema.
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://ajv.js.org/json-schema.html
 */
import assert from "node:assert/strict";
import Ajv from "ajv";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { VIEWS } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { defaultDepictionOptions, depictAll } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { sampleState, unchecked } from "../../🧫️fixtures/🧱️synthetic-figure/🟦️.ts";

const ANALYTIC = ["thermal", "forces", "moments"] as const;
const plainOptions = (...args: Parameters<typeof defaultDepictionOptions> extends [unknown, ...infer Rest] ? Rest : never) => unchecked(defaultDepictionOptions("realistic", ...args));
const scenes = () => depictAll(sampleState("carry-bag", 50), plainOptions("forces", "de", 50));
const legendTexts = (scene: ReturnType<typeof scenes>[(typeof ANALYTIC)[number]]): string[] => scene.layers.find((l) => l.id === "legend")!.items.flatMap((i) => (i.kind === "text" ? [i.text] : []));
const ajv = new Ajv({ strict: true, allErrors: true });
const judge = (schema: object, data: unknown): boolean => ajv.compile(schema)(data) as boolean;

const nonEmpty = { type: "string", minLength: 1 } as const;
const text = { type: "object", required: ["en", "de"], properties: { en: nonEmpty, de: nonEmpty } } as const;
const LEGEND = {
  type: "object",
  required: ["unit", "title", "convention", "interpretation", "stops", "min", "max"],
  properties: { unit: nonEmpty, title: text, convention: text, interpretation: text, stops: { type: "array", minItems: 2, items: { type: "object", required: ["at"], properties: { at: { type: "number", minimum: 0, maximum: 1 } } } }, min: { type: "number" }, max: { type: "number" } },
} as const;
const containsText = (pattern: string) => ({ type: "array", contains: { type: "string", pattern } });

const fieldsOf = (view: (typeof ANALYTIC)[number], valid: boolean, ordered: boolean) => ({ view, valid, ordered });
const tickGroups = (): number[][] => {
  const groups = new Map<string, number[]>();
  for (const i of scenes().forces.layers.find((l) => l.id === "legend")!.items)
    if (i.kind === "text" && i.id.includes(":tick-label-")) groups.set(i.id.split(":tick-label-")[0]!, [...(groups.get(i.id.split(":tick-label-")[0]!) ?? []), i.x]);
  return [...groups.values()].map((xs) => xs.sort((a, b) => a - b));
};
const gaps = (groups: number[][]) => groups.map((xs) => xs.slice(1).map((x, n) => x - xs[n]!));
const thermalEnglish = () => depictAll(sampleState("carry-bag", 50), plainOptions("thermal", "en", 50)).thermal;
const darkScenes = () => depictAll(sampleState("carry-bag", 50), { ...plainOptions("forces", "en", 50, "elevation", "dark") });
const firstText = (scene: ReturnType<typeof scenes>[(typeof ANALYTIC)[number]]) => {
  const item = scene.layers.flatMap((l) => l.items).find((i) => i.kind === "text");
  return item !== undefined && item.kind === "text" ? item.color : undefined;
};

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "legend-fields": {
      subject: () => {
        const drawn = scenes();
        return {
          projection: ANALYTIC.map((view) => {
            assert.ok(drawn[view].legends.length > 0);
            for (const l of drawn[view].legends) {
              assert.ok(l.unit.length > 0);
              for (const t of [l.title, l.convention, l.interpretation]) assert.ok(t.en.length > 0 && t.de.length > 0);
              assert.ok(l.stops.length > 1);
              assert.ok(l.max >= l.min);
              for (const s of l.stops) assert.ok(s.at >= 0 && s.at <= 1);
            }
            assert.ok(drawn[view].layers.some((l) => l.id === "legend"));
            return fieldsOf(view, true, true);
          }),
        };
      },
      oracle: () => {
        const drawn = scenes();
        const schema = { type: "array", minItems: 1, items: LEGEND };
        return { projection: ANALYTIC.map((view) => fieldsOf(view, judge(schema, drawn[view].legends), drawn[view].layers.some((l) => l.id === "legend"))) };
      },
    },
    "plain-views": {
      subject: () => {
        const drawn = scenes();
        const plain = VIEWS.filter((v) => !(ANALYTIC as readonly string[]).includes(v));
        for (const view of plain) assert.deepEqual(drawn[view].legends, []);
        return { projection: { views: [...plain], legends: plain.map(() => 0) } };
      },
      oracle: () => {
        const drawn = scenes();
        const plain = VIEWS.filter((v) => !(ANALYTIC as readonly string[]).includes(v));
        return { projection: { views: [...plain], legends: plain.map((view) => (judge({ type: "array", maxItems: 0 }, drawn[view].legends) ? 0 : 1)) } };
      },
    },
    "conditions-assumptions": {
      subject: () => {
        const scene = thermalEnglish();
        const texts = legendTexts(scene);
        const withConditions = scene.legends.filter((l) => l.conditions !== undefined);
        const withAssumptions = scene.legends.flatMap((l) => l.assumptions ?? []);
        assert.ok(withConditions.length + withAssumptions.length > 0);
        if (withConditions.length > 0) assert.ok(texts.some((t) => t.startsWith("Conditions:")));
        if (withAssumptions.length > 0) assert.ok(texts.some((t) => t.startsWith("Assumption:")));
        return { projection: { exists: true, conditionsLine: withConditions.length > 0, assumptionLine: withAssumptions.length > 0 } };
      },
      oracle: () => {
        const scene = thermalEnglish();
        const texts = legendTexts(scene);
        const conditions = judge(containsText("^Conditions:"), texts);
        const assumption = judge(containsText("^Assumption:"), texts);
        return { projection: { exists: conditions || assumption, conditionsLine: conditions, assumptionLine: assumption } };
      },
    },
    "legend-language": {
      subject: () => {
        assert.ok(legendTexts(scenes().forces).some((t) => t.includes("Normalkraft")));
        return { projection: { normalkraft: true } };
      },
      oracle: () => ({ projection: { normalkraft: judge(containsText("Normalkraft"), legendTexts(scenes().forces)) } }),
    },
    "dark-paper": {
      subject: () => {
        const dark = darkScenes();
        return {
          projection: ANALYTIC.map((view) => {
            assert.equal(dark[view].background, "#001117");
            assert.equal(firstText(dark[view]), "#f7f3e3");
            return { view, background: "#001117", ink: "#f7f3e3" };
          }),
        };
      },
      oracle: () => {
        const dark = darkScenes();
        return { projection: ANALYTIC.map((view) => ({ view, background: judge({ const: "#001117" }, dark[view].background) ? "#001117" : dark[view].background, ink: judge({ const: "#f7f3e3" }, firstText(dark[view])) ? "#f7f3e3" : firstText(dark[view]) })) };
      },
    },
    "tick-spacing": {
      subject: () => {
        const groups = tickGroups();
        assert.ok(groups.length > 0);
        for (const xs of groups) xs.forEach((x, n) => n > 0 && assert.ok(x - xs[n - 1]! >= 6 - 1e-6));
        return { projection: { groups: groups.length > 0, allAtLeastSixMm: true } };
      },
      oracle: () => {
        const groups = tickGroups();
        const schema = { type: "array", items: { type: "array", items: { type: "number", minimum: 6 - 1e-6 } } };
        return { projection: { groups: judge({ type: "array", minItems: 1 }, groups), allAtLeastSixMm: judge(schema, gaps(groups)) } };
      },
    },
  },
});
