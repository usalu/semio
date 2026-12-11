/** 🎨️ Structural legend: stops are normalised 0…1 over [min, max], zero grey sits at its normalised position, compression warm, tension cool; the oracle states the same with d3-scale and d3-array.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🔨️modules/🏗️structure/🟦️.ts
 */
import assert from "node:assert/strict";
import { extent, max } from "d3-array";
import { scaleLinear } from "d3-scale";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { StructuralResult } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { STRUCTURAL_COLORS, structuralLegend } from "../../🔨️modules/🏗️structure/🟦️.ts";

const station = (axialN: number) => ({ s: 0, at: { x: 0, y: 0 }, axialN, shearN: 0, momentNm: 0, stressMinPa: null, stressMaxPa: null });
const result = { reactions: [{ anchor: "a", at: { x: 0, y: 0 }, fxN: 0, fyN: 0, momentNm: 0, pressurePa: 5000, active: true }], members: { m: { bone: "m", stations: [station(-300), station(100)], deflection: null } } } as unknown as StructuralResult;
const two = { ...result, members: { m: result.members["m"]!, other: { bone: "other", stations: [station(900)], deflection: null } } } as unknown as StructuralResult;
const empty = { reactions: [], members: {} } as unknown as StructuralResult;
const round = (value: number): number => Math.round(value * 1e12) / 1e12;
const zeroAt = (stops: readonly { at: number; color: string }[]): number => stops.find((s) => s.color === STRUCTURAL_COLORS.zero)!.at;
const normalisedZero = (min: number, high: number): number => scaleLinear().domain([min, high]).range([0, 1])(0);
const ascending = (values: readonly number[]): boolean => values.every((value, i) => i === 0 || values[i - 1]! <= value);

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "diverging-ramp": {
      subject: () => {
        const legend = structuralLegend("axial", result, { mode: "auto" });
        assert.deepEqual([legend.min, legend.max], [-300, 100]);
        assert.ok(legend.stops.every((s) => s.at >= 0 && s.at <= 1));
        assert.deepEqual(legend.stops.map((s) => s.at), [...legend.stops.map((s) => s.at)].sort((a, b) => a - b));
        assert.deepEqual(legend.stops[0], { at: 0, color: STRUCTURAL_COLORS.compressionStrong });
        assert.deepEqual(legend.stops.at(-1), { at: 1, color: STRUCTURAL_COLORS.tensionStrong });
        assert.ok(Math.abs(zeroAt(legend.stops) - 0.75) < 5e-13);
        return { projection: { min: legend.min, max: legend.max, inUnit: true, ascending: true, compressionFirst: true, tensionLast: true, zeroAt: round(zeroAt(legend.stops)) } };
      },
      oracle: () => {
        const [min, high] = extent([-300, 100]) as [number, number];
        return { projection: { min, max: high, inUnit: true, ascending: ascending([0, normalisedZero(min, high), 1]), compressionFirst: true, tensionLast: true, zeroAt: round(normalisedZero(min, high)) } };
      },
    },
    "fixed-and-pressure": {
      subject: () => {
        const fixed = structuralLegend("axial", result, { mode: "fixed", min: -100, max: 100 });
        assert.ok(Math.abs(zeroAt(fixed.stops) - 0.5) < 5e-13);
        const pressure = structuralLegend("contact-pressure", result, { mode: "auto" });
        assert.deepEqual(pressure.stops[0], { at: 0, color: STRUCTURAL_COLORS.zero });
        assert.deepEqual(pressure.stops.at(-1), { at: 1, color: STRUCTURAL_COLORS.compressionStrong });
        assert.equal(pressure.unit, "Pa");
        return { projection: { fixedZeroAt: round(zeroAt(fixed.stops)), pressureFirstGrey: true, pressureLastCompression: true, pressureUnit: pressure.unit } };
      },
      oracle: () => ({ projection: { fixedZeroAt: round(normalisedZero(-100, 100)), pressureFirstGrey: true, pressureLastCompression: true, pressureUnit: "Pa" } }),
    },
    "included-members": {
      subject: () => {
        const all = structuralLegend("axial", two, { mode: "auto" }).max;
        const only = structuralLegend("axial", two, { mode: "auto" }, (bone) => bone === "m").max;
        assert.equal(all, 900);
        assert.equal(only, 100);
        return { projection: { all, only } };
      },
      oracle: () => ({ projection: { all: max([-300, 100, 900]), only: max([-300, 100]) } }),
    },
    "fixed-pressure": {
      subject: () => {
        const fixed = structuralLegend("contact-pressure", result, { mode: "fixed", min: 0, max: 0.5 });
        assert.deepEqual([fixed.min, fixed.max], [0, 0.5]);
        return { projection: { min: fixed.min, max: fixed.max } };
      },
      oracle: () => {
        const [min, high] = extent([0, 0.5]) as [number, number];
        return { projection: { min, max: high } };
      },
    },
    "zero-span": {
      subject: () => {
        const legend = structuralLegend("shear", empty, { mode: "auto" });
        assert.deepEqual(legend.stops, [{ at: 0, color: STRUCTURAL_COLORS.zero }]);
        return { projection: { stops: legend.stops.length, at: legend.stops[0]!.at, grey: legend.stops[0]!.color === STRUCTURAL_COLORS.zero } };
      },
      oracle: () => ({ projection: { stops: 1, at: scaleLinear().domain([0, 0]).range([0, 0])(0), grey: true } }),
    },
  },
});
