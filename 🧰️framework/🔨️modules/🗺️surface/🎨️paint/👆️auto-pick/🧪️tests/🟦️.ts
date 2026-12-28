/** 🧪️ The shared auto-pick fixture against the TypeScript twin, with sharp's SVG rasterization of every candidate layer and
 * the shared compositor as independent oracles. */
import { describe, expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "../../🧪️tests/🧫️fixtures/👆️auto-pick/🔣️.json";
import { maskCoverage, RasterStackJob, type RasterStackLayer } from "../../../../🔲️pixels/🧩️compositing/🗂️layers/🟦️.ts";
import { multiply, type CompositeAffine } from "../../../../🔲️pixels/🧩️compositing/🟦️.ts";
import { autoSelectArmed, pickedSelection, pickLayer, resolveSelection, type PickHit, type PickImage, type PickLayer, type PickMask, type PickTransform } from "../🟦️.ts";

type Raw = { width: number; height: number; alpha?: number[]; gray?: number[] };
const images: Record<string, PickImage> = Object.fromEntries(Object.entries(fixture.images as unknown as Record<string, Raw>).map(([key, raw]) => [key, {
  width: raw.width, height: raw.height,
  pixels: Uint8Array.from((raw.alpha ?? raw.gray!).flatMap((value) => (raw.alpha ? [200, 40, 40, value] : [value, value, value, 255]))),
}]));
const window = fixture.window;
const IDENTITY: CompositeAffine = [1, 0, 0, 1, 0, 0];
const matrix = (value?: PickTransform): CompositeAffine => (value ? [value.a, value.b, value.c, value.d, value.x, value.y] : IDENTITY);
const extent = (layer: { width?: number | null; height?: number | null }, image: PickImage): [number, number] => [layer.width ?? image.width, layer.height ?? image.height];
const imageOf = (layer: PickLayer): PickImage | undefined => images[layer.imageKey ?? `layer:${layer.id}`];

function rects(image: PickImage, world: CompositeAffine, [width, height]: [number, number], paint: (offset: number) => string): string {
  const placement = multiply(world, [width / image.width, 0, 0, height / image.height, -width / 2, -height / 2]);
  const body = Array.from({ length: image.width * image.height }, (_, index) => `<rect x="${index % image.width}" y="${Math.floor(index / image.width)}" width="1" height="1" ${paint(index * 4)}/>`).join("");
  return `<g transform="matrix(${placement.join(" ")})">${body}</g>`;
}

type Scope = { defs: string[] };
const area = `x="${window.x}" y="${window.y}" width="${window.width}" height="${window.height}"`;
function masked(scope: Scope, content: string, invert: boolean): string {
  const id = `m${scope.defs.length}`;
  scope.defs.push(`<mask id="${id}" maskUnits="userSpaceOnUse" ${area} color-interpolation="sRGB">${invert ? `<rect ${area} fill="white"/>` : ""}${content}</mask>`);
  return `url(#${id})`;
}

function underMask(scope: Scope, body: string, mask: PickMask | null | undefined, parent: CompositeAffine, owner: CompositeAffine): string {
  if (!mask || mask.enabled === false) return body;
  if (mask.imageKey == null) return mask.invert ? "" : body;
  const image = images[mask.imageKey]!;
  const world = multiply(multiply(parent, mask.linked === false ? IDENTITY : owner), matrix(mask.transform));
  const content = rects(image, world, extent(mask, image), (at) => {
    const value = maskCoverage(image.pixels[at]!, image.pixels[at + 1]!, image.pixels[at + 2]!, image.pixels[at + 3]!);
    const shown = mask.invert ? 255 - value : value;
    return `fill="rgb(${shown},${shown},${shown})"`;
  });
  return `<g mask="${masked(scope, content, !!mask.invert)}">${body}</g>`;
}

/** 🎨️ One layer as SVG, only the leaf `only` when given, so a group clips with all its leaves. */
function drawn(scope: Scope, layer: PickLayer, parent: CompositeAffine, only: string | null): string {
  if (layer.visible === false || layer.kind === "adjustment") return "";
  const owner = matrix(layer.transform);
  let body = "";
  if (layer.kind === "pixel") {
    const image = imageOf(layer);
    if (image && (only === null || only === layer.id)) body = rects(image, multiply(parent, owner), extent(layer, image), (at) => `fill="white" fill-opacity="${image.pixels[at + 3]! / 255}"`);
  } else body = siblings(scope, layer.children ?? [], multiply(parent, owner), only);
  return body && `<g opacity="${layer.opacity ?? 1}">${underMask(scope, body, layer.mask, parent, owner)}</g>`;
}

function siblings(scope: Scope, layers: readonly PickLayer[], parent: CompositeAffine, only: string | null): string {
  let out = "", base: PickLayer | null = null;
  for (const layer of layers) {
    if (!layer.clipping || !base) {
      base = layer.kind === "adjustment" && layer.visible !== false ? null : layer;
      out += drawn(scope, layer, parent, only);
      continue;
    }
    const clip = drawn(scope, base, parent, null), body = drawn(scope, layer, parent, only);
    if (clip && body) out += `<g mask="${masked(scope, clip, false)}">${body}</g>`;
  }
  return out;
}

const candidates = (layers: readonly PickLayer[], groups: string[] = []): PickHit[] => layers.flatMap((layer) =>
  layer.locked ? [] : layer.kind === "group" ? candidates(layer.children ?? [], [...groups, layer.id]) : layer.kind === "pixel" ? [{ id: layer.id, groups }] : []);

async function alphaAt(layers: readonly PickLayer[], only: string, [x, y]: readonly number[]): Promise<number> {
  const scope: Scope = { defs: [] }, body = siblings(scope, layers, IDENTITY, only);
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${window.width}" height="${window.height}" viewBox="${window.x} ${window.y} ${window.width} ${window.height}" shape-rendering="crispEdges"><defs>${scope.defs.join("")}</defs>${body}</svg>`;
  const raw = await sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer();
  return raw[(Math.floor(y! - window.y) * window.width + Math.floor(x! - window.x)) * 4 + 3]!;
}

const complete = (layer: PickLayer): unknown => ({
  ...layer, visible: layer.visible ?? true, clipping: layer.clipping ?? false, opacity: layer.opacity ?? 1, blendMode: "normal", transform: layer.transform,
  ...(layer.kind === "pixel" ? { imageKey: layer.imageKey ?? (images[`layer:${layer.id}`] ? `layer:${layer.id}` : null) } : {}),
  ...(layer.kind === "group" ? { children: layer.children!.map(complete) } : {}),
  ...(layer.kind === "adjustment" ? { adjustmentKind: "brightnessContrast", params: {} } : {}),
});

function composited(layers: readonly PickLayer[], [x, y]: readonly number[]): number {
  const job = new RasterStackJob({ layers: layers.map(complete) as RasterStackLayer[], images: images as never, canvas: window });
  for (let step = 0; step < 10000 && !job.advance(65536).done; step++);
  return job.result().image.pixels[(Math.floor(y! - window.y) * window.width + Math.floor(x! - window.x)) * 4 + 3]!;
}

describe("auto pick", () => {
  for (const row of fixture.cases as unknown as { name: string; layers: PickLayer[]; probes: { point: [number, number]; hit: PickHit | null }[] }[]) {
    test(row.name, async () => {
      for (const probe of row.probes) {
        expect(pickLayer(row.layers, probe.point, (key) => images[key])).toEqual(probe.hit);
        let expected: PickHit | null = null;
        for (const candidate of candidates(row.layers)) if ((await alphaAt(row.layers, candidate.id, probe.point)) > 0) expected = candidate;
        expect(probe.hit).toEqual(expected);
        if (probe.hit) expect(composited(row.layers, probe.point)).toBeGreaterThan(0);
      }
    });
  }

  test("selection after a pick", () => {
    for (const row of fixture.selections) expect({ name: row.name, next: pickedSelection(row.current, row.hit, row.extend) }).toEqual({ name: row.name, next: row.expected });
    for (const row of fixture.armed) expect(autoSelectArmed(row.option, row.ctrlOrMeta)).toBe(row.expected);
  });

  test("a pending selection waits for the framework", () => {
    for (const row of fixture.resolves) {
      const result = resolveSelection(row.pending, row.incoming);
      expect(result.ids).toEqual(row.ids);
      expect(result.pending !== null).toBe(row.waits);
    }
  });
});

describe("auto-pick on the pixel grid", () => {
  test("every point of a drawn pixel hits the layer drawn there, at odd and even extents", () => {
    for (const [width, height] of [[9, 7], [8, 8], [9, 8], [5, 5]] as const) for (const [x, y] of [[0, 0], [2.5, -1.5], [-3, 4]] as const) {
      const image = { width, height, pixels: new Uint8Array(width * height * 4).fill(255) };
      const layer = { kind: "pixel" as const, id: "odd", visible: true, opacity: 1, blendMode: "normal" as const, transform: { x, y, a: 1, b: 0, c: 0, d: 1 }, width, height, imageKey: "odd" };
      const job = new RasterStackJob({ layers: [layer], images: { odd: image }, canvas: { x: -12, y: -12, width: 24, height: 24 } });
      while (!job.advance(1048576).done);
      const drawn = job.result().image.pixels;
      for (let row = 0; row < 24; row++) for (let column = 0; column < 24; column++) for (const inside of [0.01, 0.5, 0.99]) {
        const hit = pickLayer([layer], [column - 12 + inside, row - 12 + inside], () => image);
        expect(hit !== null).toBe(drawn[(row * 24 + column) * 4 + 3]! > 0);
      }
    }
  });
});
