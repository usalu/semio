/** ✂️ Section views: captions, the cut-line marker in the side view, the plane validation and the cast index.
 *
 * THE REFERENCE is shapely (🐍️.py, the oracle) and the hand-computed numbers of the fixture.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/✂️section-views/🔣️.json — the vectors
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import assert from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, AuthoredRepresentation, ViewSection, Viewpoint } from "../../🧬️schema/🟦️.ts";
import type { DrawingItem, DrawingScene } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { DEFAULT_CATALOG_ROOT } from "../../🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { catalogAssetsById } from "../🧰️support/🧊️.ts";
import { validateAsset } from "../../🔨️modules/🗂️catalog/🟦️.ts";
import { defaultDepictionOptions, depict, textlessDepictionOptions } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { sectionOf, viewpointCaption } from "../../🔨️modules/🎨️depiction/✂️section/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { exportCast } from "../../🔨️modules/📤️export/🎭️cast/🟦️.ts";
import type { CastIndex } from "../../🔨️modules/📤️export/🎭️cast/🧬️schema/🟦️.ts";
import { fixture, withScratch } from "../🧰️support/🧰️.ts";

type Pair = readonly [number, number];
type PathItem = Extract<DrawingItem, { kind: "path" }>;
type Placed = { line: Pair[]; ends: Pair[][]; tips: Pair[] };
type Vectors = {
  toleranceMm: number;
  bounds: { minX: number; maxX: number; minY: number; maxY: number };
  sections: { front: ViewSection; plan: ViewSection };
  markers: ({ id: string; viewpoint: "front" | "plan"; plane: number; k: number } & Placed)[];
  captions: { viewpoint: Viewpoint; label: string | null; en: string; de: string }[];
  catalog: Record<string, Partial<Record<"front" | "plan", number>>>;
  elevationCatalog: Record<string, Record<string, number>>;
};

const vectors = fixture<Vectors>("✂️section-views");
let loaded: ReadonlyMap<string, Asset> | undefined;
const assetsOf = async (): Promise<ReadonlyMap<string, Asset>> => (loaded ??= await catalogAssetsById(["curtain-wall-bay", "cooking-pot", "solar-thermal-collector", "sliding-door", ...Object.keys(vectors.catalog), ...Object.keys(vectors.elevationCatalog)]));
const r3 = (value: number): number => Math.round(value * 1000) / 1000;
const flat = (pairs: readonly Pair[]): number[] => pairs.flat().map(r3);
function sceneOf(asset: Asset, denominator: number, viewpoint: Viewpoint, textless = false): DrawingScene {
  const selector = { kind: "scale", scale: { denominator } } as const;
  const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, selector);
  const options = textless ? textlessDepictionOptions("realistic", "dark-line", denominator, viewpoint) : defaultDepictionOptions("realistic", "dark-line", "en", denominator, viewpoint);
  return depict(state, { ...options, representation: selector });
}

const itemsOf = (scene: DrawingScene, prefix: string): PathItem[] => scene.layers.flatMap((layer) => layer.items).filter((item): item is PathItem => item.kind === "path" && item.id.startsWith(prefix));

function pointsOf(item: PathItem, scene: DrawingScene): Pair[] {
  const { xMm, yMm } = scene.metadata.origin;
  return item.commands.filter((command) => command.op !== "Z").map((command) => [command.x - xMm, command.y - yMm] as Pair);
}


const letters = (scene: DrawingScene, prefix: string): string[] => scene.layers.flatMap((layer) => layer.items).filter((item) => item.kind === "text" && item.id.startsWith(prefix)).map((item) => (item.kind === "text" ? item.text : ""));
const textsOf = (scene: DrawingScene): string => scene.layers.flatMap((layer) => layer.items).flatMap((item) => (item.kind === "text" ? [item.text] : [])).join("|");

function drawnMarker(scene: DrawingScene, viewpoint: "front" | "plan" | "elevation") {
  const [line] = itemsOf(scene, `section:${viewpoint}:line`);
  const ends = [0, 1].map((i) => itemsOf(scene, `section:${viewpoint}:end-${i}`)[0]!);
  const arrows = [0, 1].map((i) => pointsOf(itemsOf(scene, `section:${viewpoint}:arrow-${i}`)[0]!, scene));
  const reach = (outline: Pair[]): number => (viewpoint === "front" ? Math.min(...outline.map((p) => p[0])) : viewpoint === "plan" ? Math.max(...outline.map((p) => p[1])) : Math.min(...outline.map((p) => p[1])));
  return { line: flat(pointsOf(line!, scene)), ends: ends.map((end) => flat(pointsOf(end, scene))), tips: arrows.map((outline) => r3(reach(outline))), letters: letters(scene, `section:${viewpoint}:letter`) };
}

const sectioned = (asset: Asset, sections: object): Asset => ({ ...asset, representations: Object.fromEntries(Object.entries(asset.representations).map(([key, rep]) => [key, rep.status === "authored" ? { ...rep, sections } : rep])) }) as Asset;
const markerOfVectors = Object.fromEntries(vectors.markers.map((m) => [m.id, { line: flat(m.line), ends: m.ends.map((end) => flat(end)), tips: flat(m.tips) }]));

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "marker-vectors": {
      subject: () => ({ projection: markerOfVectors }),
    },
    "side-view-marker": {
      subject: async () => {
        const assets = await assetsOf();
        const asset = assets.get("curtain-wall-bay")!;
        const out: Record<string, unknown> = {};
        for (const denominator of [100, 50]) {
          const scene = sceneOf(asset, denominator, "elevation");
          for (const viewpoint of ["front", "plan"] as const) {
            const drawn = drawnMarker(scene, viewpoint);
            assert.deepEqual(drawn.letters, viewpoint === "front" ? ["A", "A"] : ["B", "B"]);
            out[`${viewpoint}-${denominator}`] = drawn;
          }
        }
        return { projection: out };
      },
    },
    "plan-marker": {
      subject: async () => {
        const assets = await assetsOf();
        const asset = assets.get("cooking-pot")!;
        const out: Record<string, unknown> = {};
        for (const denominator of [100, 50]) {
          const drawn = drawnMarker(sceneOf(asset, denominator, "plan"), "elevation");
          assert.deepEqual(drawn.letters, ["A", "A"]);
          out[`elevation-${denominator}`] = drawn;
        }
        return { projection: out };
      },
    },
    "marker-absent": {
      subject: async () => {
        const assets = await assetsOf();
        const asset = assets.get("curtain-wall-bay")!;
        const counts = {
          scale200: itemsOf(sceneOf(asset, 200, "elevation"), "section:").length,
          textless: itemsOf(sceneOf(asset, 100, "elevation", true), "section:").length,
          frontView: itemsOf(sceneOf(asset, 100, "front"), "section:").length,
          planView: itemsOf(sceneOf(asset, 100, "plan"), "section:").length,
          withoutSections: itemsOf(sceneOf(assets.get("solar-thermal-collector")!, 100, "elevation"), "section:").length,
        };
        for (const count of Object.values(counts)) assert.equal(count, 0);
        return { projection: counts };
      },
    },
    captions: {
      subject: () => ({
        projection: vectors.captions.map(({ viewpoint, label }) => {
          const section = label === null ? undefined : { plane: 0, label: { en: label, de: label } };
          return { viewpoint, label, en: viewpointCaption(viewpoint, section, "en"), de: viewpointCaption(viewpoint, section, "de") };
        }),
      }),
    },
    "caption-titles": {
      subject: async () => {
        const assets = await assetsOf();
        const asset = assets.get("curtain-wall-bay")!;
        assert.ok(textsOf(sceneOf(asset, 100, "front")).includes("Section A-A"));
        assert.ok(textsOf(sceneOf(asset, 100, "plan")).includes("Plan section B-B"));
        assert.ok(textsOf(sceneOf(assets.get("solar-thermal-collector")!, 100, "front")).includes("Front elevation"));
        return { projection: { frontSection: "Section A-A", planSection: "Plan section B-B", unsectioned: "Front elevation" } };
      },
    },
    "section-catalog": {
      subject: async () => {
        const assets = await assetsOf();
        return {
          projection: Object.entries(vectors.catalog).map(([id, planes]) => {
            const reps = Object.values(assets.get(id)!.representations).filter((rep): rep is AuthoredRepresentation => rep.status === "authored");
            assert.ok(reps.length > 0);
            for (const rep of reps) {
              assert.deepEqual(Object.keys(rep.sections ?? {}).sort(), Object.keys(planes).sort());
              for (const [viewpoint, plane] of Object.entries(planes)) assert.equal(sectionOf(rep, viewpoint as Viewpoint)?.plane, plane);
            }
            return { id, planes, authoredScales: reps.map((rep) => rep.denominator).sort((a, b) => a - b) };
          }),
        };
      },
    },
    "elevation-section-catalog": {
      subject: async () => {
        const assets = await assetsOf();
        return {
          projection: Object.entries(vectors.elevationCatalog).map(([id, scales]) => {
            const planes: Record<string, number | null> = {};
            for (const rep of Object.values(assets.get(id)!.representations).filter((candidate): candidate is AuthoredRepresentation => candidate.status === "authored")) {
              assert.equal(sectionOf(rep, "elevation")?.plane, scales[String(rep.denominator)], `1:${rep.denominator}`);
              assert.equal(rep.sections?.front, undefined, `1:${rep.denominator} front`);
              planes[String(rep.denominator)] = sectionOf(rep, "elevation")?.plane ?? null;
            }
            return { id, planes };
          }),
        };
      },
    },
    "plane-outside": {
      subject: async () => {
        const assets = await assetsOf();
        const door = validateAsset(sectioned(assets.get("sliding-door")!, { plan: { plane: 9, label: { en: "A-A", de: "A-A" } } })).find((candidate) => candidate.code === "section-plane-outside");
        assert.ok(door);
        assert.ok(door.message.en.includes("outside the extent"));
        assert.ok(door.message.de.includes("außerhalb der Ausdehnung"));
        const pot = validateAsset(sectioned(assets.get("cooking-pot")!, { elevation: { plane: 9, label: { en: "A-A", de: "A-A" } } })).find((candidate) => candidate.code === "section-plane-outside");
        assert.ok(pot);
        assert.ok(pot.message.en.includes("side section"));
        assert.ok(pot.message.de.includes("Seitenansicht"));
        return { projection: { slidingDoorPlanePlane9Reported: true, cookingPotElevationPlane9Reported: true } };
      },
    },
    "label-language": {
      subject: async () => {
        const assets = await assetsOf();
        const asset = assets.get("sliding-door")!;
        const labelled = (label: { en: string; de: string }): Asset => sectioned(asset, { plan: { plane: 1, label } });
        const long = { en: "Longitudinal door section", de: "Türlängsschnitt" };
        const issues = validateAsset(labelled(long)).filter((candidate) => candidate.code === "section-label-language");
        assert.ok(issues.length > 0);
        assert.ok(issues[0]!.path.includes(".sections.plan.label"));
        assert.ok(issues[0]!.message.en.includes("Longitudinal door section"));
        assert.ok(issues[0]!.message.de.includes("Türlängsschnitt"));
        const short = validateAsset(labelled({ en: "B-B", de: "B-B" })).filter((candidate) => candidate.code === "section-label-language");
        assert.deepEqual(short, []);
        const shapesOf = (target: Asset, language: "en" | "de"): string => JSON.stringify(depict(evaluate(target, { kind: "pose", pose: target.presentation.defaultPose }, { kind: "scale", scale: { denominator: 50 } }), { ...defaultDepictionOptions("realistic", "light-line", language, 50, "elevation"), representation: { kind: "scale", scale: { denominator: 50 } } }).layers.flatMap((layer) => layer.items.flatMap((item) => (item.kind === "path" && item.id.startsWith("shape:") ? [[item.id, item.commands]] : []))));
        const longDiffers = shapesOf(labelled(long), "en") !== shapesOf(labelled(long), "de");
        const shortEqual = shapesOf(labelled({ en: "B-B", de: "B-B" }), "en") === shapesOf(labelled({ en: "B-B", de: "B-B" }), "de");
        assert.ok(longDiffers);
        assert.ok(shortEqual);
        return { projection: { differentLabelsRefused: true, equalLabelsAccepted: true, shapesDifferForDifferentLabels: longDiffers, shapesEqualForEqualLabels: shortEqual } };
      },
    },
    "declared-sections": {
      subject: async () => {
        const assets = await assetsOf();
        const ids = [...Object.keys(vectors.catalog), ...Object.keys(vectors.elevationCatalog)];
        for (const id of ids) {
          assert.deepEqual(validateAsset(assets.get(id)!).filter((issue) => issue.code === "section-label-language"), [], id);
          assert.deepEqual(validateAsset(assets.get(id)!).filter((issue) => issue.code === "section-plane-outside"), [], id);
        }
        return { projection: { ids: [...ids].sort(), noLabelLanguageIssues: true, noPlaneIssues: true } };
      },
    },
    "cast-index": {
      subject: async () => {
        const manifest = { version: 1, casts: { door: { asset: "sliding-door", pose: "closed", view: "dark-line", theme: "dark", viewpoint: "plan", scale: 100 }, side: { asset: "sliding-door", pose: "closed", view: "dark-line", theme: "dark", viewpoint: "elevation", scale: 100 } } };
        return withScratch(async (directory) => {
          const [door, side] = (await exportCast(manifest, ["door", "side"], directory, { catalog: DEFAULT_CATALOG_ROOT })) as readonly CastIndex[];
          assert.deepEqual(door!.section, { plane: 1, label: { en: "A-A", de: "A-A" } });
          assert.equal(side!.section, undefined);
          const written = JSON.parse(readFileSync(join(directory, "door", "🔣️.json"), "utf8")).section.plane;
          assert.equal(written, 1);
          return { projection: { plan: door!.section, sideHasSection: side!.section !== undefined, indexFilePlane: written } };
        });
      },
    },
  },
});
