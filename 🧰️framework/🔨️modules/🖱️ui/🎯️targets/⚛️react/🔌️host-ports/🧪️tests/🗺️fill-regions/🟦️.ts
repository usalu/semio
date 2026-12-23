import { expect, test } from "bun:test";
import polygonClipping, { type MultiPolygon, type Polygon } from "polygon-clipping";
import sharp from "sharp";
import { Regions, type Point3, type Region } from "../../🗺️fill-regions/🟦️.ts";
import fixture from "../../../../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/📐️projection/🧪️tests/🧫️fixtures/🗺️regions/🔣️.json";

type Triangle = [Point3, Point3, Point3];
type Painted = { paint: number; points: Triangle };
type Scene = { width: number; height: number; opaque: Painted[]; translucent: Painted[]; boundaries: [Point3, Point3][]; junctions?: [Point3, Point3][] };

const SUPERSAMPLE = 4;

const triangles = (polygons: { paint: number; points: number[][] }[]): Painted[] =>
  polygons.flatMap(({ paint, points }) => points.slice(2).map((point, index) => ({ paint, points: [points[0], points[index + 1], point] as unknown as Triangle })));

const scenes = fixture.cases.map((item) => ({
  id: item.id,
  expected: item.regions as unknown as Region[],
  scene: { width: item.width, height: item.height, opaque: triangles(item.polygons), translucent: triangles(item.translucent), boundaries: item.boundaries as unknown as [Point3, Point3][], junctions: (item as { junctions?: unknown }).junctions as [Point3, Point3][] | undefined } satisfies Scene,
}));

function load(scene: Scene): Regions {
  const regions = new Regions(scene.width, scene.height);
  for (const { points, paint } of scene.opaque) regions.addSurface(points, paint);
  for (const { points, paint } of scene.translucent) regions.addTranslucent(points, paint);
  for (const line of scene.boundaries) regions.addBoundary(line);
  for (const line of scene.junctions ?? []) regions.addBoundary(line, true);
  return regions;
}

function run(scene: Scene): Region[] {
  const regions = load(scene);
  let progress = 0;
  for (let step = regions.step(); ; step = regions.step()) {
    if (step.state === "finished") {
      while (!regions.closeStep());
      expect(regions.isEmpty()).toBeTrue();
      return step.regions;
    }
    expect(regions.progress()).toBeGreaterThanOrEqual(progress);
    progress = regions.progress();
  }
}

let seed = 7;
const below = (limit: number) => (seed = (seed * 48271) % 2147483647) % limit;
const shuffle = <T>(items: T[]): T[] => {
  const out = [...items];
  for (let i = out.length - 1; i > 0; i--) {
    const j = below(i + 1);
    [out[i], out[j]] = [out[j]!, out[i]!];
  }
  return out;
};

const signedArea = (points: [number, number][]) =>
  points.reduce((sum, [x, y], index) => sum + x * points[(index + 1) % points.length]![1] - points[(index + 1) % points.length]![0] * y, 0) / 2;
const regionArea = (regions: Region[]) => regions.flatMap((region) => region.loops).reduce((sum, points) => sum + signedArea(points), 0);
const ring = (points: readonly (readonly number[])[]): Polygon => [points.map(([x, y]) => [x!, y!] as [number, number])];
const multiArea = (multi: MultiPolygon) =>
  multi.reduce((sum, [outer, ...holes]) => sum + Math.abs(signedArea(outer!)) - holes.reduce((inner, hole) => inner + Math.abs(signedArea(hole)), 0), 0);
const frame = ({ width, height }: Scene) => ring([[-width / 2, -height / 2], [width / 2, -height / 2], [width / 2, height / 2], [-width / 2, height / 2]]);

function covered(scene: Scene, painted: Painted[]): number {
  if (painted.length === 0) return 0;
  const [first, ...rest] = painted.map((item) => ring(item.points));
  return multiArea(polygonClipping.intersection(polygonClipping.union(first!, ...rest), frame(scene)));
}

function assertSharedVertices(regions: Region[]) {
  for (const layer of new Set(regions.map((region) => region.layer))) {
    const loops = regions.filter((region) => region.layer === layer).flatMap((region) => region.loops);
    for (const at of loops.flat()) {
      for (const points of loops) {
        points.forEach((a, index) => {
          const b = points[(index + 1) % points.length]!;
          const ux = b[0] - a[0], uy = b[1] - a[1], vx = at[0] - a[0], vy = at[1] - a[1];
          const along = ux * vx + uy * vy;
          expect(ux * vy === uy * vx && along > 0 && along < ux * ux + uy * uy).toBeFalse();
        });
      }
    }
  }
}

/** 🧮️ Independent per-sample depth reference: the paint visible in one layer. */
function reference(scene: Scene, layer: number, x: number, y: number): number {
  const at = (list: Painted[]) =>
    list.flatMap(({ points: [a, b, c], paint }) => {
      const area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
      const v = ((x - a[0]) * (c[1] - a[1]) - (y - a[1]) * (c[0] - a[0])) / area;
      const w = ((b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])) / area;
      return area !== 0 && v >= -1e-9 && w >= -1e-9 && v + w <= 1 + 1e-9 ? [{ paint, depth: a[2] + v * (b[2] - a[2]) + w * (c[2] - a[2]) }] : [];
    });
  const solid = at(scene.opaque);
  const nearest = Math.min(Infinity, ...solid.map((hit) => hit.depth));
  if (layer === 0) return solid.find((hit) => hit.depth <= nearest + 1e-9)?.paint ?? Infinity;
  const sheets = at(scene.translucent).filter((hit) => solid.length === 0 || hit.depth < nearest - 1e-9).sort((a, b) => b.depth - a.depth);
  return sheets.filter((hit, index) => !sheets.slice(0, index).some((other) => other.paint === hit.paint && Math.abs(other.depth - hit.depth) < 1e-9))[layer - 1]?.paint ?? Infinity;
}

const color = (paint: number) => [paint * 6, 255 - paint * 6, 0];

async function raster(scene: Scene, regions: Region[], rule: "evenodd" | "nonzero"): Promise<Buffer> {
  const { width, height } = scene;
  const paths = regions.map((region) => `<path fill="rgb(${color(region.paint)})" fill-rule="${rule}" d="${region.loops.map((points) => `M${points.join("L")}Z`).join("")}"/>`);
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width * SUPERSAMPLE}" height="${height * SUPERSAMPLE}" viewBox="${-width / 2} ${-height / 2} ${width} ${height}" shape-rendering="crispEdges"><rect x="${-width / 2}" y="${-height / 2}" width="${width}" height="${height}" fill="white"/>${paths.join("")}</svg>`;
  return sharp(Buffer.from(svg)).removeAlpha().raw().toBuffer();
}

test("fill regions match the shared fixture with exact shared vertices and opposite hole orientation", () => {
  for (const { id, scene, expected } of scenes) {
    const regions = run(scene);
    expect({ id, regions }).toEqual({ id, regions: expected });
    assertSharedVertices(regions);
    for (const { loops } of regions) {
      expect(signedArea(loops[0]!)).toBeGreaterThan(0);
      for (const hole of loops.slice(1)) expect(signedArea(hole)).toBeLessThan(0);
    }
  }
});

test("backings match the shared fixture", () => {
  const cases = (fixture.cases as unknown as (Scene & { id: string; paints?: ({ target: number; color: number } | null)[]; acrossTargets: boolean; backings: unknown })[]).filter((item) => item.paints);
  expect(cases.length).toBeGreaterThan(0);
  for (const { id, width, height, paints, acrossTargets, backings, ...rest } of cases) {
    const regions = new Regions(width, height);
    regions.back(paints!.map((paint) => paint ?? undefined), acrossTargets);
    const { polygons, boundaries } = rest as unknown as { polygons: { paint: number; points: Point3[] }[]; boundaries: [Point3, Point3][] };
    for (const { paint, points } of polygons) points.slice(2).forEach((point, index) => regions.addSurface([points[0]!, points[index + 1]!, point], paint));
    for (const line of boundaries) regions.addBoundary(line);
    let step = regions.step();
    while (step.state !== "finished") step = regions.step();
    expect(step.backings, id).toEqual(backings as never);
  }
});

test("insertion order without equal depths and segment direction do not change the regions", () => {
  for (const { scene, expected } of scenes.filter(({ id }) => id !== "coincident-paints" && id !== "coplanar-tessellations")) {
    for (let round = 0; round < 3; round++) {
      const boundaries = shuffle(scene.boundaries).map(([a, b], index): [Point3, Point3] => (index % 2 ? [a, b] : [b, a]));
      expect(run({ ...scene, opaque: shuffle(scene.opaque), translucent: shuffle(scene.translucent), boundaries })).toEqual(expected);
    }
  }
});

test("polygon-clipping confirms the covered and uncovered viewport area", () => {
  for (const { id, scene, expected } of scenes) {
    const layer = expected.filter((region) => region.layer === 0);
    const union = covered(scene, scene.opaque);
    expect(regionArea(layer), id).toBeCloseTo(union, 1);
    expect(scene.width * scene.height - regionArea(layer), id).toBeCloseTo(scene.width * scene.height - union, 1);
  }
});

test("polygon-clipping confirms visible areas of randomly stacked triangles", () => {
  for (let round = 0; round < 20; round++) {
    const coordinate = () => below(81) - 40;
    const opaque = Array.from({ length: 3 + (round % 7) }, (_, index): Painted => ({ paint: 1 + (index % 4), points: [0, 1, 2].map(() => [coordinate(), coordinate(), index]) as unknown as Triangle }))
      .filter(({ points: [a, b, c] }) => Math.abs((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) > 40);
    const boundaries = opaque.flatMap(({ points }) => points.map((point, index): [Point3, Point3] => [point, points[(index + 1) % 3]!]));
    const scene: Scene = { width: 100, height: 100, opaque, translucent: [], boundaries };
    const regions = run(scene);
    assertSharedVertices(regions);
    expect(regionArea(regions)).toBeCloseTo(covered(scene, opaque), 1);
    for (const paint of [1, 2, 3, 4]) {
      let visible = 0;
      let nearer: Polygon[] = [];
      for (const item of opaque) {
        const shape = ring(item.points);
        if (item.paint === paint) visible += multiArea(nearer.length ? polygonClipping.difference(shape, ...nearer) : [shape]);
        nearer = [...nearer, shape];
      }
      expect(regionArea(regions.filter((region) => region.paint === paint))).toBeCloseTo(visible, 0);
    }
  }
});

test("sharp rasterisation of the regions equals a depth-sampled reference under both fill rules", async () => {
  for (const { id, scene, expected } of scenes) {
    const layers = Math.max(0, ...expected.map((region) => region.layer)) + 1;
    for (let layer = 0; layer < layers; layer++) {
      const regions = expected.filter((region) => region.layer === layer);
      const image = await raster(scene, regions, "evenodd");
      expect((await raster(scene, regions, "nonzero")).equals(image), id).toBeTrue();
      const columns = scene.width * SUPERSAMPLE, rows = scene.height * SUPERSAMPLE;
      const paints = new Float64Array(columns * rows);
      for (let row = 0; row < rows; row++)
        for (let column = 0; column < columns; column++)
          paints[row * columns + column] = reference(scene, layer, (column + 0.5) / SUPERSAMPLE - scene.width / 2, (row + 0.5) / SUPERSAMPLE - scene.height / 2);
      let compared = 0, mismatched = 0;
      for (let row = 1; row + 1 < rows; row++) {
        for (let column = 1; column + 1 < columns; column++) {
          const index = row * columns + column;
          const paint = paints[index]!;
          if ([-columns - 1, -columns, -columns + 1, -1, 1, columns - 1, columns, columns + 1].some((offset) => paints[index + offset] !== paint)) continue;
          compared++;
          const wanted = paint === Infinity ? [255, 255, 255] : color(paint);
          if (wanted.some((channel, offset) => image[index * 3 + offset] !== channel)) mismatched++;
        }
      }
      expect({ id, layer, mismatched }).toEqual({ id, layer, mismatched: 0 });
      expect(compared).toBeGreaterThan(columns * rows * 0.8);
    }
  }
}, 120_000);

test("cancellation at any step releases retained geometry", () => {
  const scene = scenes.find((item) => item.id === "disc-of-one-paint")!.scene;
  for (const steps of [0, 1, 2]) {
    const regions = load(scene);
    for (let i = 0; i < steps; i++) regions.step();
    while (!regions.closeStep());
    expect(regions.isEmpty()).toBeTrue();
  }
});
