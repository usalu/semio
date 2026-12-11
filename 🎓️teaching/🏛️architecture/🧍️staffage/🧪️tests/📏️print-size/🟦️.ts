/** 📏️ Paper size and quantity formatting: the subject is the owned units module, the oracle is d3 (d3-scale for the linear metre to millimetre map, d3-format for the number rendering).
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/📏️print-size/🔣️.json — the vectors
 * @see https://d3js.org/d3-format
 */
import { readFileSync } from "node:fs";
import { scaleLinear } from "d3-scale";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { formatQuantity, mmPerMetre, textSizeMm } from "../../🔨️modules/📐️units/🟦️.ts";
import type { QuantityUnit } from "../../🔨️modules/📐️units/🟦️.ts";

type Format = { format: (specifier: string) => (value: number) => string; formatPrefix: (specifier: string, reference: number) => (value: number) => string };
const d3Format: string = "d3-format";
const { format, formatPrefix } = (await import(d3Format)) as Format;

const fixture = JSON.parse(readFileSync(new URL("../../🧫️fixtures/📏️print-size/🔣️.json", import.meta.url), "utf8"));
const PREFIXED = new Set(["N", "Pa", "N·m", "W"]);
const round = (value: number): number => Math.round(value * 1e9) / 1e9;
const NBSP = "\u00a0";

function d3Quantity(value: number, unit: string): { en: string; de: string } {
  const digits = Number(format(".3r")(value));
  const en = (() => {
    if (value === 0) return `0${NBSP}${unit}`;
    const number = PREFIXED.has(unit) ? formatPrefix(".3r", Math.abs(digits))(value) : format(".3r")(value);
    const match = /^(-?[\d.]+)([kMG]?)$/u.exec(number.replace("−", "-"))!;
    return `${match[1]}${NBSP}${match[2]}${unit}`;
  })();
  return { en, de: en.replace(".", ",") };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "paper-millimetres": {
      subject: () => ({ projection: fixture.sizesMm.map(({ denominator, mm }: { denominator: number; mm: number }) => ({ denominator, mm: round(fixture.heightM * mmPerMetre({ denominator })), fixtureMm: mm })) }),
      oracle: () => ({ projection: fixture.sizesMm.map(({ denominator, mm }: { denominator: number; mm: number }) => ({ denominator, mm: round(scaleLinear().domain([0, 1]).range([0, 1000 / denominator])(fixture.heightM)), fixtureMm: mm })) }),
    },
    "quantity-prefixes": {
      subject: () => ({ projection: fixture.quantities.map(({ value, unit, en, de }: { value: number; unit: string; en: string; de: string }) => ({ value, unit, expected: { en: en.replace(" ", NBSP), de: de.replace(" ", NBSP) }, en: formatQuantity(value, unit as QuantityUnit, "en"), de: formatQuantity(value, unit as QuantityUnit, "de") })) }),
      oracle: () => ({ projection: fixture.quantities.map(({ value, unit, en, de }: { value: number; unit: string; en: string; de: string }) => ({ value, unit, expected: { en: en.replace(" ", NBSP), de: de.replace(" ", NBSP) }, ...d3Quantity(value, unit) })) }),
    },
    "significant-digits": {
      subject: () => ({ projection: [12.3456, 0.045678].map((value) => Number(formatQuantity(value, "W", "en").split(NBSP)[0])) }),
      oracle: () => ({ projection: [12.3456, 0.045678].map((value) => Number(format(".3r")(value))) }),
    },
    "text-sizes-constant": {
      subject: () => ({ projection: { annotationMm: textSizeMm("annotation"), labelMm: textSizeMm("label") } }),
      oracle: () => ({ projection: { annotationMm: fixture.text.annotationMm, labelMm: fixture.text.labelMm } }),
    },
  },
});
