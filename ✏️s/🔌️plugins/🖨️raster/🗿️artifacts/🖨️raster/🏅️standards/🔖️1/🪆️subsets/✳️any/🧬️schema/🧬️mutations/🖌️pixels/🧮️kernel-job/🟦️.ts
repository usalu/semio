/** 🧮️ The TypeScript twin of the one kernel pixel job (filter effects, gradient fills and retouch strokes) over a whole
 * RGBA8 image, and of the parser that turns a filter's parameter map into its pixel effect. */
import { parseCube } from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🎛️adjust/🧊️cube/🟦️.ts";
import {BrushJob,EffectJob,SmudgeStroke,applyEffect,brushReach,cloneSource,strokeRegion,type Effect,type Retouch,type Stroke} from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🎛️adjust/🟦️.ts";

export type RasterKernelIntent =
  | { kind: "effect"; effect: Effect }
  | { kind: "maskGradient"; effect: Effect }
  | { kind: "retouch"; retouch: Retouch; stroke: Stroke };

/** 🎛️ The filters that run as a pixel effect over the adjustment parameters of their kind. */
export const RASTER_EFFECT_FILTERS = ["levels", "curves", "hueSaturation", "colorBalance", "threshold", "posterize", "noise", "exposure", "vibrance", "lut"] as const;

const NAMES: Record<string, readonly string[]> = {
  levels: ["channel", "inputBlack", "inputWhite", "gamma", "outputBlack", "outputWhite"],
  curves: ["channel", "points"],
  hueSaturation: ["hue", "saturation", "lightness"],
  colorBalance: ["shadows", "midtones", "highlights", "preserveLuminosity"],
  threshold: ["level"],
  posterize: ["levels"],
  noise: ["seed", "amount", "distribution", "monochrome"],
  exposure: ["exposure", "offset", "gamma"],
  vibrance: ["vibrance", "saturation"],
  lut: ["cube", "amount"],
};

/** 🚦️ The pixel effect of one effect filter's parameters, an absent one at its default; throws on a kind that is no effect,
 * an unknown parameter and a value outside its range. */
export function effectFromParams(kind: string, params: Record<string, unknown>): Effect {
  const names = NAMES[kind];
  const fail = (field: string): never => { throw new TypeError(`Invalid ${field}`); };
  if (!names) return fail("kind");
  for (const name of Object.keys(params)) if (!names.includes(name)) fail(name);
  const number = (name: string, fallback: number, min: number, max: number): number => {
    const value = params[name] ?? fallback;
    return typeof value === "number" && Number.isInteger(value) && value >= min && value <= max ? value : fail(name);
  };
  const choice = <const T extends string>(name: string, values: readonly T[]): T => {
    const value = params[name] ?? values[0];
    return values.includes(value as T) ? value as T : fail(name);
  };
  const flag = (name: string, fallback: boolean): boolean => {
    const value = params[name] ?? fallback;
    return typeof value === "boolean" ? value : fail(name);
  };
  const balance = (name: string): [number, number, number] => {
    const value = params[name] ?? [0, 0, 0];
    return Array.isArray(value) && value.length === 3 && value.every((v) => Number.isInteger(v) && v >= -100 && v <= 100) ? [value[0], value[1], value[2]] : fail(name);
  };
  const channel = () => choice("channel", ["rgb", "red", "green", "blue"]);
  switch (kind) {
    case "levels": {
      const inputBlack = number("inputBlack", 0, 0, 254), inputWhite = number("inputWhite", 255, 1, 255);
      if (inputWhite <= inputBlack) fail("inputWhite");
      return { kind, channel: channel(), inputBlack, inputWhite, gamma: number("gamma", 100, 10, 999), outputBlack: number("outputBlack", 0, 0, 255), outputWhite: number("outputWhite", 255, 0, 255) };
    }
    case "curves": {
      const points = params.points ?? [[0, 0], [255, 255]];
      const valid = Array.isArray(points) && points.length >= 2 && points.length <= 16 && points.every((pair, index) => Array.isArray(pair) && pair.length === 2 && pair.every((v) => Number.isInteger(v) && v >= 0 && v <= 255) && (index === 0 || points[index - 1][0] < pair[0]));
      return valid ? { kind, channel: channel(), points: points as [number, number][] } : fail("points");
    }
    case "hueSaturation": return { kind, hue: number("hue", 0, -180, 180), saturation: number("saturation", 0, -100, 100), lightness: number("lightness", 0, -100, 100) };
    case "colorBalance": return { kind, shadows: balance("shadows"), midtones: balance("midtones"), highlights: balance("highlights"), preserveLuminosity: flag("preserveLuminosity", true) };
    case "threshold": return { kind, level: number("level", 128, 0, 255) };
    case "posterize": return { kind, levels: number("levels", 4, 2, 256) };
    case "exposure": return { kind, exposure: number("exposure", 0, -500, 500), offset: number("offset", 0, -500, 500), gamma: number("gamma", 100, 10, 999) };
    case "vibrance": return { kind, vibrance: number("vibrance", 0, -100, 100), saturation: number("saturation", 0, -100, 100) };
    case "lut": {
      const text = params.cube ?? "";
      const cube = text === "" ? { size: 2, table: Uint8Array.from({ length: 24 }, (_, at) => ((Math.floor(at / 3) >> at % 3) & 1) * 255) } : typeof text === "string" && new TextEncoder().encode(text).length <= 4096 ? parseCube(text) : fail("cube");
      return { kind, ...cube, amount: number("amount", 100, 0, 100) };
    }
    default: return { kind: "noise", seed: number("seed", 1, 0, 4294967295), amount: number("amount", 0, 0, 255), distribution: choice("distribution", ["uniform", "gaussian"]), monochrome: flag("monochrome", false) };
  }
}

type Rect = { x: number; y: number; width: number; height: number };

function cut(pixels: Uint8Array, width: number, height: number, channels: number, rect: Rect): Uint8Array {
  const window = new Uint8Array(rect.width * rect.height * channels);
  for (let row = 0; row < rect.height; row++) {
    const y = rect.y + row, from = Math.max(rect.x, 0), to = Math.min(rect.x + rect.width, width);
    if (y < 0 || y >= height || from >= to) continue;
    window.set(pixels.subarray((y * width + from) * channels, (y * width + to) * channels), (row * rect.width + from - rect.x) * channels);
  }
  return window;
}

function paste(pixels: Uint8Array, width: number, rect: Rect, window: Uint8Array): void {
  for (let row = 0; row < rect.height; row++) pixels.set(window.subarray(row * rect.width * 4, (row + 1) * rect.width * 4), ((rect.y + row) * width + rect.x) * 4);
}

/** ▶️ Runs one kernel intent over a `width × height` image, clipped to one coverage byte per pixel, and returns the changed
 * copy. */
export function runRasterKernel(intent: RasterKernelIntent, width: number, height: number, source: Uint8Array, selection?: Uint8Array): Uint8Array {
  if (source.length !== width * height * 4 || (selection && selection.length !== width * height)) throw new RangeError("Kernel samples do not match the image");
  const whole = { x: 0, y: 0, width, height };
  const pixels = source.slice();
  if (intent.kind === "effect") {
    const job = new EffectJob(intent.effect, whole, pixels, selection);
    while (!job.advance(65536).done);
    return job.result();
  }
  if (intent.kind === "maskGradient") {
    const colors = applyEffect(intent.effect, whole, new Uint8Array(source.length));
    for (let index = 0; index < width * height; index++) {
      const at = index * 4;
      const grey = Math.floor((2126 * colors[at]! + 7152 * colors[at + 1]! + 722 * colors[at + 2]! + 5000) / 10000);
      const weight = Math.floor((colors[at + 3]! * (selection ? selection[index]! : 255) + 127) / 255);
      pixels[at + 3] = Math.floor((pixels[at + 3]! * (255 - weight) + grey * weight + 127) / 255);
    }
    return pixels;
  }
  const { retouch, stroke } = intent;
  if (retouch.kind === "smudge") {
    const smudge = new SmudgeStroke(stroke, { width, height });
    for (let step = 0; step < smudge.steps; step++) {
      const rect = smudge.window(step);
      if (!rect) continue;
      const window = cut(pixels, width, height, 4, rect);
      smudge.apply(step, window, selection && cut(selection, width, height, 1, rect));
      paste(pixels, width, rect, window);
    }
    return pixels;
  }
  const rect = strokeRegion(stroke, width, height);
  if (!rect) return pixels;
  const reach = brushReach(retouch, stroke.size, { width, height }, rect);
  const sampled = retouch.kind === "clone" ? cut(pixels, width, height, 4, cloneSource(rect, retouch.offset))
    : retouch.kind === "heal" ? cut(pixels, width, height, 4, { x: reach.x + retouch.offset[0], y: reach.y + retouch.offset[1], width: reach.width, height: reach.height })
    : undefined;
  const job = new BrushJob(retouch, stroke, { width, height }, rect, cut(pixels, width, height, 4, reach), sampled, selection && cut(selection, width, height, 1, rect));
  while (!job.advance(65536).done);
  paste(pixels, width, rect, job.result());
  return pixels;
}
