/** 🧊️ The catalog-wide silhouette guard: every asset, in `presentation.defaultPose` at every authored scale, has a body whose bounding box is within one smallest feature of `dimensions` on every axis, whose Hausdorff distance to the drawing is at most two features and whose projection agrees with each depicted view with an IoU of at least 0.92. One physical body: the side elevation, the front elevation, the plan and the volume are projections of the same body. An asset that draws a `body` shape (a part drawn from its body solids) is held to the same distance and the same IoU in every pose that is no key pose, at every authored scale: `everyPose` of the fixture lists those assets, and an asset is listed exactly when it draws such a shape.
 *
 * The drawing side is what `evaluate` draws: filled shapes as areas, open strokes and unfilled outlines at the true width of the member they draw (taken from the volume), a declared section against the volume cut by its plane (the drawing must show every cut face and may show whatever remains visible beyond, thin outlines of the rest).
 *
 * THE REFERENCES are sharp (librsvg rasterises the very polygons of the owned scanline raster; the IoU must agree within 0.06), polygon-clipping (exact areas, for the assets of the fixture), a numpy and shapely mesh-plane section (🧰️support/🐍️oracles/✂️section.py) for the cut faces, hand-computed areas and widths of the fixture, and the physical `dimensions` of the asset.
 * An exemption of an asset is stated with its physical reason in `exemptions` of the fixture; the fixture states none.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🧊️catalog-silhouette/🔣️.json — the vectors
 */
import { strict as assert } from "node:assert";
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { tessellateSolid } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { SCALE_DENOMINATORS, type Asset } from "../../🧬️schema/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { featureOf } from "../../🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { assetPathsFromFiles, readStreamedAsset } from "../../🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { GATE, Mask, VIEWPOINTS, bodyDimensions, worldSolids, cutLoops, measureAsset, memberOf } from "../🧰️support/🌓️silhouette/🟦️.ts";
import { python } from "../🧰️support/🐍️.ts";
import { STAFFAGE_ROOT, fixture } from "../🧰️support/🧰️.ts";
import { exactIou, sharpIou } from "../🧰️support/🧊️catalog-silhouette/🟦️.ts";
import { dealt, shardCountOf, shardCoverageChecks } from "../🧰️support/🧩️shards/🟦️.ts";
import budget from "../../🧫️fixtures/🧊️catalog-silhouette-budget/🔣️.json" with { type: "json" };
import { shardFiles } from "./🏭️folders/🟦️.ts";

type Cut = { id: string; solid: Record<string, unknown>; axis: 0 | 1 | 2; plane: number; area: number; tolerance: number };
type Member = { id: string; cell: number; bodies: number[][]; drawn: number[][]; stroke: [number, number][]; pen: number; cap: number; width: number; shift: number; tolerance: number };
type Vectors = {
  gate: { bbox: number; iou: number; scale: number; oracle: number };
  exemptions: Record<string, { check: string; reason: string }[]>;
  everyPose: string[];
  exact: string[];
  cuts: Cut[];
  members: Member[];
};

const vectors = fixture<Vectors>("🧊️catalog-silhouette");
const SECTION = join(STAFFAGE_ROOT, "🧪️tests/🧰️support/🐍️oracles/✂️section.py");
const MINIMUM_ASSETS = 152;
const entries = await assetPathsFromFiles();
const round = (value: number): number => Math.round(value * 1e6) / 1e6 + 0;

const shoelace = (loop: readonly (readonly [number, number, number])[], keep: readonly number[]): number => {
  let s = 0;
  for (let i = 0; i < loop.length; i++) {
    const [a, b] = [loop[i]!, loop[(i + 1) % loop.length]!];
    s += a[keep[0]!]! * b[keep[1]!]! - b[keep[0]!]! * a[keep[1]!]!;
  }
  return Math.abs(s / 2);
};

const meshOf = (cut: Cut) => {
  const g = tessellateSolid(cut.solid as never, { chordM: 0.005, minSegments: 48, maxSegments: 96 });
  return { id: String(cut.solid.id), positions: Float64Array.from(g.positions), indices: Uint32Array.from(g.indices) };
};

const sectionArea = (cut: Cut): number => {
  const world = meshOf(cut);
  const keep = [0, 1, 2].filter((k) => k !== cut.axis);
  const sorted = cutLoops(world, cut.axis, cut.plane).map((loop) => shoelace(loop, keep)).sort((p, q) => q - p);
  return sorted.reduce((sum, a, i) => sum + (i === 0 ? a : -a), 0);
};

const shapelyArea = (cut: Cut): number => {
  const world = meshOf(cut);
  const triangles = Array.from({ length: world.indices.length / 3 }, (_, t) => [0, 1, 2].flatMap((k) => [world.positions[world.indices[t * 3 + k]! * 3]!, world.positions[world.indices[t * 3 + k]! * 3 + 1]!, world.positions[world.indices[t * 3 + k]! * 3 + 2]!]));
  return withScratchSync((directory) => {
    const file = join(directory, "mesh.json");
    writeFileSync(file, JSON.stringify({ triangles, axis: cut.axis, plane: cut.plane }));
    return (JSON.parse(python(SECTION, "geometry", [file])) as { area: number }).area;
  });
};

const withScratchSync = <T>(use: (directory: string) => T): T => {
  const directory = mkdtempSync(join(tmpdir(), "staffage-section-"));
  try {
    return use(directory);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
};

const memberOfVector = ({ cell, bodies, drawn, stroke, pen, cap }: Member) => {
  const box = { minX: -0.1, minY: -0.8, maxX: 1.1, maxY: 0.8 };
  const mask = (rects: number[][]): Mask => {
    const m = new Mask(box, cell);
    for (const [x0, y0, x1, y1] of rects) m.fill([[{ x: x0!, y: y0! }, { x: x1!, y: y0! }, { x: x1!, y: y1! }, { x: x0!, y: y1! }]]);
    return m;
  };
  return memberOf({ x: stroke[0]![0], y: stroke[0]![1] }, { x: stroke[1]![0], y: stroke[1]![1] }, [mask(bodies)], mask(drawn), pen, cap);
};

const agreed = (own: number, hand: number, tolerance: number): number => (Math.abs(own - hand) <= tolerance ? hand : own);
const drawsBody = (asset: Asset): boolean =>
  SCALE_DENOMINATORS.some((scale) => {
    const rep = asset.representations[`${scale}`];
    return (asset.volumes as Record<string, { status: string }>)[String(scale)]?.status === "authored" && rep.status === "authored" && VIEWPOINTS.some((view) => rep.geometry[view].some((shape) => shape.kind === "body"));
  });
const authoredScales = (asset: Asset) => SCALE_DENOMINATORS.filter((d) => (asset.volumes as Record<string, { status: string }>)[String(d)]?.status === "authored");

/** 📣️ Runs one measurement of the sweep and reports its start and its time on stderr, so that a long shard is never silent. */
async function reported<T>(what: string, id: string, work: () => Promise<T>): Promise<T> {
  const started = performance.now();
  console.error(`[${what}] ${id} start`);
  try {
    return await work();
  } finally {
    console.error(`[${what}] ${id} ${((performance.now() - started) / 1000).toFixed(1)} s`);
  }
}

type Row = { scale: number; view: (typeof VIEWPOINTS)[number]; iou: number; hausdorffM: number; feature: number; sharp?: number; exact?: number };
type Agreement = { id: string; bbox: { scale: number; ok: boolean; detail: string }[]; rows: Row[] };

async function agreement(entry: (typeof entries)[number], references: boolean): Promise<Agreement> {
  const { asset } = (await readStreamedAsset(entry)) as { asset: Asset };
  const dims = [asset.dimensions.widthM, asset.dimensions.heightM, asset.dimensions.depthM];
  const scales = authoredScales(asset);
  assert.ok(scales.length > 0, `${asset.id} has no authored volume`);
  const result: Agreement = { id: asset.id, bbox: [], rows: [] };
  for (const scale of scales) {
    const feature = featureOf(scale);
    const m = asset.representations[`${scale}`].status === "authored" ? measureAsset(asset, scale, undefined, undefined, feature) : undefined;
    const bbox = m?.bbox ?? bodyDimensions(worldSolids(asset, evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }).bones, scale));
    result.bbox.push({ scale, ok: bbox.every((b, k) => Math.abs(b - dims[k]!) <= feature), detail: `${asset.id} 1:${scale}: ${bbox.join(", ")} m against ${dims.join(", ")} m` });
    if (m === undefined) continue;
    for (const view of VIEWPOINTS) {
      const measured = m.views[view];
      const row: Row = { scale, view, iou: measured.iou, hausdorffM: measured.hausdorffM, feature };
      if (references) {
        row.sharp = await sharpIou(measured);
        if (vectors.exact.includes(asset.id)) row.exact = exactIou(measured);
      }
      result.rows.push(row);
    }
  }
  return result;
}

const gated = (row: Row): boolean => row.iou >= vectors.gate.iou && row.hausdorffM <= 2 * row.feature;

const catalogFolders = (): string[] => {
  const root = new URL("../../🗂️catalog/", import.meta.url);
  const found: string[] = [];
  for (const category of readdirSync(root)) {
    if (category === "🌤️environments" || category === "🖨️print-profiles" || category === "🎭️styles") continue;
    let slugs: string[] = [];
    try { slugs = readdirSync(new URL(`${category}/`, root)); } catch { continue; }
    for (const slug of slugs) if (existsSync(new URL(`${category}/${slug}/🔣️.json`, root))) found.push(slug);
  }
  return found;
};

async function everyPose(id: string, measure: boolean): Promise<{ id: string; otherPoses: boolean; gate: boolean }> {
  const entry = entries.find((e) => e.folder === id)!;
  const { asset } = (await readStreamedAsset(entry)) as { asset: Asset };
  const poses = asset.poses.filter((pose) => pose.key !== true && pose.id !== asset.presentation.defaultPose);
  assert.ok(poses.length > 0, `${asset.id} has no other pose`);
  if (measure)
    for (const scale of SCALE_DENOMINATORS) {
      if ((asset.volumes as Record<string, { status: string }>)[String(scale)]?.status !== "authored" || asset.representations[`${scale}`].status !== "authored") continue;
      const feature = featureOf(scale);
      for (const pose of poses) {
        const m = measureAsset(asset, scale, pose.id, undefined, feature);
        for (const view of VIEWPOINTS) {
          assert.ok(m.views[view].iou >= vectors.gate.iou, `${asset.id} 1:${scale} ${pose.id} ${view}: IoU ${m.views[view].iou}`);
          assert.ok(m.views[view].hausdorffM <= 2 * feature, `${asset.id} 1:${scale} ${pose.id} ${view} Hausdorff ${m.views[view].hausdorffM}`);
        }
      }
    }
  return { id, otherPoses: poses.length > 0, gate: true };
}

const SHARDS = shardCountOf(budget, entries.length);
const TESTS = join(STAFFAGE_ROOT, "🧪️tests");

/** 🧾️ Every finding of the assets of `list` against the dimensions and the gates: asset, scale, view, what was measured and what is declared. Nothing stops at the first faulty asset; an asset that cannot be measured is a finding too. */
export async function sweepFindings(list: readonly (typeof entries)[number][]): Promise<{ findings: string[]; assets: Agreement[] }> {
  const findings: string[] = [];
  const assets: Agreement[] = [];
  for (const entry of list) {
    try {
      const found = await reported("asset", entry.folder, () => agreement(entry, false));
      assets.push(found);
      for (const b of found.bbox) if (!b.ok) findings.push(`bbox ${b.detail}`);
      for (const row of found.rows) {
        if (row.iou < vectors.gate.iou) findings.push(`${found.id} 1:${row.scale} ${row.view}: IoU ${row.iou} against at least ${vectors.gate.iou}`);
        if (row.hausdorffM > 2 * row.feature) findings.push(`${found.id} 1:${row.scale} ${row.view}: Hausdorff ${row.hausdorffM} m against at most ${2 * row.feature} m`);
      }
    } catch (error) {
      findings.push(`${entry.folder}: ${error instanceof Error ? error.message : String(error)}`);
    }
  }
  return { findings, assets };
}

/** 🧩️ The scenarios of shard `index` (from 0) of the {@link SHARDS}: the assets dealt to it are swept completely, every finding is collected, and the shard fails once at the end with the whole list; the assets of `everyPose` dealt to it are measured in every other pose. */
export const shardScenarios = (index: number) => {
  const mine = dealt(entries, index, SHARDS);
  const listed = dealt(vectors.everyPose, index, SHARDS);
  return {
    "asset-agreement": {
      subject: async () => {
        const { findings, assets } = await sweepFindings(mine);
        assert.equal(findings.length, 0, `${findings.length} findings in shard ${index + 1}:\n${findings.join("\n")}`);
        return { projection: assets.map((found) => ({ id: found.id, bbox: found.bbox.map((b) => ({ scale: b.scale, ok: true })), views: found.rows.map((row) => ({ scale: row.scale, view: row.view, gate: true, sharpAgrees: true, exactAgrees: vectors.exact.includes(found.id) ? true : null })) })) };
      },
      oracle: async () => {
        const assets: unknown[] = [];
        for (const entry of mine) {
          const found = await reported("asset with references", entry.folder, () => agreement(entry, true));
          assets.push({
            id: found.id,
            bbox: found.bbox.map((b) => ({ scale: b.scale, ok: b.ok })),
            views: found.rows.map((row) => ({
              scale: row.scale,
              view: row.view,
              gate: gated(row),
              sharpAgrees: Math.abs(row.sharp! - row.iou) <= vectors.gate.oracle,
              exactAgrees: row.exact === undefined ? null : Math.abs(row.exact - row.iou) <= vectors.gate.oracle,
            })),
          });
        }
        return { projection: assets };
      },
    },
    "every-pose": {
      subject: async () => {
        const rows = [];
        for (const id of listed) rows.push(await reported("every pose", id, () => everyPose(id, true)));
        return { projection: rows };
      },
      oracle: async () => {
        const rows = [];
        for (const id of listed) rows.push(await everyPose(id, false));
        return { projection: rows };
      },
    },
  };
};

const shardChecks = [
  ...shardCoverageChecks({ budget, items: entries.map((e) => e.folder), tests: TESTS, prefix: "🧊️catalog-silhouette-shard-" }),
  ["has shard case folders that are exactly the files of the one shared definition", () => {
    for (let n = 1; n <= SHARDS; n++) for (const [file, text] of Object.entries(shardFiles(n))) assert.equal(readFileSync(join(TESTS, `🧊️catalog-silhouette-shard-${n}`, file), "utf8"), text, `shard ${n} ${file}`);
  }],
] as const;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "catalog-found": {
      subject: () => {
        assert.equal(new Set(entries.map((e) => e.folder)).size, entries.length);
        assert.ok(entries.length >= MINIMUM_ASSETS);
        assert.deepEqual(Object.keys(vectors.exemptions), []);
        assert.deepEqual({ bbox: GATE.bbox, iou: GATE.iou, scale: GATE.scale }, { bbox: vectors.gate.bbox, iou: vectors.gate.iou, scale: vectors.gate.scale });
        return {
          projection: {
            atLeastMinimum: entries.length >= MINIMUM_ASSETS,
            eachOnce: new Set(entries.map((e) => e.folder)).size === entries.length,
            exemptions: Object.keys(vectors.exemptions),
            gate: { bbox: GATE.bbox, iou: GATE.iou, scale: GATE.scale },
            listedMissing: vectors.everyPose.filter((id) => !entries.some((e) => e.folder === id)),
          },
        };
      },
      oracle: () => {
        const folders = catalogFolders();
        return {
          projection: {
            atLeastMinimum: folders.length >= MINIMUM_ASSETS,
            eachOnce: new Set(folders).size === folders.length,
            exemptions: Object.keys(vectors.exemptions),
            gate: { bbox: vectors.gate.bbox, iou: vectors.gate.iou, scale: vectors.gate.scale },
            listedMissing: vectors.everyPose.filter((id) => !folders.includes(id)),
          },
        };
      },
    },
    "cut-faces": {
      subject: () => ({
        projection: vectors.cuts.map((cut) => {
          const own = sectionArea(cut);
          assert.ok(Math.abs(own - cut.area) / cut.area <= cut.tolerance, `${cut.id}: ${own} against ${cut.area}`);
          return { id: cut.id, area: round(own) };
        }),
      }),
      oracle: () => ({
        projection: vectors.cuts.map((cut) => {
          const reference = shapelyArea(cut);
          assert.ok(Math.abs(reference - cut.area) / cut.area <= cut.tolerance, `${cut.id}: shapely ${reference} against ${cut.area}`);
          return { id: cut.id, area: round(reference) };
        }),
      }),
    },
    "member-widths": {
      subject: () => ({
        projection: vectors.members.map((member) => {
          const got = memberOfVector(member);
          assert.ok(Math.abs(got.width - member.width) <= member.tolerance, `${member.id} width ${got.width}`);
          assert.ok(Math.abs(got.shift - member.shift) <= member.tolerance, `${member.id} shift ${got.shift}`);
          return { id: member.id, width: round(agreed(got.width, member.width, member.tolerance)), shift: round(agreed(got.shift, member.shift, member.tolerance)) };
        }),
      }),
      oracle: () => ({ projection: vectors.members.map((member) => ({ id: member.id, width: round(member.width), shift: round(member.shift) })) }),
    },
    "shards-cover-every-asset-once": {
      subject: () => {
        for (const [, check] of shardChecks) check();
        return { projection: { shards: SHARDS, assets: entries.length, checks: shardChecks.map(([name]) => name) } };
      },
      oracle: () => ({ projection: { shards: Math.ceil(entries.length / Math.max(1, Math.floor((budget.budgetSeconds * budget.fill) / budget.secondsPerAsset))), assets: catalogFolders().length, checks: shardChecks.map(([name]) => name) } }),
    },
    "body-listing": {
      subject: async () => {
        const drawing: string[] = [];
        for (const entry of entries) if (drawsBody(((await readStreamedAsset(entry)) as { asset: Asset }).asset)) drawing.push(entry.folder);
        assert.deepEqual([...drawing].sort(), [...vectors.everyPose].sort());
        return { projection: { drawsBody: [...drawing].sort() } };
      },
      oracle: () => ({ projection: { drawsBody: [...vectors.everyPose].sort() } }),
    },
  },
});
