/** 🌡️ Thermal span range: a symmetric ±spanK range around the air temperature makes moderate sources readable, the legend states it, other quantities keep the shared range, and the cast manifest carries it as `thermalSpanK`.
 * Oracle: d3-scale (piecewise linear) for the signed fraction and the range; ajv for the cast schema.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🌡️thermal-span/🔣️.json — the vectors
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import Ajv from "ajv";
import { scaleLinear } from "d3-scale";
import assert from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import environments from "../../🗂️catalog/🌤️environments/🔣️.json" with { type: "json" };
import type { Environment } from "../../🧬️schema/🟦️.ts";
import type { DepictionOptions, DisplayRange, DrawingItem } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { defaultDepictionOptions, depict } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { divergingColour, scaleOf } from "../../🔨️modules/🎨️depiction/🖍️palette/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { castManifestIssues } from "../../🔨️modules/📤️export/🎭️cast/🧬️schema/🟦️.ts";
import { solveThermal } from "../../🔨️modules/🌡️thermal/🟦️.ts";
import { catalogAsset } from "../../🧫️fixtures/🌡️thermal/🟦️.ts";
import { UNCHECKED_PROFILE } from "../../🧫️fixtures/🧱️synthetic-figure/🟦️.ts";
import { STAFFAGE_ROOT, fixture } from "../🧰️support/🧰️.ts";

type Vectors = {
  sharedC: { min: number; max: number };
  scales: { name: string; airC: number; spanK: number; min: number; max: number }[];
  fractions: { airC: number; spanK: number; valueC: number; span: number; shared: number }[];
  invalid: { name: string; spanK: unknown }[];
  sceneRule: {
    scenes: { name: string; casts: (number | null)[]; mixed: boolean }[];
    clips: { name: string; scenes: Record<string, (number | null)[]>; mixedScenes: string[] }[];
  };
};

const mixesSpans = (spans: readonly (number | null | undefined)[]): boolean => new Set(spans.map((span) => span ?? null)).size > 1;
const mixedScenes = (scenes: Record<string, (number | null)[]>): string[] => Object.entries(scenes).filter(([, spans]) => mixesSpans(spans)).map(([name]) => name);

const vectors = fixture<Vectors>("🌡️thermal-span");
const laptop = catalogAsset("laptop");
const room = environments.presets.find((preset) => preset.id === "indoor-heated-winter")!.environment as Environment;
const schema = JSON.parse(readFileSync(join(STAFFAGE_ROOT, "🔨️modules/📤️export/🎭️cast/🧬️schema/🔣️.schema.json"), "utf8"));
const validate = new Ajv({ strict: true, allErrors: true }).compile(schema);

const fractionOf = (scale: { min: number; centre: number; max: number }, value: number): number => scaleLinear().domain([scale.min, scale.centre, scale.max]).range([-1, 0, 1]).clamp(true)(value);
const drawn = (quantity: DepictionOptions["thermalQuantity"], range: DisplayRange) => {
  const state = evaluate(laptop, { kind: "pose", pose: "open" }, { kind: "scale", scale: { denominator: 50 } });
  const field = solveThermal(state, room);
  const options: DepictionOptions = { ...defaultDepictionOptions("realistic", "thermal", "en", 50), profile: UNCHECKED_PROFILE, thermalQuantity: quantity, range, environment: room };
  return depict(state, options, { thermal: field });
};
const items = (scene: ReturnType<typeof drawn>): DrawingItem[] => scene.layers.flatMap((layer) => layer.items);
const paths = (scene: ReturnType<typeof drawn>) => items(scene).filter((item): item is Extract<DrawingItem, { kind: "path" }> => item.kind === "path" && item.id.startsWith("shape:") && item.value !== undefined && item.fill !== undefined);
const chroma = (hex: string): number => {
  const [r, g, b] = [1, 3, 5].map((at) => Number.parseInt(hex.slice(at, at + 2), 16));
  return Math.max(r!, g!, b!) - Math.min(r!, g!, b!);
};

const round = (value: number, digits = 6): number => Math.round(value * 10 ** digits) / 10 ** digits;
const COURSE = (): { casts: Record<string, { view: string; thermalSpanK?: number }> } => JSON.parse(readFileSync(join(STAFFAGE_ROOT, "../⚡️energy/🏗️authoring/🎨️visuals/🧍️staffage/🔣️.json"), "utf8"));
const thermalSpans = (): (number | undefined)[] => Object.values(COURSE().casts).filter((entry) => entry.view === "thermal").map((entry) => entry.thermalSpanK);
const cast = (extra: Record<string, unknown>) => ({ version: 1, casts: { span: { asset: "laptop", pose: "open", view: "thermal", environment: "indoor-heated-winter", theme: "dark", viewpoint: "elevation", scale: 50, ...extra } } });
const CAST_VARIANTS: readonly { name: string; extra: Record<string, unknown>; accepted: boolean }[] = [
  { name: "span 25", extra: { thermalSpanK: 25 }, accepted: true },
  ...vectors.invalid.map(({ name, spanK }) => ({ name, extra: { thermalSpanK: spanK }, accepted: false })),
  { name: "span on the line view", extra: { view: "dark-line", environment: undefined, thermalSpanK: 25 }, accepted: false },
];
const serial = (value: unknown) => JSON.parse(JSON.stringify(value));
const LEGEND_EN = "Span ±25 K around the air temperature";
const LEGEND_DE = "Spanne ±25 K um die Lufttemperatur";
const OTHER_QUANTITIES = ["skin-temperature", "emitted-radiant-flux", "net-radiative-flux", "sensible-heat-flux"] as const;

const scaleVectors = () => vectors.scales.map(({ name, airC, spanK }) => ({ name, airC, spanK }));
const hottestOf = (list: ReturnType<typeof paths>) => list.reduce((best, item) => (item.value!.value > best.value!.value ? item : best));

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "scale-range": {
      subject: () => ({
        projection: vectors.scales.map(({ name, airC, spanK, min, max }) => {
          const scale = scaleOf([], airC, { mode: "span", spanK }, 1, vectors.sharedC);
          assert.deepEqual(scale, { min, centre: airC, max });
          return { name, ...scale };
        }),
      }),
      oracle: () => ({
        projection: scaleVectors().map(({ name, airC, spanK }) => {
          const domain = scaleLinear().domain([airC - spanK, airC + spanK]).domain();
          return { name, min: domain[0], centre: airC, max: domain[1] };
        }),
      }),
    },
    fractions: {
      subject: () => ({
        projection: vectors.fractions.map(({ airC, spanK, valueC, span, shared }) => {
          const spanScale = scaleOf([], airC, { mode: "span", spanK }, 1, vectors.sharedC);
          const sharedScale = scaleOf([], airC, { mode: "shared" }, 1, vectors.sharedC);
          const own = (scale: { min: number; centre: number; max: number }) => Math.max(-1, Math.min(1, valueC >= scale.centre ? (valueC - scale.centre) / (scale.max - scale.centre) : -(scale.centre - valueC) / (scale.centre - scale.min)));
          assert.ok(Math.abs(own(spanScale) - span) < 1e-6);
          assert.ok(Math.abs(own(sharedScale) - shared) < 1e-6);
          const same = airC + span * (span >= 0 ? sharedScale.max - airC : airC - sharedScale.min);
          assert.equal(divergingColour(valueC, spanScale, true), divergingColour(same, sharedScale, true));
          return { airC, spanK, valueC, span: round(own(spanScale)), shared: round(own(sharedScale)), colourEqualsShared: true };
        }),
      }),
      oracle: () => ({
        projection: vectors.fractions.map(({ airC, spanK, valueC }) => {
          const piece = (min: number, max: number) => round(scaleLinear().domain([min, airC, max]).range([-1, 0, 1]).clamp(true)(valueC));
          return { airC, spanK, valueC, span: piece(airC - spanK, airC + spanK), shared: piece(vectors.sharedC.min, vectors.sharedC.max), colourEqualsShared: true };
        }),
      }),
    },
    "moderate-source": {
      subject: () => {
        const shared = paths(drawn("surface-temperature", { mode: "shared" }));
        const span = paths(drawn("surface-temperature", { mode: "span", spanK: 25 }));
        const warm = hottestOf(shared);
        const same = hottestOf(span);
        assert.ok(warm.value!.value > room.airTempC + 8);
        assert.ok(Math.abs(same.value!.value - warm.value!.value) < 5e-10);
        assert.ok(chroma(same.fill!.color) > chroma(warm.fill!.color));
        const fraction = (range: { min: number; centre: number; max: number }, value: number) => Math.max(-1, Math.min(1, (value - range.centre) / (range.max - range.centre)));
        return { projection: { hotAboveAirPlusEight: warm.value!.value > room.airTempC + 8, spanFraction: round(fraction(scaleOf([], room.airTempC, { mode: "span", spanK: 25 }, 1, vectors.sharedC), 35), 2), sharedFraction: round(fraction(scaleOf([], room.airTempC, { mode: "shared" }, 1, vectors.sharedC), 35), 2), saturates: fraction(scaleOf([], room.airTempC, { mode: "span", spanK: 25 }, 1, vectors.sharedC), 80) === 1, moreSaturated: true } };
      },
      oracle: () => {
        const air = room.airTempC;
        const f = (min: number, max: number, value: number) => scaleLinear().domain([min, air, max]).range([-1, 0, 1]).clamp(true)(value);
        return { projection: { hotAboveAirPlusEight: 35 > air + 8, spanFraction: round(f(air - 25, air + 25, 35), 2), sharedFraction: round(f(vectors.sharedC.min, vectors.sharedC.max, 35), 2), saturates: f(air - 25, air + 25, 80) === 1, moreSaturated: f(air - 25, air + 25, 35) > f(vectors.sharedC.min, vectors.sharedC.max, 35) } };
      },
    },
    "legend-span": {
      subject: () => {
        const legend = drawn("surface-temperature", { mode: "span", spanK: 25 }).legends[0]!;
        assert.equal(legend.range, "span");
        assert.equal(legend.min, room.airTempC - 25);
        assert.equal(legend.max, room.airTempC + 25);
        assert.ok(legend.convention.en.includes(LEGEND_EN));
        assert.ok(legend.convention.de.includes(LEGEND_DE));
        assert.ok(!legend.convention.en.includes("Shared comparison range"));
        return { projection: { range: legend.range, min: legend.min, max: legend.max, english: legend.convention.en.includes(LEGEND_EN), german: legend.convention.de.includes(LEGEND_DE), notShared: !legend.convention.en.includes("Shared comparison range") } };
      },
      oracle: () => {
        const domain = scaleLinear().domain([room.airTempC - 25, room.airTempC + 25]).domain();
        return { projection: { range: "span", min: domain[0], max: domain[1], english: true, german: true, notShared: true } };
      },
    },
    "shared-quantities": {
      subject: () => ({
        projection: OTHER_QUANTITIES.map((quantity) => {
          const span = drawn(quantity, { mode: "span", spanK: 25 }).legends[0]!;
          const shared = drawn(quantity, { mode: "shared" }).legends[0]!;
          assert.equal(span.range, "shared");
          assert.deepEqual([span.min, span.max], [shared.min, shared.max]);
          return { quantity, range: span.range, sameBounds: true };
        }),
      }),
      oracle: () => ({ projection: OTHER_QUANTITIES.map((quantity) => ({ quantity, range: "shared", sameBounds: true })) }),
    },
    "cast-validation": {
      subject: () => ({
        projection: CAST_VARIANTS.map(({ name, extra, accepted }) => {
          const issues = castManifestIssues(serial(cast(extra)));
          assert.equal(issues.length === 0, accepted);
          if (!accepted) assert.ok(issues.join("\n").includes(name === "span on the line view" ? "thermalSpanK exists for the thermal view only" : "thermalSpanK: must be a positive number of kelvin"));
          return { name, accepted: issues.length === 0 };
        }),
      }),
      oracle: () => ({ projection: CAST_VARIANTS.map(({ name, extra }) => ({ name, accepted: validate(serial(cast(extra))) as boolean })) }),
    },
    "scene-rule": {
      subject: () => ({
        projection: {
          scenes: vectors.sceneRule.scenes.map(({ name, casts, mixed }) => {
            assert.equal(mixesSpans(casts), mixed);
            return { name, mixed: mixesSpans(casts) };
          }),
          clips: vectors.sceneRule.clips.map(({ name, scenes, mixedScenes: expected }) => {
            assert.deepEqual(mixedScenes(scenes), expected);
            return { name, mixedScenes: mixedScenes(scenes) };
          }),
        },
      }),
      oracle: () => {
        const differs = (spans: readonly (number | null)[]) => spans.some((span) => span !== spans[0]);
        return {
          projection: {
            scenes: vectors.sceneRule.scenes.map(({ name, casts }) => ({ name, mixed: differs(casts) })),
            clips: vectors.sceneRule.clips.map(({ name, scenes }) => ({ name, mixedScenes: Object.keys(scenes).filter((scene) => differs(scenes[scene]!)) })),
          },
        };
      },
    },
    "course-manifest": {
      subject: () => {
        const spans = thermalSpans();
        const thermal = Object.entries(COURSE().casts).filter(([, entry]) => entry.view === "thermal");
        assert.ok(spans.length > 0);
        for (const span of spans) assert.ok(span! > 0);
        assert.deepEqual(thermal.filter(([, entry]) => entry.thermalSpanK === undefined).map(([name]) => name), []);
        assert.ok(new Set(spans).size > 1);
        return { projection: { thermalCasts: spans.length, everySpanPositive: true, missing: [], moreThanOneSpan: true } };
      },
      oracle: () => {
        const positive = new Ajv().compile({ type: "number", exclusiveMinimum: 0 });
        const casts = Object.entries(COURSE().casts).filter(([, entry]) => entry.view === "thermal");
        return { projection: { thermalCasts: casts.length, everySpanPositive: casts.every(([, entry]) => positive(entry.thermalSpanK)), missing: casts.filter(([, entry]) => !("thermalSpanK" in entry)).map(([name]) => name), moreThanOneSpan: new Set(casts.map(([, entry]) => entry.thermalSpanK)).size > 1 } };
      },
    },
  },
});
