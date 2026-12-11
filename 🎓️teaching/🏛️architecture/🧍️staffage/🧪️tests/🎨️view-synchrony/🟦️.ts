/** 🎨️ All seven views of one state share identical shape geometry (relative to the model origin) and keep value labels clear of each other and of the drawing; the subject judges with plain arithmetic, mathjs (the oracle) with its own.
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://mathjs.org/docs/reference/functions.html
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { create, all } from "mathjs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { VIEWS, type DrawingItem, type DrawingScene } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { defaultDepictionOptions, depictAll } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { PLANAR_VIEWPOINTS, type Asset } from "../../🧬️schema/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { toneColour } from "../../🔨️modules/🎨️depiction/🖍️palette/🟦️.ts";
import { labelBudget } from "../../🔨️modules/🎨️depiction/🧱️canvas/🟦️.ts";
import { sampleState, unchecked } from "../../🧫️fixtures/🧱️synthetic-figure/🟦️.ts";

type Ops = { sub: (a: number, b: number) => number; div: (a: number, b: number) => number; mul: (a: number, b: number) => number; abs: (a: number) => number; less: (a: number, b: number) => boolean };
const native: Ops = { sub: (a, b) => a - b, div: (a, b) => a / b, mul: (a, b) => a * b, abs: Math.abs, less: (a, b) => a < b };
const math = create(all);
const library: Ops = { sub: (a, b) => math.subtract(a, b) as number, div: (a, b) => math.divide(a, b) as number, mul: (a, b) => math.multiply(a, b) as number, abs: (a) => math.abs(a) as number, less: (a, b) => math.smaller(a, b) as boolean };

const plainOptions = (...args: Parameters<typeof defaultDepictionOptions> extends [unknown, ...infer Rest] ? Rest : never) => unchecked(defaultDepictionOptions("realistic", ...args));
const items = (scene: DrawingScene): DrawingItem[] => scene.layers.flatMap((l) => l.items);
const OAK = (JSON.parse(readFileSync(new URL("../../🗂️catalog/🌳️vegetation/english-oak/🔣️.json", import.meta.url), "utf8")) as { asset: Asset }).asset;
const oakAt = (denominator: number) => evaluate(OAK, { kind: "pose", pose: "windy" }, { kind: "scale", scale: { denominator } });

const modelGeometry = (scene: DrawingScene, o: Ops): Map<string, number[]> => {
  const { origin, mmPerMetre: k } = scene.metadata;
  const out = new Map<string, number[]>();
  for (const i of items(scene)) {
    if (i.kind !== "path" || !i.id.startsWith("shape:")) continue;
    out.set(i.id, i.commands.flatMap((c) => (c.op === "Z" ? [] : [o.div(o.sub(c.x, origin.xMm), k), o.div(o.sub(origin.yMm, c.y), k)])));
  }
  return out;
};

type Box = { x0: number; x1: number; y0: number; y1: number };
const boxOf = (t: Extract<DrawingItem, { kind: "text" }>, o: Ops): Box => ({ x0: t.x, x1: t.x + o.mul(o.mul(t.text.length, t.sizeMm), 0.56), y0: t.y - o.mul(t.sizeMm, 0.8), y1: t.y + o.mul(t.sizeMm, 0.2) });
const overlaps = (boxes: Box[], o: Ops): number => {
  let n = 0;
  boxes.forEach((a, i) => boxes.slice(i + 1).forEach((b) => { if (o.less(a.x0, b.x1) && o.less(b.x0, a.x1) && o.less(a.y0, b.y1) && o.less(b.y0, a.y1)) n += 1; }));
  return n;
};
const textsOf = (scene: DrawingScene) => items(scene).flatMap((i) => (i.kind === "text" ? [i] : []));
const sameCoordinates = (a: number[], b: number[] | undefined, o: Ops): boolean => b !== undefined && a.length === b.length && a.every((v, i) => o.less(o.abs(o.sub(v, b[i]!)), 5e-7));

const identical = (denominator: number, viewpoint: (typeof PLANAR_VIEWPOINTS)[number], o: Ops) => {
  const scenes = depictAll(sampleState("carry-bag", denominator), { ...plainOptions("light-line", "en", denominator, viewpoint) });
  const reference = modelGeometry(scenes["light-solid"], o);
  let mismatched = 0;
  let extra = 0;
  for (const view of VIEWS) {
    const g = modelGeometry(scenes[view], o);
    for (const [id, coords] of g) if (reference.has(id) && !sameCoordinates(coords, reference.get(id), o)) mismatched += 1;
    extra += [...g.keys()].filter((id) => !reference.has(id)).length;
  }
  return { denominator, viewpoint, shapes: reference.size, mismatched, extra };
};

const languages = (denominator: number, viewpoint: (typeof PLANAR_VIEWPOINTS)[number], o: Ops) => {
  const state = sampleState("carry-bag", denominator);
  const en = depictAll(state, { ...plainOptions("light-line", "en", denominator, viewpoint) });
  const de = depictAll(state, { ...plainOptions("light-line", "de", denominator, viewpoint) });
  let keysEqual = true;
  let mismatched = 0;
  for (const view of VIEWS) {
    const a = modelGeometry(en[view], o);
    const b = modelGeometry(de[view], o);
    if (JSON.stringify([...a.keys()]) !== JSON.stringify([...b.keys()])) keysEqual = false;
    for (const [id, coords] of a) if (!sameCoordinates(coords, b.get(id), o)) mismatched += 1;
  }
  return { denominator, viewpoint, keysEqual, mismatched };
};

const labels = (viewpoint: (typeof PLANAR_VIEWPOINTS)[number], o: Ops) => {
  const scenes = depictAll(sampleState("carry-bag", 50), { ...plainOptions("forces", "en", 50, viewpoint) });
  return (["forces", "moments", "thermal"] as const).map((view) => {
    const texts = textsOf(scenes[view]);
    const boxes = texts.filter((t) => t.id.includes(":label")).map((t) => boxOf(t, o));
    return { view, texts: texts.length, rawFloats: texts.filter((t) => /\d{9,}|e-\d/u.test(t.text)).length, labels: boxes.length, overlaps: overlaps(boxes, o) };
  });
};

const budget = (o: Ops) =>
  [50, 100, 200, 500]
    .filter((d) => OAK.representations[`${d}` as "50"].status === "authored")
    .map((denominator) => {
      const scenes = depictAll(oakAt(denominator), { ...plainOptions("forces", "en", denominator) });
      return {
        denominator,
        views: (["forces", "moments"] as const).map((view) => {
          const found = textsOf(scenes[view]).filter((i) => i.id.endsWith(":label") && !i.id.startsWith("freebody"));
          const required = found.filter((l) => /reaction|Reaction/u.test(l.id)).length;
          return { view, withinBudget: found.length <= Math.max(labelBudget(denominator), required), overlaps: overlaps(found.map((t) => boxOf(t, o)), o) };
        }),
      };
    });

const foliage = () => {
  const state = oakAt(100);
  const scenes = depictAll(state, { ...plainOptions("forces", "en", 100) });
  const shapes = state.shapes.elevation.filter((e) => e.closed && e.shape.filled && OAK.thermal.regions.find((r) => r.id === e.shape.region)?.kind === "foliage");
  const views = (["forces", "moments"] as const).map((view) => {
    const fills = new Map(items(scenes[view]).flatMap((i) => (i.kind === "path" && i.fill ? [[i.id, i.fill] as const] : [])));
    const wrong = shapes.filter((e) => { const fill = fills.get(`shape:${e.shape.id}`); return fill !== undefined && fill.color !== toneColour("light", e.shape.tone); }).length;
    return { view, wrong };
  });
  return { foliage: shapes.length > 0, views };
};

const distributed = () => {
  const texts = textsOf(depictAll(oakAt(50), { ...plainOptions("forces", "en", 50) }).forces).map((i) => i.text);
  return { distributedAtMostTwo: texts.filter((t) => /distributed/u.test(t)).length <= 2, numbered: texts.filter((t) => /#\d/u.test(t)).length };
};

const identicalRows = (o: Ops) => [100, 50].flatMap((d) => PLANAR_VIEWPOINTS.map((v) => identical(d, v, o)));
const languageRows = (o: Ops) => [500, 50].flatMap((d) => PLANAR_VIEWPOINTS.map((v) => languages(d, v, o)));
const labelRows = (o: Ops) => PLANAR_VIEWPOINTS.map((v) => ({ viewpoint: v, views: labels(v, o) }));

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "identical-geometry": {
      subject: () => {
        const rows = identicalRows(native);
        for (const r of rows) {
          assert.ok(r.shapes > 5, `${r.viewpoint} 1:${r.denominator} shapes`);
          assert.equal(r.mismatched, 0);
          assert.equal(r.extra, 0);
        }
        return { projection: rows };
      },
      oracle: () => ({ projection: identicalRows(library) }),
    },
    "language-independent-geometry": {
      subject: () => {
        const rows = languageRows(native);
        for (const r of rows) {
          assert.equal(r.keysEqual, true);
          assert.equal(r.mismatched, 0);
        }
        return { projection: rows };
      },
      oracle: () => ({ projection: languageRows(library) }),
    },
    labels: {
      subject: () => {
        const rows = labelRows(native);
        for (const r of rows) for (const v of r.views) {
          assert.equal(v.rawFloats, 0);
          assert.equal(v.overlaps, 0);
        }
        return { projection: rows };
      },
      oracle: () => ({ projection: labelRows(library) }),
    },
    "label-budget": {
      subject: () => {
        const rows = budget(native);
        for (const r of rows) for (const v of r.views) {
          assert.equal(v.withinBudget, true);
          assert.equal(v.overlaps, 0);
        }
        return { projection: rows };
      },
      oracle: () => ({ projection: budget(library) }),
    },
    "foliage-neutral": {
      subject: () => {
        const result = foliage();
        assert.equal(result.foliage, true);
        for (const v of result.views) assert.equal(v.wrong, 0);
        return { projection: result };
      },
      oracle: () => ({ projection: foliage() }),
    },
    "distributed-load": {
      subject: () => {
        const result = distributed();
        assert.equal(result.distributedAtMostTwo, true);
        assert.equal(result.numbered, 0);
        return { projection: result };
      },
      oracle: () => ({ projection: distributed() }),
    },
  },
});
