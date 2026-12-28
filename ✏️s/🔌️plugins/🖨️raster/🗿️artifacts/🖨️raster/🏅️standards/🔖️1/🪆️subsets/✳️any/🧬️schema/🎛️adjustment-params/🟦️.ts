/** 🎛️ The TypeScript twin of the adjustment parameter parser: the closed kind list, identity defaults and the effect of one
 * parameter map. `brightnessContrast` keeps its two decimal parameters; the other seven kinds are pixel effects. */
import { parseCube } from "../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🎛️adjust/🧊️cube/🟦️.ts";
import type { Channel, Effect } from "../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🎛️adjust/🧬️schema/🟦️.ts";

export const RASTER_ADJUSTMENT_KINDS = ["brightnessContrast", "levels", "curves", "hueSaturation", "colorBalance", "threshold", "posterize", "noise", "exposure", "vibrance", "lut"] as const;
export type RasterAdjustmentKind = (typeof RASTER_ADJUSTMENT_KINDS)[number];

/** 🫥️ Every parameter of each kind with the value an unstated one has. */
export const RASTER_ADJUSTMENT_DEFAULTS: Readonly<Record<RasterAdjustmentKind, Readonly<Record<string, unknown>>>> = {
  brightnessContrast: { brightness: 0, contrast: 0 },
  levels: { channel: "rgb", inputBlack: 0, inputWhite: 255, gamma: 100, outputBlack: 0, outputWhite: 255 },
  curves: { channel: "rgb", points: [[0, 0], [255, 255]] },
  hueSaturation: { hue: 0, saturation: 0, lightness: 0 },
  colorBalance: { shadows: [0, 0, 0], midtones: [0, 0, 0], highlights: [0, 0, 0], preserveLuminosity: true },
  threshold: { level: 128 },
  posterize: { levels: 4 },
  noise: { seed: 1, amount: 0, distribution: "uniform", monochrome: false },
  exposure: { exposure: 0, offset: 0, gamma: 100 },
  vibrance: { vibrance: 0, saturation: 0 },
  lut: { cube: "", amount: 100 },
};

/** 🚫️ Names the offending parameter, `kind` for an unknown kind. */
export class RasterAdjustmentError extends Error {
  constructor(readonly field: string) {
    super(`Invalid ${field}`);
  }
}

const fail = (field: string): never => {
  throw new RasterAdjustmentError(field);
};
const integer = (value: unknown, minimum: number, maximum: number): value is number => typeof value === "number" && Number.isInteger(value) && value >= minimum && value <= maximum;

function reader(kind: RasterAdjustmentKind, params: Readonly<Record<string, unknown>>) {
  const read = (name: string): unknown => (Object.hasOwn(params, name) ? params[name] : RASTER_ADJUSTMENT_DEFAULTS[kind][name]);
  const number = (name: string, minimum: number, maximum: number): number => {
    const value = read(name);
    return integer(value, minimum, maximum) ? value : fail(name);
  };
  const choice = <const T extends string>(name: string, values: readonly T[]): T => {
    const value = read(name);
    return values.includes(value as T) ? (value as T) : fail(name);
  };
  const flag = (name: string): boolean => {
    const value = read(name);
    return typeof value === "boolean" ? value : fail(name);
  };
  const balance = (name: string): [number, number, number] => {
    const value = read(name);
    return Array.isArray(value) && value.length === 3 && value.every(item => integer(item, -100, 100)) ? [value[0], value[1], value[2]] : fail(name);
  };
  const points = (): [number, number][] => {
    const value = read("points");
    if (!Array.isArray(value) || value.length < 2 || value.length > 16) return fail("points");
    if (!value.every((row, at) => Array.isArray(row) && row.length === 2 && row.every(item => integer(item, 0, 255)) && (at === 0 || row[0] > value[at - 1][0]))) return fail("points");
    return value.map(row => [row[0], row[1]]);
  };
  const channel = (): Channel => choice("channel", ["rgb", "red", "green", "blue"]);
  return { read, number, choice, flag, balance, points, channel };
}

/** 🧊️ The table of a stated `.cube` text, the identity for an empty one. */
function cubeTable(text: unknown): { size: number; table: Uint8Array } {
  if (text === "") return { size: 2, table: Uint8Array.from({ length: 24 }, (_, at) => ((Math.floor(at / 3) >> at % 3) & 1) * 255) };
  if (typeof text !== "string") return fail("cube");
  try { return parseCube(text); } catch { return fail("cube"); }
}

/** 🚦️ Parses the parameters of one of the ten effect kinds; an absent one has its default, unknown names are ignored. */
export function adjustmentEffect(kind: string, params: Readonly<Record<string, unknown>>): Effect {
  if (kind === "brightnessContrast" || !(RASTER_ADJUSTMENT_KINDS as readonly string[]).includes(kind)) return fail("kind");
  const read = reader(kind as RasterAdjustmentKind, params);
  switch (kind as Exclude<RasterAdjustmentKind, "brightnessContrast">) {
    case "levels": {
      const inputBlack = read.number("inputBlack", 0, 254), inputWhite = read.number("inputWhite", 1, 255);
      if (inputWhite <= inputBlack) return fail("inputWhite");
      return { kind: "levels", channel: read.channel(), inputBlack, inputWhite, gamma: read.number("gamma", 10, 999), outputBlack: read.number("outputBlack", 0, 255), outputWhite: read.number("outputWhite", 0, 255) };
    }
    case "curves": return { kind: "curves", channel: read.channel(), points: read.points() };
    case "hueSaturation": return { kind: "hueSaturation", hue: read.number("hue", -180, 180), saturation: read.number("saturation", -100, 100), lightness: read.number("lightness", -100, 100) };
    case "colorBalance": return { kind: "colorBalance", shadows: read.balance("shadows"), midtones: read.balance("midtones"), highlights: read.balance("highlights"), preserveLuminosity: read.flag("preserveLuminosity") };
    case "threshold": return { kind: "threshold", level: read.number("level", 0, 255) };
    case "posterize": return { kind: "posterize", levels: read.number("levels", 2, 256) };
    case "noise": return { kind: "noise", seed: read.number("seed", 0, 0xffffffff), amount: read.number("amount", 0, 255), distribution: read.choice("distribution", ["uniform", "gaussian"]), monochrome: read.flag("monochrome") };
    case "exposure": return { kind: "exposure", exposure: read.number("exposure", -500, 500), offset: read.number("offset", -500, 500), gamma: read.number("gamma", 10, 999) };
    case "vibrance": return { kind: "vibrance", vibrance: read.number("vibrance", -100, 100), saturation: read.number("saturation", -100, 100) };
    case "lut": return { kind: "lut", ...cubeTable(read.read("cube")), amount: read.number("amount", 0, 100) };
  }
}

/** ☀️ The slope and intercept, on the unit range, of `brightnessContrast`. */
export function brightnessContrastLine(params: Readonly<Record<string, unknown>>): { slope: number; intercept: number } {
  const read = (name: string): number => {
    const value = Object.hasOwn(params, name) ? params[name] : 0;
    return typeof value === "number" && value >= -1 && value <= 1 ? value : fail(name);
  };
  const slope = 2 ** (read("contrast") * 4);
  return { slope, intercept: (read("brightness") - 0.5) * slope + 0.5 };
}
