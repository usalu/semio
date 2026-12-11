/** 🧊️ Cast levels of detail: schedule vectors, the schema, the coverage of every course cast at every level and the exactness of a sampled frame.
 *
 * THE REFERENCES are ajv (the levels file against its schema; the oracle states the vectors of the fixture) and jsdom, which parses the exported frames for the thermal fills.
 * @see ../../🧫️fixtures/🧊️cast-lod/🔣️.json — the language-agnostic vectors
 * @see ../../🔨️modules/📤️export/🎭️cast/🧊️lod/🟦️.ts — the levels */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import Ajv from "ajv";
import { JSDOM } from "jsdom";
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset } from "../../🧬️schema/🟦️.ts";
import { evaluate, poseOf } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { prepare, regionsOf, selectRoles, sourceOf } from "../../🔨️modules/🎨️depiction/🧩️shapes/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles } from "../../🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { canonicalSchedule, exportCast, thinned } from "../../🔨️modules/📤️export/🎭️cast/🟦️.ts";
import { type CastIndex, type CastManifest } from "../../🔨️modules/📤️export/🎭️cast/🧬️schema/🟦️.ts";
import { LOD_IDS, lodSchedule, resolveLod } from "../../🔨️modules/📤️export/🎭️cast/🧊️lod/🟦️.ts";
import { STAFFAGE_ROOT, fixture, withScratch } from "../🧰️support/🧰️.ts";

type Vectors = {
  schedules: { name: string; canonical: { fps: number; durationS: number; loop: boolean; count: number }; lod: string; outputFps: number; expected: { count: number; fps: number; first: number; last: number } }[];
  invalid: { name: string; lod: string; outputFps: number; message: string }[];
  resolved: { lod: string; outputFps: number; fpsCap: number | null; revision: string }[];
  roles: Record<string, string[]>;
};

const vectors = fixture<Vectors>("🧊️cast-lod");
const lodRoot = join(STAFFAGE_ROOT, "🔨️modules/📤️export/🎭️cast/🧊️lod");
const read = (name: string): unknown => JSON.parse(readFileSync(join(lodRoot, name), "utf8"));
const manifest = JSON.parse(readFileSync(join(STAFFAGE_ROOT, "../⚡️energy/🏗️authoring/🎨️visuals/🧍️staffage/🔣️.json"), "utf8")) as CastManifest;
const ids = Object.keys(manifest.casts);

const canonicalOf = (c: Vectors["schedules"][number]["canonical"]) => ({ ...c, times: Array.from({ length: c.count }, (_, frame) => frame / c.fps) });

const plain = <T,>(value: T): T => JSON.parse(JSON.stringify(value)) as T;
const fillsOfExport = (svg: string): Map<string, string> => {
  const document = new JSDOM(svg, { contentType: "image/svg+xml" }).window.document;
  return new Map([...document.querySelectorAll('g[id^="shape-"]')].flatMap((group) => {
    const path = group.querySelector("path");
    return path === null ? [] : [[group.id, `${path.getAttribute("fill")}|${path.getAttribute("fill-opacity") ?? ""}`] as const];
  }));
};
const frame = (root: string, index: CastIndex, position: number): string => readFileSync(join(root, index.cast, index.frames[position]!), "utf8");
const CAST = { version: 1, casts: { walker: { asset: "walking-commuter", viewpoint: "elevation", clip: "walk-cycle", view: "thermal", theme: "dark", scale: 50, fps: 15, environment: "winter-overcast" } } } as CastManifest;
const exportAll = async (directory: string) => {
  const out: Record<string, CastIndex> = {};
  for (const level of LOD_IDS) out[level] = (await exportCast(CAST, ["walker"], join(directory, level), { lod: resolveLod(level, 15) }))[0]!;
  return out as { full: CastIndex; preview: CastIndex; poster: CastIndex };
};
const catalogAssets = async (): Promise<Map<string, Asset>> => {
  const catalog = await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set(Object.values(manifest.casts).map((cast) => cast.asset)));
  return new Map(catalog.assets.map((asset) => [asset.id, asset]));
};
const canonicalOfClock = { fps: 15, durationS: 100, loop: false, count: 1501, times: Array.from({ length: 1501 }, (_, frame) => frame / 15) };

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "levels-file": {
      subject: () => {
        const file = read("🔣️.json") as { levels: object };
        return { projection: { ids: Object.keys(file.levels), twin: [...LOD_IDS] } };
      },
      oracle: () => {
        const validate = new Ajv({ strict: true, allErrors: true }).compile(read("🔣️.schema.json") as object);
        const file = read("🔣️.json") as { levels: object };
        expect(validate(file), JSON.stringify(validate.errors?.slice(0, 3))).toBe(true);
        return { projection: { ids: Object.keys(file.levels), twin: Object.keys(file.levels) } };
      },
    },
    "resolved-levels": {
      subject: () => {
        const rows = vectors.resolved.map(({ lod, outputFps }) => {
          const resolved = resolveLod(lod, outputFps);
          expect(resolveLod(lod, outputFps).revision).toBe(resolved.revision);
          return { lod, outputFps, fpsCap: resolved.fpsCap, roles: plain(resolved.level.roles), revision: resolved.revision };
        });
        const revisions = [resolveLod("preview", 15), resolveLod("preview", 30), resolveLod("full", 15), resolveLod("poster", 15)].map((level) => level.revision);
        const refused = vectors.invalid.map(({ name, lod, outputFps, message }) => {
          expect(() => resolveLod(lod, outputFps)).toThrow(new RegExp(message, "u"));
          return name;
        });
        return { projection: { rows, distinctRevisions: new Set(revisions).size === revisions.length, refused } };
      },
      oracle: () => ({
        projection: {
          rows: vectors.resolved.map(({ lod, outputFps, fpsCap, revision }) => ({ lod, outputFps, fpsCap, roles: vectors.roles[lod], revision })),
          distinctRevisions: true,
          refused: vectors.invalid.map(({ name }) => name),
        },
      }),
    },
    "level-schedules": {
      subject: () => ({
        projection: vectors.schedules.map(({ name, canonical, lod, outputFps, expected }) => {
          const schedule = lodSchedule(canonicalOf(canonical), resolveLod(lod, outputFps));
          expect(schedule.count).toBe(expected.count);
          expect(schedule.times).toHaveLength(expected.count);
          expect(schedule.fps).toBeCloseTo(expected.fps, 9);
          expect(schedule.times[0]).toBeCloseTo(expected.first, 9);
          expect(schedule.times.at(-1)).toBeCloseTo(expected.last, 9);
          expect(schedule.durationS).toBe(canonical.durationS);
          expect(schedule.loop).toBe(canonical.loop);
          return { name, count: schedule.count, durationS: schedule.durationS, loop: schedule.loop };
        }),
      }),
      oracle: () => ({ projection: vectors.schedules.map(({ name, canonical, expected }) => ({ name, count: expected.count, durationS: canonical.durationS, loop: canonical.loop })) }),
    },
    "every-cast-every-level": {
      subject: async () => {
        const assets = await catalogAssets();
        for (const id of ids) {
          const cast = manifest.casts[id]!;
          const canonical = canonicalSchedule(cast, assets.get(cast.asset)!);
          expect(canonical.times.length, id).toBe(canonical.count);
          for (const level of LOD_IDS) {
            const lod = resolveLod(level, 15);
            const schedule = lodSchedule(canonical, lod);
            const label = `${id} at ${level}`;
            expect(schedule.count, label).toBeLessThanOrEqual(Math.max(1, Math.min(canonical.count, lod.level.frames.maxFrames)));
            expect(schedule.times, label).toHaveLength(schedule.count);
            schedule.times.forEach((time, index) => {
              expect(time, label).toBeGreaterThanOrEqual(0);
              expect(time, label).toBeLessThanOrEqual(Math.max(canonical.times.at(-1)!, canonical.durationS) + 1e-9);
              if (index > 0) expect(time, label).toBeGreaterThan(schedule.times[index - 1]!);
            });
            if (level === "full") expect(schedule, label).toEqual(canonical);
            if (!canonical.loop && canonical.count > 1 && schedule.count > 1) expect(schedule.times.at(-1)!, label).toBeCloseTo(canonical.durationS, 9);
            if (level === "preview" && lod.fpsCap !== null && schedule.count > 1) expect(schedule.fps, label).toBeLessThanOrEqual(Math.max(lod.fpsCap, canonical.fps) + 1e-9);
          }
        }
        return { projection: { casts: ids, levels: [...LOD_IDS], monotone: true } };
      },
      oracle: () => ({ projection: { casts: Object.keys(manifest.casts), levels: Object.keys((read("🔣️.json") as { levels: object }).levels), monotone: true } }),
    },
    "thermal-regions-painted": {
      subject: async () => {
        const assets = await catalogAssets();
        const preview = resolveLod("preview", 15).level.roles;
        let drawnFull = 0;
        let drawnPreview = 0;
        const checked: string[] = [];
        for (const id of ids) {
          const cast = manifest.casts[id]!;
          const asset = assets.get(cast.asset)!;
          const query = cast.clip === undefined ? ({ kind: "pose", pose: poseOf(asset, cast.pose!).id, timeS: 0 } as const) : ({ kind: "clip", clip: cast.clip, timeS: 0 } as const);
          const state = evaluate(asset, query, { kind: "scale", scale: { denominator: cast.scale } });
          if (cast.viewpoint === "axonometric") continue;
          const all = prepare(state, cast.viewpoint, sourceOf(state), 1000 / cast.scale);
          const kept = selectRoles(all, preview);
          expect(kept.length, `${id}: something is drawn`).toBeGreaterThan(0);
          drawnFull += all.length;
          drawnPreview += kept.length;
          if (cast.view === "thermal") {
            const painted = new Set(kept.flatMap((shape) => regionsOf(shape.shape)));
            const missing = [...new Set(all.flatMap((shape) => regionsOf(shape.shape)))].filter((region) => !painted.has(region));
            expect(missing, `${id}: thermal regions only painted by dropped roles`).toEqual([]);
          }
          expect(kept.filter((shape) => shape.shape.role === "ground").length, `${id}: ground shapes`).toBe(all.filter((shape) => shape.shape.role === "ground").length);
          checked.push(id);
        }
        expect(drawnPreview, "the preview draws fewer shapes than the full level").toBeLessThan(drawnFull);
        return { projection: { checked, previewDrawsFewer: true } };
      },
      oracle: () => ({ projection: { checked: Object.entries(manifest.casts).filter(([, cast]) => cast.viewpoint !== "axonometric").map(([id]) => id), previewDrawsFewer: true } }),
    },
    "sampled-frame": {
      subject: () =>
        withScratch(async (directory) => {
          const { full, preview, poster } = await exportAll(directory);
          expect(full.frames).toHaveLength(18);
          expect(preview.frames).toHaveLength(9);
          expect(poster.frames).toHaveLength(1);
          expect(preview.fps).toBeCloseTo(7.5, 9);
          expect([full.lod.id, preview.lod.id, poster.lod.id]).toEqual(["full", "preview", "poster"]);
          expect(preview.lod).toMatchObject({ canonicalFrames: 18, canonicalFps: 15 });
          expect(preview.provenance.lod).toEqual({ id: "preview", revision: preview.lod.revision });
          expect(preview.provenance.lod.revision).not.toBe(full.provenance.lod.revision);
          expect(preview.logical).toEqual({ ...full.logical, maxPaths: preview.logical.maxPaths });
          expect(poster.logical).toEqual({ ...full.logical, maxPaths: poster.logical.maxPaths });
          expect(preview.logical.maxPaths).toBeLessThan(full.logical.maxPaths);
          expect(preview.mmPerMetre).toBe(full.mmPerMetre);
          expect(preview.durationS).toBe(full.durationS);
          expect(preview.loop).toBe(full.loop);
          const shapesChecked: number[] = [];
          for (let k = 0; k < preview.frames.length; k++) {
            const mine = fillsOfExport(frame(join(directory, "preview"), preview, k));
            const theirs = fillsOfExport(frame(join(directory, "full"), full, 2 * k));
            expect(mine.size).toBeGreaterThan(0);
            for (const [shape, fill] of mine) expect(theirs.get(shape), `frame ${k} shape ${shape}`).toBe(fill);
            shapesChecked.push(mine.size);
          }
          return { projection: { frames: [full.frames.length, preview.frames.length, poster.frames.length], levels: [full.lod.id, preview.lod.id, poster.lod.id], fillsEqual: true, shapesPerFrame: shapesChecked } };
        }),
      oracle: () =>
        withScratch(async (directory) => {
          const { full, preview, poster } = await exportAll(directory);
          const shapesChecked: number[] = [];
          let equal = true;
          for (let k = 0; k < preview.frames.length; k++) {
            const mine = fillsOfExport(frame(join(directory, "preview"), preview, k));
            const theirs = fillsOfExport(frame(join(directory, "full"), full, 2 * k));
            for (const [shape, fill] of mine) equal = equal && theirs.get(shape) === fill;
            shapesChecked.push(mine.size);
          }
          return { projection: { frames: [full.frames.length, preview.frames.length, poster.frames.length], levels: [full.lod.id, preview.lod.id, poster.lod.id], fillsEqual: equal, shapesPerFrame: shapesChecked } };
        }),
    },
    "canonical-clock": {
      subject: () => {
        const schedule = thinned(canonicalOfClock);
        expect(schedule.count).toBe(600);
        expect(lodSchedule(schedule, resolveLod("full", 30))).toBe(schedule);
        return { projection: { count: schedule.count, fullIsIdentity: true } };
      },
      oracle: () => ({ projection: { count: 600, fullIsIdentity: true } }),
    },
  },
});
