/** 🏭️ Writes the adjust fixture from the TypeScript twin; the tests check the same bytes against `sharp`. Run: `bun <this file>`. */
import { join } from "node:path";

const root = join(import.meta.dir, "../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🎛️adjust");
const { applyEffect, BrushJob, SmudgeStroke, cloneSource } = await import(join(root, "🟦️.ts"));

const width = 24, height = 16;
const image = new Uint8Array(width * height * 4);
const palette = [[0, 0, 0], [255, 255, 255], [128, 128, 128], [255, 0, 0], [0, 255, 0], [0, 0, 255], [255, 255, 0], [0, 255, 255], [255, 0, 255], [200, 120, 40], [12, 90, 200], [250, 250, 251]];
for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
  const at = (y * width + x) * 4;
  const color = y < 2 ? palette[x % palette.length]! : y < 4 ? [x * 11, x * 11, x * 11] : [(x * 11) % 256, (y * 17 + x * 3) % 256, (x * y * 7) % 256];
  const alpha = y === 14 ? 0 : y === 15 ? 128 : y === 13 ? x * 11 : 255;
  image.set([...color, alpha], at);
}
const hex = (bytes: Uint8Array) => Buffer.from(bytes).toString("hex");
const rect = { x: 0, y: 0, width, height };

const effects = [
  ["levels linear", { kind: "levels", channel: "rgb", inputBlack: 20, inputWhite: 230, gamma: 100, outputBlack: 0, outputWhite: 255 }],
  ["levels gamma red", { kind: "levels", channel: "red", inputBlack: 10, inputWhite: 240, gamma: 220, outputBlack: 30, outputWhite: 200 }],
  ["levels reversed output", { kind: "levels", channel: "rgb", inputBlack: 0, inputWhite: 255, gamma: 45, outputBlack: 255, outputWhite: 0 }],
  ["curves line", { kind: "curves", channel: "rgb", points: [[0, 20], [255, 235]] }],
  ["curves s", { kind: "curves", channel: "rgb", points: [[0, 0], [64, 40], [128, 128], [192, 215], [255, 255]] }],
  ["curves blue peak", { kind: "curves", channel: "blue", points: [[16, 10], [100, 240], [180, 30], [240, 250]] }],
  ["hue rotation", { kind: "hueSaturation", hue: 120, saturation: 0, lightness: 0 }],
  ["hue saturation lightness", { kind: "hueSaturation", hue: -47, saturation: 35, lightness: -20 }],
  ["desaturate lighten", { kind: "hueSaturation", hue: 0, saturation: -100, lightness: 40 }],
  ["colour balance", { kind: "colorBalance", shadows: [40, -30, 0], midtones: [0, 25, -60], highlights: [-20, 0, 50], preserveLuminosity: false }],
  ["colour balance luminosity", { kind: "colorBalance", shadows: [40, -30, 0], midtones: [0, 25, -60], highlights: [-20, 0, 50], preserveLuminosity: true }],
  ["threshold", { kind: "threshold", level: 128 }],
  ["posterize", { kind: "posterize", levels: 5 }],
  ["noise uniform", { kind: "noise", seed: 3000000001, amount: 40, distribution: "uniform", monochrome: false }],
  ["noise gaussian mono", { kind: "noise", seed: 7, amount: 25, distribution: "gaussian", monochrome: true }],
  ["gradient linear", { kind: "gradient", shape: "linear", start: [2, 1], end: [22, 9], stops: [{ at: 0, color: [255, 0, 0, 255] }, { at: 32768, color: [0, 255, 0, 255] }, { at: 65536, color: [0, 0, 255, 255] }], dither: false, opacity: 255 }],
  ["gradient radial dithered", { kind: "gradient", shape: "radial", start: [12, 8], end: [23, 8], stops: [{ at: 8192, color: [250, 200, 10, 255] }, { at: 49152, color: [20, 40, 90, 0] }], dither: true, opacity: 200 }],
] as const;

const whole = [[0, 0], [width * 16, height * 16]];
const strokes = [
  ["clone", { kind: "clone", offset: [-6, 3] }, { points: [[96, 96], [320, 160]], size: 112, hardness: 128, strength: 230 }],
  ["dodge midtones", { kind: "dodge", range: "midtones" }, { points: [[40, 60], [340, 200]], size: 160, hardness: 100, strength: 180 }],
  ["burn shadows", { kind: "burn", range: "shadows" }, { points: [[340, 40], [40, 220], [200, 220]], size: 96, hardness: 255, strength: 255 }],
  ["burn highlights", { kind: "burn", range: "highlights" }, { points: whole, size: 16384, hardness: 255, strength: 128 }],
  ["smudge", { kind: "smudge" }, { points: [[48, 128], [330, 128], [330, 40]], size: 128, hardness: 128, strength: 200 }],
] as const;

const paint = (retouch: any, stroke: any) => {
  if (retouch.kind !== "smudge") {
    let source: Uint8Array | undefined;
    if (retouch.kind === "clone") {
      const from = cloneSource(rect, retouch.offset);
      source = new Uint8Array(image.length);
      for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
        const sx = from.x + x, sy = from.y + y;
        if (sx >= 0 && sy >= 0 && sx < width && sy < height) source.set(image.subarray((sy * width + sx) * 4, (sy * width + sx) * 4 + 4), (y * width + x) * 4);
      }
    }
    const job = new BrushJob(retouch, stroke, { width, height }, rect, image, source);
    while (!job.advance(97).done);
    return job.result();
  }
  const pixels = image.slice();
  const smudge = new SmudgeStroke(stroke, { width, height });
  for (let step = 0; step < smudge.steps; step++) {
    const window = smudge.window(step);
    if (!window) continue;
    const part = new Uint8Array(window.width * window.height * 4);
    for (let row = 0; row < window.height; row++) part.set(pixels.subarray(((window.y + row) * width + window.x) * 4, ((window.y + row) * width + window.x + window.width) * 4), row * window.width * 4);
    smudge.apply(step, part);
    for (let row = 0; row < window.height; row++) pixels.set(part.subarray(row * window.width * 4, (row + 1) * window.width * 4), ((window.y + row) * width + window.x) * 4);
  }
  return pixels;
};

const selection = Uint8Array.from({ length: width * height }, (_, at) => ((at % width) * 12) % 256);
const fixture = {
  image: { width, height, pixels: hex(image) },
  selection: hex(selection),
  effects: effects.map(([name, effect]) => ({ name, effect, expected: hex(applyEffect(effect, rect, image)), selected: hex(applyEffect(effect, rect, image, selection)) })),
  strokes: strokes.map(([name, retouch, stroke]) => ({ name, retouch, stroke, expected: hex(paint(retouch, stroke)) })),
};
const line = (value: unknown) => JSON.stringify(value);
await Bun.write(join(root, "🧪️tests/🧫️fixtures/🔣️.json"), `{\n"image": ${line(fixture.image)},\n"selection": ${line(fixture.selection)},\n"effects": [\n${fixture.effects.map(line).join(",\n")}\n],\n"strokes": [\n${fixture.strokes.map(line).join(",\n")}\n]\n}\n`);
