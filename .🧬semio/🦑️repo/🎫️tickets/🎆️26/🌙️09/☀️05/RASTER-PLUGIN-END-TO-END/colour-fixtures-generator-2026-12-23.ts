/** 🧫️ Prints the colour, retouch, gradient, pencil and effect-filter fixtures from the TypeScript twins; the `sharp` tests judge them. */
import { resolve } from "node:path";
import { mkdirSync, writeFileSync } from "node:fs";
import { effectFromParams, runRasterKernel, type RasterKernelIntent } from "../../../../../../../✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🖌️pixels/🧮️kernel-job/🟦️.ts";
import { paintAlphaStroke, paintStroke } from "../../../../../../../🧰️framework/🔨️modules/🔲️pixels/✍️editing/🟦️.ts";

const root = resolve(import.meta.dir, "../../../../../../..");
const mutations = resolve(root, "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations");
const width = 8, height = 4, count = width * height;
type Span = { start: number; length: number; coverage: number };
type Rgb = (x: number, y: number) => number[];

const image = (color: Rgb) => Uint8Array.from({ length: count * 4 }, (_, i) => {
  const x = (i >> 2) % width, y = Math.floor((i >> 2) / width);
  return i % 4 === 3 ? 255 : color(x, y)[i % 4]!;
});
const textured = image((x, y) => [20 + 24 * x + 3 * y, 200 - 17 * x - 9 * y, (x * 61 + y * 37) % 256]);
const greys = image((x, y) => Array(3).fill((y * width + x) * 8) as number[]);
const halves = image((x, y) => (x < 4 ? [[30, 60, 90], [40, 62, 96], [50, 64, 102], [60, 66, 108]][x]!.map((v) => v + 4 * y) : [120, 130, 140]));
const flat = image(() => [40, 90, 160]);
const white = image(() => [255, 255, 255]);
const top: Span[] = [{ start: 0, length: 16, coverage: 255 }];
const covered = (spans: Span[] | null) => {
  if (!spans) return undefined;
  const mask = new Uint8Array(count);
  for (const { start, length, coverage } of spans) mask.fill(coverage, start, start + length);
  return mask;
};

function changed(source: Uint8Array, expected: Uint8Array) {
  const at = [...source.keys()].filter((i) => source[i] !== expected[i]).map((i) => i >> 2);
  if (!at.length) throw new Error("a case must change its image");
  const xs = at.map((i) => i % width), ys = at.map((i) => Math.floor(i / width));
  const x = Math.min(...xs), y = Math.min(...ys);
  return { x, y, width: Math.max(...xs) - x + 1, height: Math.max(...ys) - y + 1 };
}

const applied = (name: string, target: string, mutation: object, source: Uint8Array, expected: Uint8Array) => ({ name, target, mutation, source: [...source], expected: [...expected], undo: changed(source, expected) });
const refused = (name: string, mutation: object, code: string) => ({ name, mutation, refused: code });
const write = (path: string, cases: object[]) => {
  mkdirSync(resolve(path, ".."), { recursive: true });
  writeFileSync(path, `{\n  "width": ${width},\n  "height": ${height},\n  "cases": [\n${cases.map((entry) => `    ${JSON.stringify(entry)}`).join(",\n")}\n  ]\n}\n`);
};

const stops = [{ at: 0, color: [0, 0, 0, 255] }, { at: 65536, color: [255, 255, 255, 255] }];
const gradient = (target: "pixels" | "mask", shape: "linear" | "radial", opacity: number, selection: Span[] | null) => ({ mutation: "gradientFill", layerId: "paint", target, gradient: { shape, start: shape === "linear" ? [0, 0] : [4, 2], end: [8, shape === "linear" ? 0 : 2], stops, dither: false, opacity }, selection });
const fill = (name: string, mutation: ReturnType<typeof gradient>, source: Uint8Array) => {
  const intent: RasterKernelIntent = { kind: mutation.target === "mask" ? "maskGradient" : "effect", effect: { kind: "gradient", ...mutation.gradient } as never };
  return applied(name, mutation.target, mutation, source, runRasterKernel(intent, width, height, source, covered(mutation.selection)));
};
write(resolve(mutations, "🌈️gradient-fill/🧪️tests/🔣️.json"), [
  fill("linear", gradient("pixels", "linear", 255, null), textured),
  fill("radial", gradient("pixels", "radial", 255, null), textured),
  fill("translucent-selected", gradient("pixels", "linear", 128, top), flat),
  fill("mask", gradient("mask", "linear", 255, null), white),
  refused("locked", gradient("pixels", "linear", 255, null), "mutation.target-mismatch"),
]);

const retouch = (kind: string, points: number[][], size: number, strength: number, offset = [0, 0], selection: Span[] | null = null) => ({ mutation: "retouchStroke", layerId: "paint", retouch: { kind, offset, range: "all" }, stroke: { points, size, hardness: 255, strength }, selection });
const retouched = (name: string, mutation: ReturnType<typeof retouch>, source: Uint8Array) => {
  const { kind, offset, range } = mutation.retouch;
  const intent = { kind: "retouch", retouch: kind === "clone" || kind === "heal" ? { kind, offset } : kind === "smudge" ? { kind } : { kind, range }, stroke: mutation.stroke } as unknown as RasterKernelIntent;
  return applied(name, "pixels", mutation, source, runRasterKernel(intent, width, height, source, covered(mutation.selection)));
};
const everywhere = [[64, 32]];
write(resolve(mutations, "🖌️retouch-stroke/🧪️tests/🔣️.json"), [
  retouched("clone", retouch("clone", everywhere, 16384, 255, [2, -1]), textured),
  retouched("clone-selected", retouch("clone", everywhere, 16384, 255, [2, 1], top), textured),
  retouched("heal", retouch("heal", everywhere, 16384, 255, [-4, 0]), halves),
  retouched("smudge", retouch("smudge", [[0, 32], [64, 32]], 512, 255), textured),
  retouched("dodge", retouch("dodge", everywhere, 16384, 128), textured),
  retouched("burn-selected", retouch("burn", everywhere, 16384, 128, [0, 0], top), textured),
  refused("locked", retouch("dodge", everywhere, 16384, 128), "mutation.target-mismatch"),
]);

const filtered = (name: string, filter: string, params: Record<string, unknown>, source: Uint8Array, selection: Span[] | null) => {
  const mutation = { mutation: "applyFilter", layerId: "paint", filter, params, selection };
  return applied(name, "pixels", mutation, source, runRasterKernel({ kind: "effect", effect: effectFromParams(filter, params) }, width, height, source, covered(selection)));
};
const filters: [string, string, Record<string, unknown>, Uint8Array][] = [
  ["levels", "levels", { inputWhite: 204 }, textured],
  ["curves", "curves", { points: [[0, 255], [255, 0]] }, textured],
  ["hue-saturation", "hueSaturation", { hue: 120 }, textured],
  ["color-balance", "colorBalance", { shadows: [20, 0, -20], midtones: [20, 0, -20], highlights: [20, 0, -20], preserveLuminosity: false }, textured],
  ["threshold", "threshold", { level: 100 }, greys],
  ["posterize", "posterize", { levels: 2 }, textured],
  ["noise", "noise", { seed: 7, amount: 12, monochrome: true }, textured],
];
write(resolve(mutations, "🌈️apply-filter/🧪️tests/🎛️effects/🔣️.json"), [
  ...filters.flatMap(([name, filter, params, source]) => [filtered(name, filter, params, source, null), filtered(`${name}-selected`, filter, params, source, top)]),
  refused("locked", { mutation: "applyFilter", layerId: "paint", filter: "threshold", params: {}, selection: null }, "mutation.target-mismatch"),
]);

const stroke = (target: "pixels" | "mask", size: number, points: number[][], color: number[], selection: Span[] | null = null) => ({ mutation: "paintStroke", layerId: "paint", target, tool: "brush", brush: { size, hardness: 1, opacity: 1, color }, points: points.map(([x, y]) => ({ x, y })), selection, split: null });
const pencil = async (name: string, mutation: ReturnType<typeof stroke>) => {
  const points = mutation.points.map(({ x, y }) => [x, y] as [number, number]);
  const { size, opacity, hardness, color } = mutation.brush;
  const bytes = color.map((channel) => Math.round(channel * 255)) as [number, number, number, number];
  const options = { selection: covered(mutation.selection) };
  const canvas = { width, height, pixels: white };
  const result = mutation.target === "mask" ? await paintAlphaStroke(canvas, points, { size, opacity, hardness, alpha: bytes[0] }, options) : await paintStroke(canvas, points, { size, opacity, hardness, color: bytes }, options);
  return applied(name, mutation.target, mutation, white, result.pixels);
};
write(resolve(mutations, "🖌️paint-stroke/🧪️tests/✏️pencil/🔣️.json"), [
  await pencil("bar", stroke("pixels", 2, [[2, 2], [6, 2]], [1, 0, 0, 1])),
  await pencil("disc", stroke("pixels", 3, [[4, 2]], [0, 0, 1, 1])),
  await pencil("diagonal", stroke("pixels", 1.5, [[0.5, 0.5], [7.5, 3.5]], [0, 0, 0, 1])),
  await pencil("selected", stroke("pixels", 2, [[2, 2], [6, 2]], [1, 0, 0, 1], top)),
  await pencil("mask", stroke("mask", 2, [[2, 2], [6, 2]], [0, 0, 0, 1])),
  refused("locked", stroke("pixels", 2, [[2, 2], [6, 2]], [1, 0, 0, 1]), "mutation.target-mismatch"),
]);
