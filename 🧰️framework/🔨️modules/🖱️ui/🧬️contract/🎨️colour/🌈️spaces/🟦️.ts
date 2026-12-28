/** 🌈️ Colour models over sRGB in 0..1: channel tables, conversions, typed text and gamut; twin of the Rust module. Formulas and matrices: <https://www.w3.org/TR/css-color-4/#color-conversion-code>. */
import { parseUiColorHex } from "../../🧩️component/🟦️.ts";

/** 📏️ The longest typed colour that is read. */
export const COLOUR_TEXT_LIMIT = 128;
/** 🚧️ A colour is in gamut when clipping moves no channel further than half an 8-bit step. */
export const GAMUT_TOLERANCE = 0.5 / 255;
const GREY = 1e-9;

export type Rgb = readonly [number, number, number];

/** 🌈️ A colour model. CMYK is the naive device formula `1 - (1 - ink)(1 - black)`: it is not colour managed and no print profile is applied. Lab is CIE Lab under D50 as CSS `lab()`. */
export type ColourModel = "rgb" | "hsl" | "hsb" | "hwb" | "cmyk" | "lab" | "oklch";

/** 🎚️ One field of a model: its value range, step, printed decimals and whether it wraps (a hue). */
export interface ColourChannel {
  readonly id: string;
  readonly minimum: number;
  readonly maximum: number;
  readonly step: number;
  readonly decimals: number;
  readonly wrap: boolean;
}

const channel = (id: string, minimum: number, maximum: number, step: number, decimals: number): ColourChannel => ({ id, minimum, maximum, step, decimals, wrap: false });
const hue = (decimals: number): ColourChannel => ({ id: "h", minimum: 0, maximum: 360, step: 1, decimals, wrap: true });

/** 🎚️ The fields a picker builds for each model, in value order. */
export const COLOUR_CHANNELS: Readonly<Record<ColourModel, readonly ColourChannel[]>> = {
  rgb: [channel("r", 0, 255, 1, 0), channel("g", 0, 255, 1, 0), channel("b", 0, 255, 1, 0)],
  hsl: [hue(1), channel("s", 0, 100, 1, 1), channel("l", 0, 100, 1, 1)],
  hsb: [hue(1), channel("s", 0, 100, 1, 1), channel("b", 0, 100, 1, 1)],
  hwb: [hue(1), channel("w", 0, 100, 1, 1), channel("b", 0, 100, 1, 1)],
  cmyk: [channel("c", 0, 100, 1, 1), channel("m", 0, 100, 1, 1), channel("y", 0, 100, 1, 1), channel("k", 0, 100, 1, 1)],
  lab: [channel("l", 0, 100, 1, 2), channel("a", -125, 125, 1, 2), channel("b", -125, 125, 1, 2)],
  oklch: [channel("l", 0, 1, 0.01, 4), channel("c", 0, 0.4, 0.005, 4), hue(2)],
};

/** 🚧️ An sRGB colour clipped channel by channel into 0..1, and whether it already was inside (within `GAMUT_TOLERANCE`). */
export interface GamutColour {
  readonly rgb: Rgb;
  readonly inGamut: boolean;
}

/** 📝️ A colour read from text: the model and its field values, alpha, and the clipped sRGB. */
export interface ParsedColour extends GamutColour {
  readonly model: ColourModel;
  readonly values: readonly number[];
  readonly alpha: number;
}

/** ⛔️ Why typed text is no colour. */
export type ColourRefusal = "empty" | "tooLong" | "syntax" | "function";

const clamp = (value: number, minimum: number, maximum: number): number => Math.min(maximum, Math.max(minimum, value));
const wrapped = (value: number, turn: number): number => (((value % turn) + turn) % turn) + 0;
const triple = (values: readonly number[], map: (value: number) => number): [number, number, number] => [map(values[0]!), map(values[1]!), map(values[2]!)];

/** 💡️ The linear-light value of an sRGB component, sign preserving outside 0..1. */
export function linearChannel(value: number): number {
  const magnitude = Math.abs(value);
  return magnitude <= 0.04045 ? value / 12.92 : Math.sign(value) * ((magnitude + 0.055) / 1.055) ** 2.4;
}

/** 💡️ The inverse of `linearChannel`. */
export function encodedChannel(value: number): number {
  const magnitude = Math.abs(value);
  return magnitude <= 0.0031308 ? value * 12.92 : Math.sign(value) * (1.055 * magnitude ** (1 / 2.4) - 0.055);
}

type Matrix = readonly (readonly [number, number, number])[];
const D50 = [0.3457 / 0.3585, 1, (1 - 0.3457 - 0.3585) / 0.3585] as const;
const D50_TO_D65: Matrix = [[0.955473421488075, -0.02309845494876471, 0.06325924320057072], [-0.0283697093338637, 1.0099953980813041, 0.021041441191917323], [0.012314014864481998, -0.020507649298898964, 1.330365926242124]];
const D65_TO_D50: Matrix = [[1.0479297925449969, 0.022946870601609652, -0.05019226628920524], [0.02962780877005599, 0.9904344267538799, -0.017073799063418826], [-0.009243040646204504, 0.015055191490298152, 0.7518742814281371]];
const RGB_TO_XYZ: Matrix = [[506752 / 1228815, 87881 / 245763, 12673 / 70218], [87098 / 409605, 175762 / 245763, 12673 / 175545], [7918 / 409605, 87881 / 737289, 1001167 / 1053270]];
const XYZ_TO_RGB: Matrix = [[12831 / 3959, -329 / 214, -1974 / 3959], [-851781 / 878810, 1648619 / 878810, 36519 / 878810], [705 / 12673, -2585 / 12673, 705 / 667]];
const XYZ_TO_LMS: Matrix = [[0.819022437996703, 0.3619062600528904, -0.1288737815209879], [0.0329836539323885, 0.9292868615863434, 0.0361446663506424], [0.0481771893596242, 0.2642395317527308, 0.6335478284694309]];
const LMS_TO_XYZ: Matrix = [[1.2268798758459243, -0.5578149944602171, 0.2813910456659647], [-0.0405757452148008, 1.112286803280317, -0.0717110580655164], [-0.0763729366746601, -0.4214933324022432, 1.5869240198367816]];
const OKLAB_TO_LMS: Matrix = [[1, 0.3963377773761749, 0.2158037573099136], [1, -0.1055613458156586, -0.0638541728258133], [1, -0.0894841775298119, -1.2914855480194092]];
const LMS_TO_OKLAB: Matrix = [[0.210454268309314, 0.7936177747023054, -0.0040720430116193], [1.9779985324311684, -2.42859224204858, 0.450593709617411], [0.0259040424655478, 0.7827717124575296, -0.8086757549230774]];

const multiply = (matrix: Matrix, vector: Rgb): [number, number, number] => triple([0, 1, 2], row => matrix[row]![0] * vector[0] + matrix[row]![1] * vector[1] + matrix[row]![2] * vector[2]);

function rgbToLab(rgb: Rgb): [number, number, number] {
  const xyz = multiply(D65_TO_D50, multiply(RGB_TO_XYZ, triple(rgb, linearChannel)));
  const f = (value: number): number => (value > 216 / 24389 ? Math.cbrt(value) : ((value * 24389) / 27 + 16) / 116);
  const [x, y, z] = triple([0, 1, 2], index => f(xyz[index]! / D50[index]!));
  return [116 * y - 16, 500 * (x - y), 200 * (y - z)];
}

function labToRgb([l, a, b]: Rgb): [number, number, number] {
  const y = (l + 16) / 116;
  const x = a / 500 + y;
  const z = y - b / 200;
  const inverse = (f: number): number => (f ** 3 > 216 / 24389 ? f ** 3 : ((116 * f - 16) * 27) / 24389);
  const luma = l > 8 ? y ** 3 : (l * 27) / 24389;
  return triple(multiply(XYZ_TO_RGB, multiply(D50_TO_D65, [inverse(x) * D50[0], luma * D50[1], inverse(z) * D50[2]])), encodedChannel);
}

function rgbToOklch(rgb: Rgb): [number, number, number] {
  const lms = multiply(XYZ_TO_LMS, multiply(RGB_TO_XYZ, triple(rgb, linearChannel)));
  const [l, a, b] = multiply(LMS_TO_OKLAB, triple(lms, Math.cbrt));
  return [l, Math.hypot(a, b), wrapped((Math.atan2(b, a) * 180) / Math.PI, 360)];
}

function oklchToRgb([l, c, h]: Rgb): [number, number, number] {
  const radians = (h * Math.PI) / 180;
  const lms = triple(multiply(OKLAB_TO_LMS, [l, c * Math.cos(radians), c * Math.sin(radians)]), value => value ** 3);
  return triple(multiply(XYZ_TO_RGB, multiply(LMS_TO_XYZ, lms)), encodedChannel);
}

function hexagonHue([r, g, b]: Rgb): number {
  const maximum = Math.max(r, g, b);
  const delta = maximum - Math.min(r, g, b);
  const sector = maximum === r ? (g - b) / delta : maximum === g ? (b - r) / delta + 2 : (r - g) / delta + 4;
  return wrapped(sector * 60, 360);
}

function hslToRgb(h: number, s: number, l: number): [number, number, number] {
  const amplitude = s * Math.min(l, 1 - l);
  return triple([0, 8, 4], offset => {
    const k = (offset + h / 30) % 12;
    return l - amplitude * Math.max(-1, Math.min(k - 3, 9 - k, 1));
  });
}

function hsbToRgb(h: number, s: number, v: number): [number, number, number] {
  return triple([5, 3, 1], offset => {
    const k = (offset + h / 60) % 6;
    return v - v * s * Math.max(0, Math.min(k, 4 - k, 1));
  });
}

/** ✂️ One field value made usable: a hue wraps, Lab `a`/`b` and OKLCH chroma may exceed the field range (bounded at 512 and 10), the rest clamps; non-finite is 0. */
function limited(model: ColourModel, field: ColourChannel, value: number): number {
  const finite = Number.isFinite(value) ? value : 0;
  if (field.wrap) return wrapped(finite, field.maximum) % field.maximum;
  if (model === "lab" && field.id !== "l") return clamp(finite, -512, 512);
  if (model === "oklch" && field.id === "c") return clamp(finite, 0, 10);
  return clamp(finite, field.minimum, field.maximum);
}

/** 🔀️ The field values of `rgb` in `model`. What `rgb` cannot determine is kept from `previous` (values of the same model, 0 without it): the hue of a grey, the saturation at black (HSL and HSB) and at white (HSL), and the inks of CMYK black. */
export function fromRgb(model: ColourModel, rgb: Rgb, previous?: readonly number[]): number[] {
  const source = triple(rgb, value => (Number.isFinite(value) ? clamp(value, 0, 1) : 0));
  const kept = (index: number): number => (previous?.[index] === undefined ? 0 : limited(model, COLOUR_CHANNELS[model][index]!, previous[index]!));
  const maximum = Math.max(...source);
  const minimum = Math.min(...source);
  const grey = maximum - minimum < GREY;
  const black = maximum < GREY;
  const turn = (index: number): number => (grey ? kept(index) : hexagonHue(source));
  switch (model) {
    case "rgb":
      return source.map(value => value * 255);
    case "hsl": {
      const lightness = (maximum + minimum) / 2;
      const saturation = black || minimum > 1 - GREY ? kept(1) : grey ? 0 : (100 * (maximum - minimum)) / (1 - Math.abs(2 * lightness - 1));
      return [turn(0), saturation, lightness * 100];
    }
    case "hsb":
      return [turn(0), black ? kept(1) : (100 * (maximum - minimum)) / maximum, maximum * 100];
    case "hwb":
      return [turn(0), minimum * 100, (1 - maximum) * 100];
    case "cmyk":
      return [...source.map((value, index) => (black ? kept(index) : (100 * (maximum - value)) / maximum)), (1 - maximum) * 100];
    case "lab": {
      const [l, a, b] = rgbToLab(source);
      return grey ? [l, 0, 0] : [l, a, b];
    }
    case "oklch": {
      const [l, c, h] = rgbToOklch(source);
      return grey ? [l, 0, kept(2)] : [l, c, h];
    }
  }
}

/** 🔀️ The sRGB of field values in `model` (missing fields are 0), clipped per channel. */
export function toRgb(model: ColourModel, values: readonly number[]): GamutColour {
  const v = COLOUR_CHANNELS[model].map((field, index) => limited(model, field, values[index] ?? 0));
  const raw = ((): [number, number, number] => {
    switch (model) {
      case "rgb":
        return triple(v, value => value / 255);
      case "hsl":
        return hslToRgb(v[0]!, v[1]! / 100, v[2]! / 100);
      case "hsb":
        return hsbToRgb(v[0]!, v[1]! / 100, v[2]! / 100);
      case "hwb": {
        const white = v[1]! / 100;
        const black = v[2]! / 100;
        if (white + black >= 1) return triple([0, 0, 0], () => white / (white + black));
        return triple(hsbToRgb(v[0]!, 1, 1), value => value * (1 - white - black) + white);
      }
      case "cmyk":
        return triple(v, value => (1 - value / 100) * (1 - v[3]! / 100));
      case "lab":
        return labToRgb([v[0]!, v[1]!, v[2]!]);
      case "oklch":
        return oklchToRgb([v[0]!, v[1]!, v[2]!]);
    }
  })();
  return { rgb: triple(raw, value => clamp(value, 0, 1)), inGamut: raw.every(value => value >= -GAMUT_TOLERANCE && value <= 1 + GAMUT_TOLERANCE) };
}

function numeric(word: string): number | null {
  if (!/^[+-]?(\d+(\.\d+)?|\.\d+)(e[+-]?\d+)?$/.test(word)) return null;
  const value = Number(word);
  return Number.isFinite(value) ? value : null;
}

function alphaValue(word: string): number | null {
  const percent = word.endsWith("%");
  const value = numeric(percent ? word.slice(0, -1) : word);
  return value === null ? null : clamp(percent ? value / 100 : value, 0, 1);
}

function fieldValue(field: ColourChannel, word: string): number | null {
  if (field.wrap) {
    for (const [unit, degrees] of [["deg", 1], ["grad", 0.9], ["rad", 180 / Math.PI], ["turn", 360]] as const) {
      if (!word.endsWith(unit)) continue;
      const amount = numeric(word.slice(0, -unit.length));
      return amount === null ? null : amount * degrees;
    }
    return numeric(word);
  }
  if (!word.endsWith("%")) return numeric(word);
  const percent = numeric(word.slice(0, -1));
  return percent === null ? null : (percent / 100) * field.maximum;
}

const words = (text: string): string[] => text.split(/\s+/).filter(Boolean);

/** 📝️ Reads hex (3, 4, 6 or 8 digits, `#` optional) or `rgb()`, `hsl()`, `hsb()`, `hwb()`, `cmyk()`, `lab()`, `oklch()` with spaces and `/ alpha` or with commas. `%` is of the field's maximum, hues take `deg`, `grad`, `rad` or `turn`, out-of-range fields clamp as in CSS. */
export function parseColour(input: string): ParsedColour | { readonly refusal: ColourRefusal } {
  if (input.length > COLOUR_TEXT_LIMIT * 2 || [...input].length > COLOUR_TEXT_LIMIT) return { refusal: "tooLong" };
  const text = input.trim().toLowerCase();
  if (text === "") return { refusal: "empty" };
  const hex = parseUiColorHex(text);
  if (hex) {
    const rgb: Rgb = [hex[0], hex[1], hex[2]];
    return { model: "rgb", values: rgb.map(value => value * 255), alpha: hex[3], rgb, inGamut: true };
  }
  const open = text.indexOf("(");
  if (open < 0 || !text.endsWith(")")) return { refusal: "syntax" };
  const name = text.slice(0, open);
  const model = name === "rgba" ? "rgb" : name === "hsla" ? "hsl" : Object.hasOwn(COLOUR_CHANNELS, name) ? (name as ColourModel) : null;
  if (model === null) return { refusal: "function" };
  const body = text.slice(open + 1, -1);
  const fields = COLOUR_CHANNELS[model];
  let parts: string[];
  let alphaWord: string | undefined;
  if (body.includes(",")) {
    parts = body.split(",").map(part => part.trim());
    alphaWord = parts.length === fields.length + 1 ? parts.pop() : undefined;
  } else {
    const slash = body.indexOf("/");
    parts = words(slash < 0 ? body : body.slice(0, slash));
    alphaWord = slash < 0 ? undefined : body.slice(slash + 1).trim();
  }
  if (parts.length !== fields.length) return { refusal: "syntax" };
  const values: number[] = [];
  for (const [index, field] of fields.entries()) {
    const value = fieldValue(field, parts[index]!);
    if (value === null) return { refusal: "syntax" };
    values.push(limited(model, field, value));
  }
  const alpha = alphaWord === undefined ? 1 : alphaValue(alphaWord);
  if (alpha === null) return { refusal: "syntax" };
  return { model, values, alpha, ...toRgb(model, values) };
}

function printed(value: number, decimals: number): number {
  const scale = 10 ** decimals;
  return (Math.sign(value) * Math.round(Math.abs(value) * scale)) / scale + 0;
}

/** 🖨️ Field values as CSS-style text, rounded to each field's decimals, `/ alpha` only below 1. */
export function formatColour(model: ColourModel, values: readonly number[], alpha: number): string {
  const percent = model === "hsl" || model === "hsb" || model === "hwb" || model === "cmyk";
  const parts = COLOUR_CHANNELS[model].map((field, index) => {
    let value = printed(limited(model, field, values[index] ?? 0), field.decimals);
    if (field.wrap && value >= field.maximum) value -= field.maximum;
    return percent && !field.wrap ? `${value}%` : `${value}`;
  });
  const opacity = printed(Number.isFinite(alpha) ? clamp(alpha, 0, 1) : 1, 3);
  return `${model}(${parts.join(" ")}${opacity < 1 ? ` / ${opacity}` : ""})`;
}
