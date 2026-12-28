/** 🏠️ House drawings: the mirrored reverse elevation, the markers the plan and the section host, the heavy pen of the cut, the point to region distance of the agreement rule and the section turned about the vertical axis (its cut of the volume, its marker in the plan, its agreement).
 *
 * THE REFERENCE is shapely (🐍️.py, the oracle) and the hand-computed numbers of the fixture.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🏠️house-drawings/🔣️.json — the vectors
 */
import assert from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import type { DrawingText, Hatch, Shape } from "../../🧬️schema/🟦️.ts";
import type { DrawingItem, DrawingScene } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { defaultDepictionOptions, depictDrawing, type DrawingOptions } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { Canvas, TEXT_SLACK } from "../../🔨️modules/🎨️depiction/🧱️canvas/🟦️.ts";
import { textWidthMm } from "../../🔨️modules/📐️units/🟦️.ts";
import { checkVolumes } from "../../🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";
import { distanceToRegion, measureCutAgreement, volumeCut } from "../../🔨️modules/🎨️depiction/🏛️drawing/📏️agreement/🟦️.ts";
import { validateAsset, validateDrawings } from "../../🔨️modules/🗂️catalog/🟦️.ts";
import { DEFAULT_PRINT_PROFILE } from "../../🔨️modules/🖨️representation/🟦️.ts";
import { defaultShapes, rolesAssetWith } from "../../🧫️fixtures/🧱️synthetic-figure/🟦️.ts";
import { fixture } from "../🧰️support/🧰️.ts";

type Vectors = {
  denominator: number;
  mirrored: { drawing: string; text: { id: string; en: string; de: string; forwardMm: [number, number] } };
  markers: { id: string; drawing: string; marker: string; letters: string[] }[];
  distances: { groups: number[][][][]; points: [number, number][] };
  rotated: { text: string; sizeMm: number; widthMm: number; placements: { id: string; drawing: string; x: number; y: number; anchor: "start" | "middle" | "end"; rotationDeg: number }[]; extents: { name: string; anchor: "start" | "middle" | "end"; rotationDeg: number }[] };
  turned: {
    denominator: number;
    angleDeg: number;
    plane: number;
    label: string;
    heightM: number;
    boxesM: { id: string; x: [number, number]; z: [number, number] }[];
    drawnM: [number, number][];
    unturnedM: [number, number][];
    cut: { rectsM: number[][]; areaM2: number };
    marker: { line: number[]; ends: number[][]; tips: number[]; letters: { text: string; anchor: string; at: number[] }[] };
    rule: { name: string; shiftM: number; turned: boolean; agrees: boolean; outsideMm: number }[];
  };
  paperMask: { denominator: number; field: { x: number; y: number; w: number; h: number }; mask: Shape; hatch: Hatch };
  cutRule: { denominator: number; plane: number; boxM: [number, number, number]; cases: { name: string; shiftM: number; cut: boolean; agrees: boolean; outsideMm: number }[] };
};
type PathItem = Extract<DrawingItem, { kind: "path" }>;
type TextItem = Extract<DrawingItem, { kind: "text" }>;

const vectors = fixture<Vectors>("🏠️house-drawings");
const r3 = (value: number): number => Math.round(value * 1000) / 1000 + 0;
const box = (id: string, w: number, h: number, cut = false): Shape => ({ id, bone: "ground", role: "body", z: 0, filled: true, tone: 0.5, kind: "rect", x: 0, y: 0, w, h, ...(cut ? { cut: true } : {}) }) as Shape;

const turned = (id: string): DrawingText => {
  const p = vectors.rotated.placements.find((candidate) => candidate.id === id)!;
  return { kind: "text", id, x: p.x, y: p.y, text: { en: vectors.rotated.text, de: "Wohnen" }, sizeMm: vectors.rotated.sizeMm, anchor: p.anchor, rotationDeg: p.rotationDeg };
};

const house = rolesAssetWith(undefined, (rep) => ({
  ...rep,
  drawings: [
    { id: "ground-plan", kind: "floor-plan", title: { en: "Ground floor", de: "Erdgeschoss" }, viewpoint: "plan", facing: "forward", section: { plane: 1, label: { en: "P-P", de: "P-P" } }, geometry: [box("walls", 6, 4, true), turned("chain")] },
    { id: "long-section", kind: "section", title: { en: "Section A-A", de: "Schnitt A-A" }, viewpoint: "elevation", facing: "reverse", section: { plane: 2, label: { en: "A-A", de: "A-A" } }, geometry: [box("shell", 6, 3, true), box("slab", 6, 0.2)] },
    { id: "south", kind: "elevation", title: { en: "South", de: "Süd" }, viewpoint: "elevation", facing: "reverse", geometry: [box("facade", 6, 3), { kind: "text", id: "room", x: 1, y: 1, text: { en: "Living", de: "Wohnen" } }, turned("tilt"), turned("down"), turned("up")] },
  ],
}) as never);

const wing = vectors.turned;
const wingVolumes = { [`${wing.denominator}`]: { status: "authored", denominator: wing.denominator, body: wing.boxesM.map((b) => ({ id: b.id, kind: "box", bone: "ground", material: "skin", role: "body", tone: 0.5, size: [b.x[1] - b.x[0], wing.heightM, b.z[1] - b.z[0]], transform: { translation: [(b.x[0] + b.x[1]) / 2, wing.heightM / 2, (b.z[0] + b.z[1]) / 2] } })), thermal: [], structure: [], decisions: [] } };
const wingHouse = (spans: readonly (readonly [number, number])[]) =>
  ({
    ...rolesAssetWith(undefined, (rep) => ({
      ...rep,
      drawings: [
        { id: "wing-plan", kind: "floor-plan", title: { en: "Plan", de: "Grundriss" }, viewpoint: "plan", facing: "forward", geometry: wing.boxesM.map((b) => ({ ...box(b.id, b.x[1] - b.x[0], b.z[1] - b.z[0]), x: b.x[0], y: b.z[0] })) },
        { id: "wing-section", kind: "section", title: { en: "Section T-T", de: "Schnitt T-T" }, viewpoint: "elevation", facing: "forward", section: { plane: wing.plane, angleDeg: wing.angleDeg, label: { en: wing.label, de: wing.label } }, geometry: spans.map(([from, to], i) => ({ ...box(`cut-${i}`, to - from, wing.heightM, true), x: from })) },
      ],
    }) as never),
    volumes: wingVolumes,
  }) as never;

const masking = vectors.paperMask;
const maskHouse = (mask: Shape | null, inView = false) =>
  rolesAssetWith(undefined, (rep) => (rep.denominator !== masking.denominator ? rep : {
    ...rep,
    hatches: [masking.hatch],
    geometry: inView && mask !== null ? { ...rep.geometry, plan: [...defaultShapes(), mask] } : rep.geometry,
    drawings: [{ id: "field-plan", kind: "floor-plan", title: { en: "Plan", de: "Grundriss" }, viewpoint: "plan", facing: "forward", geometry: [{ ...box("field", masking.field.w, masking.field.h), hatch: masking.hatch.id }, ...(mask === null || inView ? [] : [mask])] }],
  } as never));
const lengthOf = (scene: DrawingScene, prefix: string): number =>
  items(scene).reduce((total, item) => {
    if (item.kind !== "path" || !item.id.startsWith(prefix)) return total;
    let at = { x: 0, y: 0 };
    let start = at;
    let sum = 0;
    for (const c of item.commands) {
      const next = c.op === "Z" ? start : (c as { x: number; y: number });
      if (c.op === "M") start = next;
      else sum += Math.hypot(next.x - at.x, next.y - at.y);
      at = next;
    }
    return total + sum;
  }, 0);
const maskIssues = (asset: ReturnType<typeof maskHouse>): string[] => validateAsset(asset).filter((issue) => issue.code === "shape-mask").map((issue) => issue.path.replace(/\[\d+\]\.mask$|\[\d+\]$/u, ""));

const sceneOf = (id: string): DrawingScene => depictDrawing(house, vectors.denominator, id, defaultDepictionOptions("realistic", "dark-line", "en", vectors.denominator) as DrawingOptions);
const items = (scene: DrawingScene): DrawingItem[] => scene.layers.flatMap((layer) => layer.items);
const pathOf = (scene: DrawingScene, id: string): PathItem => items(scene).find((item): item is PathItem => item.kind === "path" && item.id === id)!;
const textOf = (scene: DrawingScene, id: string): TextItem => items(scene).find((item): item is TextItem => item.kind === "text" && item.id === id)!;
const relative = (scene: DrawingScene, item: PathItem): [number, number][] => item.commands.filter((c) => c.op !== "Z").map((c) => [r3(c.x - scene.metadata.origin.xMm), r3(c.y - scene.metadata.origin.yMm)]);
const flat = (points: readonly (readonly [number, number])[]): number[] => points.flatMap((p) => [...p]);
const boundsOf = (points: readonly (readonly [number, number])[]): number[] => [Math.min(...points.map((p) => p[0])), Math.min(...points.map((p) => p[1])), Math.max(...points.map((p) => p[0])), Math.max(...points.map((p) => p[1]))].map(r3);

function markerOf(scene: DrawingScene, id: string, down: boolean) {
  const prefix = `section:${id}`;
  const line = flat(relative(scene, pathOf(scene, `${prefix}:line`)));
  const ends = [0, 1].map((i) => flat(relative(scene, pathOf(scene, `${prefix}:end-${i}`))));
  const tips = [0, 1].flatMap((i) => {
    const outline = relative(scene, pathOf(scene, `${prefix}:arrow-${i}`));
    return outline.reduce((best, p) => (down ? p[1] > best[1] : p[1] < best[1]) ? p : best);
  });
  const letters = [0, 1].map((i) => textOf(scene, `${prefix}:letter-${i}`).text);
  return { line, ends, tips, letters };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "paper-mask": {
      subject: () => {
        const depicted = (mask: Shape | null, view: "light-line" | "light-solid"): DrawingScene => depictDrawing(maskHouse(mask), masking.denominator, "field-plan", defaultDepictionOptions("realistic", view, "en", masking.denominator) as DrawingOptions);
        const schema = JSON.parse(readFileSync(new URL("../../🧬️schema/🔣️.json", import.meta.url), "utf8"));
        const ajv = new Ajv({ strict: true });
        ajv.addSchema(schema);
        const views = (["light-line", "light-solid"] as const).map((view) => {
          const scene = depicted(masking.mask, view);
          const open = depicted(null, view);
          const fill = pathOf(scene, "shape:mask");
          return { view, paper: fill.fill?.color === scene.background, stroked: fill.stroke !== undefined || items(scene).some((item) => item.id.startsWith("outline:mask")), hatchKept: Math.round((lengthOf(scene, "hatch:field") / lengthOf(open, "hatch:field")) * 100) / 100, outlineMm: Math.round(lengthOf(scene, "outline:field")) };
        });
        return { projection: { schema: ajv.validate({ $ref: `${schema.$id}#/$defs/Shape` }, masking.mask), views, printFindings: validateDrawings(maskHouse(masking.mask), DEFAULT_PRINT_PROFILE).length, inDrawing: maskIssues(maskHouse(masking.mask)), inView: maskIssues(maskHouse(masking.mask, true)), unfilled: maskIssues(maskHouse({ ...masking.mask, filled: false })) } };
      },
    },
    "mirrored-elevation": {
      subject: () => {
        const scene = sceneOf(vectors.mirrored.drawing);
        const text = textOf(scene, `text:${vectors.mirrored.text.id}`);
        assert.equal(text.text, vectors.mirrored.text.en);
        return { projection: { bounds: boundsOf(relative(scene, pathOf(scene, "outline:facade:0"))), text: { at: [r3(text.x - scene.metadata.origin.xMm), r3(text.y - scene.metadata.origin.yMm)], anchor: text.anchor } } };
      },
    },
    "hosted-markers": {
      subject: () => {
        const out: Record<string, unknown> = {};
        for (const m of vectors.markers) {
          const marker = markerOf(sceneOf(m.drawing), m.marker, m.drawing === "long-section");
          assert.deepEqual(marker.letters, m.letters);
          out[m.id] = marker;
        }
        return { projection: out };
      },
    },
    "rotated-text": {
      subject: () => {
        const { text, sizeMm, widthMm, placements, extents } = vectors.rotated;
        assert.ok(Math.abs(textWidthMm(text, sizeMm) * TEXT_SLACK - widthMm) < 1e-6);
        const placed = placements.map((p) => {
          const scene = sceneOf(p.drawing);
          const item = textOf(scene, `text:${p.id}`);
          return { id: p.id, rotationDeg: r3(item.rotationDeg ?? 0), anchor: item.anchor, at: [r3(item.x - scene.metadata.origin.xMm), r3(item.y - scene.metadata.origin.yMm)] };
        });
        const boxes = extents.map((e) => {
          const canvas = new Canvas();
          canvas.text("annotations", "t", { x: 0, y: 0 }, text, sizeMm, "#000", { anchor: e.anchor, rotationDeg: e.rotationDeg });
          const b = canvas.box!;
          return { name: e.name, box: [b.minX, b.minY, b.maxX, b.maxY].map(r3) };
        });
        return { projection: { placed, boxes } };
      },
    },
    "cut-pen": {
      subject: () => {
        const scene = sceneOf("long-section");
        const width = (id: string): number => pathOf(scene, id).stroke!.widthMm;
        return { projection: { cut: width("outline:shell:0"), uncut: width("outline:slab:0") } };
      },
    },
    "cut-rule": {
      subject: () => {
        const { denominator, plane, boxM, cases } = vectors.cutRule;
        const out = cases.map((c) => {
          const asset = rolesAssetWith(undefined, (rep) => ({
            ...rep,
            drawings: [{ id: "cut-plan", kind: "floor-plan", title: { en: "Cut plan", de: "Schnittplan" }, viewpoint: "plan", facing: "forward", section: { plane, label: { en: "P-P", de: "P-P" } }, geometry: [{ ...box("walls", boxM[0], boxM[2], c.cut), x: -boxM[0] / 2 + c.shiftM, y: -boxM[2] / 2 }] }],
          }) as never);
          const volumes = { [`${denominator}`]: { status: "authored", denominator, body: [{ id: "box", kind: "box", bone: "ground", material: "skin", role: "body", tone: 0.5, size: boxM, transform: { translation: [0, boxM[1] / 2, 0] } }], thermal: [], structure: [], decisions: [] } };
          const measured = measureCutAgreement({ ...asset, volumes } as never, denominator, "cut-plan");
          const found = checkVolumes({ ...asset, volumes } as never, { scale: denominator as 100, rules: ["volumes-drawing-cut"] });
          assert.equal(found.length === 0, measured.agrees);
          for (const f of found) assert.ok(f.message.en.length * f.message.de.length > 0 && f.rule === "volumes-drawing-cut");
          return { name: c.name, agrees: measured.agrees, outsideMm: r3(measured.outsideMm) };
        });
        return { projection: out };
      },
    },
    "turned-cut": {
      subject: () => {
        const loops = volumeCut(wingHouse(wing.drawnM), wing.denominator, "wing-section").flat();
        const area = (loop: readonly { x: number; y: number }[]): number => Math.abs(loop.reduce((sum, p, i) => sum + p.x * loop[(i + 1) % loop.length]!.y - loop[(i + 1) % loop.length]!.x * p.y, 0)) / 2;
        const projection = { rects: loops.map((loop) => boundsOf(loop.map((p) => [p.x, p.y] as const))).sort((a, b) => a[0]! - b[0]!), areaM2: r3(loops.reduce((sum, loop) => sum + area(loop), 0)) };
        assert.deepEqual(projection, { rects: wing.cut.rectsM, areaM2: wing.cut.areaM2 });
        return { projection };
      },
    },
    "turned-marker": {
      subject: () => {
        const scene = depictDrawing(wingHouse(wing.drawnM), wing.denominator, "wing-plan", defaultDepictionOptions("realistic", "dark-line", "en", wing.denominator) as DrawingOptions);
        const prefix = "section:wing-section";
        const line = relative(scene, pathOf(scene, `${prefix}:line`));
        const tips = [0, 1].flatMap((i) => relative(scene, pathOf(scene, `${prefix}:arrow-${i}`)).reduce((best, p) => (Math.hypot(p[0] - line[i]![0], p[1] - line[i]![1]) > Math.hypot(best[0] - line[i]![0], best[1] - line[i]![1]) ? p : best)));
        const letters = [0, 1].map((i) => {
          const item = textOf(scene, `${prefix}:letter-${i}`);
          return { text: item.text, anchor: item.anchor, at: [r3(item.x - scene.metadata.origin.xMm), r3(item.y - scene.metadata.origin.yMm)] };
        });
        const projection = { line: flat(line), ends: [0, 1].map((i) => flat(relative(scene, pathOf(scene, `${prefix}:end-${i}`)))), tips, letters };
        assert.deepEqual(projection, wing.marker);
        return { projection };
      },
    },
    "turned-cut-rule": {
      subject: () => ({
        projection: wing.rule.map((c) => {
          const asset = wingHouse((c.turned ? wing.drawnM : wing.unturnedM).map(([from, to]) => [from + c.shiftM, to + c.shiftM] as const));
          const measured = measureCutAgreement(asset, wing.denominator, "wing-section");
          const found = checkVolumes(asset, { scale: wing.denominator as 100, rules: ["volumes-drawing-cut"] });
          assert.equal(found.length === 0, measured.agrees);
          assert.deepEqual([measured.agrees, r3(measured.outsideMm)], [c.agrees, c.outsideMm]);
          return { name: c.name, agrees: measured.agrees, outsideMm: r3(measured.outsideMm) };
        }),
      }),
    },
    "cut-distance": {
      subject: () => {
        const groups = vectors.distances.groups.map((loops) => loops.map((loop) => loop.map(([x, y]) => ({ x: x!, y: y! }))));
        return { projection: vectors.distances.points.map((p) => r3(distanceToRegion({ x: p[0], y: p[1] }, groups))) };
      },
    },
  },
});
