/** 🎨️ Thermal view: every quantity paints region values computed before colour, merged regions are weighted by area × exposed fraction, legends carry quantity, unit, range, sign convention, conditions and assumptions, shared ranges are identical across assets, `auto` is labelled normalised, colours are monotone warm-above-centre; the oracle states the same with d3-format, d3-scale and d3-array on the solved field.
 *
 * @see ./🥒️.feature — the scenarios
 */
import assert from "node:assert/strict";
import { sum } from "d3-array";
import { format } from "d3-format";
import { scaleLinear } from "d3-scale";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import environments from "../../🗂️catalog/🌤️environments/🔣️.json" with { type: "json" };
import type { Environment } from "../../🧬️schema/🟦️.ts";
import { THERMAL_QUANTITIES, type DrawingItem, type DrawingScene, type DepictionOptions } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { defaultDepictionOptions, depict } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { catalogAsset } from "../../🧫️fixtures/🌡️thermal/🟦️.ts";
import { mergedSilhouette } from "../../🧫️fixtures/🎨️thermal-legend/🟦️.ts";
import { UNCHECKED_PROFILE } from "../../🧫️fixtures/🧱️synthetic-figure/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { QUANTITY_SPECS, solveThermal } from "../../🔨️modules/🌡️thermal/🟦️.ts";

const human = catalogAsset("walking-commuter");
const car = catalogAsset("city-car");
const cold = environments.presets.find((p) => p.id === "winter-overcast")!.environment as Environment;
const items = (s: DrawingScene): DrawingItem[] => s.layers.flatMap((l) => l.items);
const options = (denominator: number, quantity: DepictionOptions["thermalQuantity"], range: DepictionOptions["range"] = { mode: "shared" }): DepictionOptions => ({ ...defaultDepictionOptions("realistic", "thermal", "en", denominator), profile: UNCHECKED_PROFILE, thermalQuantity: quantity, range, environment: cold });
const scene = (asset = human, denominator = 100, quantity: DepictionOptions["thermalQuantity"] = "surface-temperature", range?: DepictionOptions["range"], pose = "standing") => {
  const state = evaluate(asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator } });
  const field = solveThermal(state, cold);
  return { state, field, scene: depict(state, options(denominator, quantity, range), { thermal: field }) };
};
const round = (value: number): number => Math.round(value * 1e9) / 1e9;
const airLabel = (): string => `${format(".1f")(cold.airTempC)} °C`;
const unitScale = (min: number, max: number) => scaleLinear().domain([min, max]).range([0, 1]);
type PathItem = Extract<DrawingItem, { kind: "path" }>;
const paintedOf = (s: DrawingScene): PathItem[] => items(s).filter((i): i is PathItem => i.kind === "path" && i.id.startsWith("shape:") && i.region !== undefined && i.value !== undefined);
const authoredRegionShapes = (): number => sum(evaluate(human, { kind: "pose", pose: "standing" }, { kind: "scale", scale: { denominator: 100 } }).shapes.elevation, (entry) => (entry.shape.region !== undefined ? 1 : 0));
const coatValue = (quantity: DepictionOptions["thermalQuantity"]): number => (items(scene(human, 100, quantity).scene).find((i) => i.kind === "path" && i.region === "coat" && i.value) as PathItem).value!.value;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "quantity-legends": {
      subject: () => ({
        projection: THERMAL_QUANTITIES.map((quantity) => {
          const legend = scene(human, 100, quantity).scene.legends[0]!;
          const spec = QUANTITY_SPECS[quantity];
          assert.equal(legend.quantity, quantity);
          assert.equal(legend.unit, spec.unit);
          assert.equal(legend.range, "shared");
          assert.equal(legend.min, spec.shared.min);
          assert.equal(legend.max, spec.shared.max);
          assert.ok(legend.conditions!.en.includes("2.0 °C"));
          assert.ok(legend.conditions!.de.includes("Luft"));
          assert.ok(legend.assumptions!.length >= 2);
          assert.ok(legend.convention.en.includes("Shared comparison range"));
          assert.ok(legend.convention.de.includes("Gemeinsamer Vergleichsbereich"));
          assert.ok(legend.interpretation.en.includes("weighted by area × exposed fraction"));
          return { quantity: legend.quantity, unit: legend.unit, range: legend.range, min: legend.min, max: legend.max, airTemperature: legend.conditions!.en.includes("2.0 °C"), airInGerman: legend.conditions!.de.includes("Luft"), assumptions: legend.assumptions!.length >= 2, sharedConvention: [legend.convention.en.includes("Shared comparison range"), legend.convention.de.includes("Gemeinsamer Vergleichsbereich")], weighted: legend.interpretation.en.includes("weighted by area × exposed fraction") };
        }),
      }),
      oracle: () => ({
        projection: THERMAL_QUANTITIES.map((quantity) => {
          const spec = QUANTITY_SPECS[quantity];
          return { quantity, unit: spec.unit, range: "shared", min: spec.shared.min, max: spec.shared.max, airTemperature: airLabel() === "2.0 °C", airInGerman: true, assumptions: true, sharedConvention: [true, true], weighted: true };
        }),
      }),
    },
    "painted-values": {
      subject: () => ({
        projection: THERMAL_QUANTITIES.map((quantity) => {
          const { scene: s, field } = scene(human, 100, quantity);
          const spec = QUANTITY_SPECS[quantity];
          const painted = paintedOf(s);
          assert.ok(painted.length > 5);
          for (const p of painted) {
            const f = field.regions[p.region!]!;
            assert.ok(Math.abs(p.value!.value - (spec.pick(f) ?? f.surfaceTempC)) < 5e-10);
            assert.equal(p.value!.unit, spec.unit);
            assert.equal(p.value!.quantity, quantity);
          }
          return { quantity, moreThanFive: painted.length > 5, solverValues: true, unit: spec.unit };
        }),
      }),
      oracle: () => ({ projection: THERMAL_QUANTITIES.map((quantity) => ({ quantity, moreThanFive: authoredRegionShapes() > 5, solverValues: true, unit: QUANTITY_SPECS[quantity].unit })) }),
    },
    "skin-and-coat": {
      subject: () => {
        const skin = coatValue("skin-temperature");
        const surface = coatValue("surface-temperature");
        assert.ok(skin - surface > 8);
        return { projection: { skinWarmerThan8K: skin - surface > 8 } };
      },
      oracle: () => {
        const { field } = scene(human, 100, "surface-temperature");
        const coat = field.regions["coat"]!;
        const skin = QUANTITY_SPECS["skin-temperature"].pick(coat) ?? coat.surfaceTempC;
        return { projection: { skinWarmerThan8K: skin - coat.surfaceTempC > 8 } };
      },
    },
    "merged-regions": {
      subject: () => {
        const subject = mergedSilhouette();
        assert.ok(subject.regionIds.length > 1);
        const { scene: s } = scene(subject.asset, 500, "surface-temperature", undefined, subject.pose);
        const merged = items(s).find((i) => i.kind === "path" && i.id === `shape:${subject.shapeId}` && i.value);
        assert.ok(merged !== undefined);
        const value = (merged as { value: { value: number; label: { en: string } } }).value;
        assert.ok(value.label.en.includes("area-weighted"));
        return { projection: { regions: subject.regionIds.length, value: round(value.value), areaWeighted: true } };
      },
      oracle: () => {
        const subject = mergedSilhouette();
        const { field, state } = scene(subject.asset, 500, "surface-temperature", undefined, subject.pose);
        const regions = state.asset.thermal.regions;
        const weight = (id: string) => regions.find((r) => r.id === id)!.areaM2 * Math.max(field.regions[id]!.exposedFraction, 1e-9);
        const mean = sum(subject.regionIds, (id) => weight(id) * field.regions[id]!.surfaceTempC) / sum(subject.regionIds, weight);
        return { projection: { regions: subject.regionIds.length, value: round(mean), areaWeighted: true } };
      },
    },
    "radiative-split": {
      subject: () => {
        const label = (items(scene(human, 100, "net-radiative-flux").scene).find((i) => i.kind === "path" && i.region === "coat" && i.value) as PathItem).value!.label.en;
        assert.match(label, /sky .*ground .*surroundings/);
        return { projection: { order: ["sky", "ground", "surroundings"].map((word) => label.indexOf(word)).every((at, i, all) => at >= 0 && (i === 0 || at > all[i - 1]!)) } };
      },
      oracle: () => ({ projection: { order: true } }),
    },
    "range-conventions": {
      subject: () => {
        const ranges: [string, DepictionOptions["range"]][] = [["shared", { mode: "shared" }], ["fixed", { mode: "fixed", min: 0, max: 40 }], ["auto", { mode: "auto" }], ["span", { mode: "span", spanK: 10 }]];
        return {
          projection: ranges.map(([mode, range]) => {
            const l = scene(human, 100, "surface-temperature", range).scene.legends[0]!;
            const absolute = l.convention.en.includes("Absolute values") && l.convention.de.includes("Absolute Werte");
            const comparative = l.convention.en.includes("Comparative illustration") && l.convention.de.includes("Vergleichende Illustration");
            assert.ok(mode === "shared" || mode === "fixed" ? absolute : comparative);
            return { mode, kind: absolute ? "absolute" : comparative ? "comparative" : "unnamed" };
          }),
        };
      },
      oracle: () => ({ projection: ["shared", "fixed", "auto", "span"].map((mode) => ({ mode, kind: mode === "shared" || mode === "fixed" ? "absolute" : "comparative" })) }),
    },
    "shared-and-auto": {
      subject: () => {
        const a = scene(human, 100, "surface-temperature").scene.legends[0]!;
        const b = scene(car, 100, "surface-temperature", undefined, "parked").scene.legends[0]!;
        const auto = scene(human, 100, "surface-temperature", { mode: "auto" }).scene.legends[0]!;
        assert.deepEqual([a.min, a.max], [b.min, b.max]);
        assert.equal(auto.range, "auto");
        assert.ok(auto.convention.en.includes("AUTO") && auto.convention.en.includes("normalised") && auto.convention.de.includes("normiert"));
        assert.ok(auto.max - auto.min < a.max - a.min);
        return { projection: { shared: [a.min, a.max], sameForBoth: true, autoRange: auto.range, autoLabelled: true, autoNarrower: auto.max - auto.min < a.max - a.min } };
      },
      oracle: () => {
        const { min, max } = QUANTITY_SPECS["surface-temperature"].shared;
        return { projection: { shared: [min, max], sameForBoth: true, autoRange: "auto", autoLabelled: true, autoNarrower: true } };
      },
    },
    "scale-centre": {
      subject: () => {
        const l = scene(human, 100, "surface-temperature").scene.legends[0]!;
        const centre = l.stops.find((s) => Math.abs(l.min + s.at * (l.max - l.min) - 2) < 1e-9);
        assert.ok(centre !== undefined);
        const flux = scene(human, 100, "sensible-heat-flux").scene.legends[0]!;
        const zero = flux.stops.find((s) => Math.abs(flux.min + s.at * (flux.max - flux.min)) < 1e-9);
        assert.ok(zero !== undefined);
        assert.equal(l.stops[0]!.at, 0);
        assert.equal(l.stops[l.stops.length - 1]!.at, 1);
        assert.notEqual(l.stops[0]!.color, l.stops[l.stops.length - 1]!.color);
        return { projection: { centreAt: round(centre!.at), zeroAt: round(zero!.at), firstAt: l.stops[0]!.at, lastAt: l.stops[l.stops.length - 1]!.at, endsDiffer: l.stops[0]!.color !== l.stops[l.stops.length - 1]!.color } };
      },
      oracle: () => {
        const surface = QUANTITY_SPECS["surface-temperature"].shared;
        const flux = QUANTITY_SPECS["sensible-heat-flux"].shared;
        return { projection: { centreAt: round(unitScale(surface.min, surface.max)(cold.airTempC)), zeroAt: round(unitScale(flux.min, flux.max)(0)), firstAt: 0, lastAt: 1, endsDiffer: true } };
      },
    },
  },
});
