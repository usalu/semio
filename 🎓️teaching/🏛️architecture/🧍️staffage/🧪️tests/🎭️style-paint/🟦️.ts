/** 🎭️ Style paint: every paint kind of `🎨️depiction/🎭️style` on one 20 mm square against hand-derived vectors, shapely (band areas, dot containment and coverage), an independent FNV-1a and mulberry32, and the MuPDF rasteriser (palette and coverage of the rendered pixels); plus the end-to-end style of a rendition fixture through `evaluate` and `depict`.
 * @see ./🐍️.py — the shapely and numpy oracle
 * @see ./🥒️.feature — the language-agnostic specification
 * @see ../../🧫️fixtures/🎭️style-paint/🔣️.json — the vectors */
import { writeFileSync } from "node:fs";
import sharp from "sharp";
import { join } from "node:path";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { expect, suite } from "../🧰️support/✅️suite.ts";
import type { Shape } from "../../🧬️schema/🟦️.ts";
import type { FileStyle, Rendition, StylePaint } from "../../🧬️schema/🎭️style/🟦️.ts";
import type { Asset } from "../../🧬️schema/🟦️.ts";
import type { DrawingScene, PathCommand } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { depict, defaultDepictionOptions } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { circleCommands } from "../../🔨️modules/🎨️depiction/📐️geometry/🟦️.ts";
import { Canvas } from "../../🔨️modules/🎨️depiction/🧱️canvas/🟦️.ts";
import { SCREEN_BLOCK } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { type PaintContext, type PaintItem, dotsIn, drawStyled, fillItems, outlineItems, prng, seedOf } from "../../🔨️modules/🎨️depiction/🎭️style/🟦️.ts";
import { StyleError } from "../../🔨️modules/🎨️depiction/🎭️style/🚫️error/🟦️.ts";
import { sharedOf, type Prepared } from "../../🔨️modules/🎨️depiction/🧩️shapes/🟦️.ts";
import { resolveSheet } from "../../🔨️modules/📤️export/📑️sheet/🟦️.ts";
import { writeSvg } from "../../🔨️modules/📤️export/🖼️svg/🟦️.ts";
import { writePdf } from "../../🔨️modules/📤️export/📕️pdf/🟦️.ts";
import { drawingScene, fixture, pixel, requireTool, STAFFAGE_ROOT, withScratch } from "../🧰️support/🧰️.ts";
import { inspectPdf, python, renderPdf, renderSvg } from "../🧰️support/🐍️.ts";
requireTool("uv");
const { it, describe, group, run: runChecks } = suite();

type SiteShape = { outer: number[][]; holes: number[][][] };
type Vectors = {
  readonly square: { readonly minMm: number; readonly maxMm: number; readonly weightMm: number };
  readonly palette: { readonly paper: { readonly light: string; readonly dark: string }; readonly ink: { readonly light: string; readonly dark: string }; readonly swatches: Readonly<Record<string, string>> };
  readonly shadow: { readonly x: number; readonly y: number };
  readonly variant: Readonly<Record<string, string>>;
  readonly greyCoverage: { readonly swatch: string; readonly expected: number; readonly tolerance: number; readonly areaTolerance: number };
  readonly paints: Readonly<Record<string, { readonly fill: StylePaint["fill"] }>>;
  readonly outlines: Readonly<Record<string, StylePaint["outline"]>>;
  readonly glow: { readonly widthFactors: readonly number[]; readonly opacities: readonly number[] };
  readonly seeds: readonly string[];
  readonly knockoutOrder: readonly string[];
  readonly outlineRoles: { readonly roles: readonly Shape["role"][]; readonly bodyInSolid: number; readonly detailInSolid: number; readonly bodyInLine: number };
  readonly site: { readonly fill: StylePaint["fill"]; readonly lawn: SiteShape; readonly small: SiteShape; readonly bounds: { readonly maxItems: number; readonly maxCommands: number; readonly maxSvgBytes: number; readonly maxPdfBytes: number; readonly maxSeconds: number } };
  readonly luminance: { readonly meanTolerance: number; readonly sampleMarginMm: number };
};

const V = fixture<Vectors>("🎭️style-paint");
const ORACLE = join(STAFFAGE_ROOT, "🧪️tests/🎭️style-paint/🐍️.py");
const { minMm: LO, maxMm: HI, weightMm } = V.square;
const ring = [{ x: LO, y: LO }, { x: HI, y: LO }, { x: HI, y: HI }, { x: LO, y: HI }];

const styleOf = (fill: StylePaint["fill"], outline: StylePaint["outline"] = V.outlines.uniform!, flat: readonly string[] = []): FileStyle =>
  ({
    id: "goofy",
    rendition: "file",
    paper: V.palette.paper,
    ink: V.palette.ink,
    swatches: Object.fromEntries(Object.entries(V.palette.swatches).map(([name, colour]) => [name, { title: { en: name, de: name }, light: colour, dark: colour, treated: !flat.includes(name) }])),
    paint: { fill, outline, light: { azimuthDeg: 135 } },
  }) as unknown as FileStyle;

const preparedOf = (swatch: string, id = "block", role: Shape["role"] = "body"): Prepared => ({
  shape: { id, bone: "b", role, z: 0, filled: true, tone: 0.5, kind: "rect", swatch } as unknown as Shape,
  rings: [ring],
  closed: true,
  box: { minX: LO, minY: LO, maxX: HI, maxY: HI },
  order: 0,
  occluder: null,
  weightMm,
  hatch: null,
  parent: null, paint: null, surface: null,
});

const context = (style: FileStyle, solid = true, viewpoint: "elevation" | "plan" = "elevation"): PaintContext => ({ style, theme: "light", solid, viewpoint, seedBase: "demo|goofy" });
const paintOf = (name: string, swatch: string, solid = true): readonly PaintItem[] => fillItems(preparedOf(swatch), context(styleOf(V.paints[name]!.fill), solid));

const points = (commands: readonly PathCommand[]): { x: number; y: number }[] => commands.flatMap((c) => (c.op === "Z" ? [] : [{ x: c.x, y: c.y }]));
const polygons = (commands: readonly PathCommand[]): { x: number; y: number }[][] => {
  const out: { x: number; y: number }[][] = [];
  for (const c of commands) {
    if (c.op === "M") out.push([{ x: c.x, y: c.y }]);
    else if (c.op !== "Z") out.at(-1)!.push({ x: c.x, y: c.y });
  }
  return out;
};
const area = (polygon: readonly { x: number; y: number }[]): number => Math.abs(polygon.reduce((sum, p, i) => sum + p.x * polygon[(i + 1) % polygon.length]!.y - polygon[(i + 1) % polygon.length]!.x * p.y, 0)) / 2;
const dotsOf = (item: PaintItem): { x: number; y: number; r: number }[] =>
  polygons(item.commands).map((polygon) => {
    const xs = polygon.map((p) => p.x);
    const ys = polygon.map((p) => p.y);
    return { x: (Math.min(...xs) + Math.max(...xs)) / 2, y: (Math.min(...ys) + Math.max(...ys)) / 2, r: (Math.max(...xs) - Math.min(...xs)) / 2 };
  });
type Dot = { x: number; y: number; r: number };
const cellsOf = (item: PaintItem): { screen: NonNullable<NonNullable<PaintItem["fill"]>["screen"]>; cells: { ia: number; ib: number; ja: number; jb: number }[] } => {
  const screen = item.fill!.screen!;
  const theta = (screen.angleDeg * Math.PI) / 180;
  const [u, n] = [{ x: Math.cos(theta), y: -Math.sin(theta) }, { x: Math.sin(theta), y: Math.cos(theta) }];
  const cells = polygons(item.commands).map((polygon) => {
    const a = polygon.map((p) => ((p.x - screen.origin.x) * u.x + (p.y - screen.origin.y) * u.y) / screen.spacingMm);
    const b = polygon.map((p) => ((p.x - screen.origin.x) * n.x + (p.y - screen.origin.y) * n.y) / screen.spacingMm);
    return { ia: Math.round(Math.min(...a) + 0.5), ib: Math.round(Math.max(...a) - 0.5), ja: Math.round(Math.min(...b) + 0.5), jb: Math.round(Math.max(...b) - 0.5) };
  });
  return { screen, cells };
};
const screenCount = (items: readonly PaintItem[]): number => items.filter((item) => item.fill?.screen).reduce((sum, item) => sum + cellsOf(item).cells.reduce((n, c) => n + (c.ib - c.ia + 1) * (c.jb - c.ja + 1), 0), 0);
const dotsOfPaint = (items: readonly PaintItem[]): Dot[] =>
  items.flatMap((item) => {
    if (!item.fill?.screen) return item.id.startsWith("tone-edge:") || item.id.startsWith("halftone:") ? dotsOf(item) : [];
    const { screen, cells } = cellsOf(item);
    const theta = (screen.angleDeg * Math.PI) / 180;
    const [u, n] = [{ x: Math.cos(theta), y: -Math.sin(theta) }, { x: Math.sin(theta), y: Math.cos(theta) }];
    const out: Dot[] = [];
    for (const c of cells) for (let i = c.ia; i <= c.ib; i++) for (let j = c.ja; j <= c.jb; j++) out.push({ x: screen.origin.x + (u.x * i + n.x * j) * screen.spacingMm, y: screen.origin.y + (u.y * i + n.y * j) * screen.spacingMm, r: screen.radiusMm });
    return out;
  });
const colours = (items: readonly PaintItem[]): string[] => items.flatMap((item) => [item.fill?.color, item.stroke?.color].filter((c): c is string => c !== undefined));

type ScreenExpectation = { radius: number; inside: number; full: number; partial: number; total: number };
const siteShape = (shape: SiteShape): Prepared => {
  const rings = [shape.outer, ...shape.holes].map((r) => r.map(([x, y]) => ({ x: x!, y: y! })));
  const all = rings.flat();
  return { ...preparedOf("grey", "lawn"), rings, box: { minX: Math.min(...all.map((p) => p.x)), minY: Math.min(...all.map((p) => p.y)), maxX: Math.max(...all.map((p) => p.x)), maxY: Math.max(...all.map((p) => p.y)) } };
};
const siteItems = (shape: SiteShape): readonly PaintItem[] => fillItems(siteShape(shape), context(styleOf(V.site.fill)));
const shadowSide = V.shadow;
const toneItem = paintOf("tone", "grey");
const halftoneItems = paintOf("halftone", "red");
const bandItems = paintOf("bands", "red");
const observed = {
  steps: 3,
  toneDots: dotsOfPaint(toneItem),
  smallDots: dotsOfPaint(siteItems(V.site.small)),
  smallCells: polygons(siteItems(V.site.small).find((item) => item.fill?.screen)!.commands),
  halftoneDots: dotsOf(halftoneItems.find((item) => item.id.startsWith("halftone:"))!),
  halftoneShift: { x: shadowSide.x * (V.paints.halftone!.fill as { misregisterMm: number }).misregisterMm, y: shadowSide.y * (V.paints.halftone!.fill as { misregisterMm: number }).misregisterMm },
};
type Expected = { site: ScreenExpectation; small: ScreenExpectation & { report: { count: number; inside: boolean; cellsInside: boolean } }; prng: { seed: string; hash: number; values: number[] }[]; squareArea: number; bandAreas: number[]; tone: { count: number; inside: boolean; unionArea: number }; halftone: { count: number; inside: boolean; shadowSide: boolean }; coverage: number; luminance: Record<string, number> };
const expected = await withScratch((directory) => {
  const file = join(directory, "observed.json");
  writeFileSync(file, JSON.stringify(observed));
  return JSON.parse(python(ORACLE, "geometry", [join(STAFFAGE_ROOT, "🧫️fixtures/🎭️style-paint/🔣️.json"), file])) as Expected;
});

const sceneOf = (items: readonly PaintItem[], widthMm = 30, heightMm = 30): DrawingScene => ({
  ...drawingScene(),
  metadata: { ...drawingScene().metadata, representation: { kind: "scale", denominator: 50, requested: 50, exact: true }, resolution: "authored", profile: "style-paint", omittedValues: 0, style: "goofy" },
  widthMm,
  heightMm,
  background: V.palette.paper.light,
  legends: [],
  layers: [{ id: "fill", title: { en: "Fill", de: "Füllung" }, items: items.map((item) => ({ kind: "path" as const, id: item.id, commands: item.commands, ...(item.fill ? { fill: item.fill } : {}), ...(item.stroke ? { stroke: item.stroke } : {}) })) }],
});
const raster = (items: readonly PaintItem[], perMm = 20, widthMm = 30, heightMm = 30) =>
  withScratch((directory) => {
    const file = join(directory, "scene.svg");
    writeFileSync(file, writeSvg(sceneOf(items, widthMm, heightMm)));
    return renderSvg(file, perMm);
  });
const rasterPdf = (items: readonly PaintItem[], perMm = 20, widthMm = 30, heightMm = 30) =>
  withScratch((directory) => {
    const file = join(directory, "scene.pdf");
    writeFileSync(file, writePdf([sceneOf(items, widthMm, heightMm)]));
    return renderPdf(file, perMm * 25.4);
  });
const tone = (items: readonly PaintItem[]): PaintItem => items.find((item) => item.fill?.screen !== undefined)!;
const referencePdf = (item: PaintItem, perMm: number, widthMm: number, heightMm: number) =>
  withScratch((directory) => {
    const screen = item.fill!.screen!;
    const spec = join(directory, "spec.json");
    const file = join(directory, "reference.pdf");
    writeFileSync(spec, JSON.stringify({ widthMm, heightMm, paper: V.palette.paper.light, ink: item.fill!.color, commands: item.commands, spacingMm: screen.spacingMm, angleDeg: screen.angleDeg, radiusMm: screen.radiusMm, origin: screen.origin, block: SCREEN_BLOCK }));
    python(join(STAFFAGE_ROOT, "🧪️tests/🧰️support/🐍️oracles/📕️pdf-reference.py"), "documents", [spec, file]);
    return renderPdf(file, perMm * 25.4);
  });
const linear = (c: number): number => ((c /= 255) <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
const lum = ([r, g, b]: readonly [number, number, number]): number => 0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b);
const hex = (c: string): [number, number, number] => [1, 3, 5].map((i) => Number.parseInt(c.slice(i, i + 2), 16)) as [number, number, number];
const near = (a: readonly number[], b: readonly number[], tolerance: number): boolean => a.every((v, i) => Math.abs(v - b[i]!) <= tolerance);

describe("🎲️ seeded streams", () => {
  group("seeded-streams");
  it("matches the independent FNV-1a and mulberry32 of the oracle", () => {
    for (const entry of expected.prng) {
      expect(seedOf(entry.seed)).toBe(entry.hash);
      const next = prng(seedOf(entry.seed));
      expect([next(), next(), next()]).toEqual(entry.values);
    }
  });
});

describe("🎨️ fills", () => {
  group("flat-wash");
  it("flat: one item in the swatch colour with the identity of the shape", () => {
    const items = paintOf("flat", "red");
    expect(items.map((item) => [item.id, item.fill?.color])).toEqual([["shape:block", V.palette.swatches.red]]);
  });

  it("wash: three translucent layers inside the jitter and one pooled edge darkened by 40 %", () => {
    const items = paintOf("wash", "red");
    expect(items.map((item) => item.id)).toEqual(["knockout:block", "shape:block", "wash:block:1", "wash:block:2", "edge:block"]);
    expect(items[0]!.fill).toEqual({ color: V.palette.paper.light });
    for (const item of items.slice(1, 4)) {
      expect(item.fill).toEqual({ color: V.palette.swatches.red, opacity: 0.4 });
      const p = points(item.commands)[0]!;
      expect(Math.abs(p.x - LO)).toBeLessThanOrEqual(0.3 + 1e-9);
      expect(Math.abs(p.y - LO)).toBeLessThanOrEqual(0.3 + 1e-9);
    }
    expect(new Set(items.slice(1, 4).map((item) => JSON.stringify(item.commands))).size).toBe(3);
    expect(items[4]!.stroke).toMatchObject({ color: V.variant["darker0.4Red"], opacity: 0.55 });
    expect(items[4]!.fill).toBeUndefined();
  });

  it("wash: the jitter is capped at 4 % of the minor extent of a small shape", () => {
    const small = { ...preparedOf("red"), rings: [[{ x: 0, y: 0 }, { x: 2, y: 0 }, { x: 2, y: 2 }, { x: 0, y: 2 }]], box: { minX: 0, minY: 0, maxX: 2, maxY: 2 } };
    for (const item of fillItems(small, context(styleOf(V.paints.wash!.fill))).slice(1, 4)) for (const q of points(item.commands)) expect(Math.min(Math.abs(q.x), Math.abs(q.x - 2))).toBeLessThanOrEqual(0.08 + 1e-9);
  });

  it("wash: the knock-outs of one bone sit together beneath its lowest shape, so its washes glaze and other bones stay hidden", () => {
    const shape = (id: string, bone: string, order: number): Prepared => ({ ...preparedOf("red", id), order, shape: { ...preparedOf("red", id).shape, bone } as Shape });
    const canvas = new Canvas();
    const ctx = { theme: "light", options: { view: "light-solid" }, state: { asset: { id: "demo" } }, colours: { ink: V.palette.ink.light } };
    drawStyled(canvas, ctx as never, [shape("a1", "b", 0), shape("c", "c", 1), shape("a2", "b", 2)], sharedOf(), { style: styleOf(V.paints.wash!.fill), rendition: {} as Rendition }, "elevation");
    const ids = canvas.finish(0).layers.find((layer) => layer.id === "fill")!.items.map((item) => item.id).filter((id) => /^(knockout|shape):/u.test(id));
    expect(ids).toEqual(V.knockoutOrder);
  });

  it("an untreated swatch is painted flat whatever the fill treatment", () => {
    for (const name of ["wash", "tone", "bands", "halftone"]) expect(fillItems(preparedOf("red"), context(styleOf(V.paints[name]!.fill, V.outlines.uniform, ["red"]))).map((item) => [item.id, item.fill?.color])).toEqual([["shape:block", V.palette.swatches.red]]);
  });

  group("screentone");
  it("tone: spot black for ink, paper for white, a paper base with ink dots for 42 % grey", () => {
    expect(paintOf("tone", "black").map((item) => [item.id, item.fill?.color])).toEqual([["shape:block", V.palette.ink.light]]);
    expect(paintOf("tone", "white").map((item) => [item.id, item.fill?.color])).toEqual([["shape:block", V.palette.paper.light]]);
    expect(toneItem.map((item) => [item.id, item.fill?.color])).toEqual([["shape:block", V.palette.paper.light], ["tone:block", V.palette.ink.light], ["tone-edge:block", V.palette.ink.light]]);
    expect(expected.coverage).toBeCloseTo(V.greyCoverage.expected, 3);
  });

  it("tone: every dot lies inside the square (shapely) and the inked area is the coverage of the swatch", () => {
    expect(expected.tone.inside).toBe(true);
    expect(expected.tone.count).toBeGreaterThan(500);
    const ratio = expected.tone.unionArea / expected.squareArea;
    expect(Math.abs(ratio - V.greyCoverage.expected) / V.greyCoverage.expected).toBeLessThan(V.greyCoverage.areaTolerance);
  });

  it("tone: a large shape is covered completely at the exact spacing, by one screen of a single rectangle and the dots along the edge", () => {
    const side = 100;
    const big = { ...preparedOf("grey"), rings: [[{ x: 0.5, y: 0.5 }, { x: side + 0.5, y: 0.5 }, { x: side + 0.5, y: side + 0.5 }, { x: 0.5, y: side + 0.5 }]], box: { minX: 0.5, minY: 0.5, maxX: side + 0.5, maxY: side + 0.5 } };
    const items = fillItems(big, context(styleOf({ kind: "tone", dotMm: 0.5, spacingMm: 1, angleDeg: 0 })));
    expect(items.map((item) => item.id)).toEqual(["shape:block", "tone:block", "tone-edge:block"]);
    expect(items[1]!.commands.length).toBe(5);
    const dots = dotsOfPaint(items);
    expect(dots.length).toBe(side * side);
    expect(Math.max(...dots.map((d) => d.x))).toBeCloseTo(side, 6);
    expect(Math.max(...dots.map((d) => d.y))).toBeCloseTo(side, 6);
  });

  group("bands");
  it("bands: three bands towards the shadow, each a half-plane clip whose area shapely reproduces", () => {
    expect(bandItems.map((item) => [item.id, item.fill?.color])).toEqual([["shape:block", V.palette.swatches.red], ["band:block:1", V.variant.mid], ["band:block:2", V.variant["darker0.4Red"]]]);
    bandItems.slice(1).forEach((item, i) => expect(polygons(item.commands).reduce((sum, polygon) => sum + area(polygon), 0)).toBeCloseTo(expected.bandAreas[i]!, 6));
    expect(expected.bandAreas[1]!).toBeLessThan(expected.bandAreas[0]!);
  });

  group("halftone");
  it("halftone: the colour plate is shifted by the misregistration along the shadow, the dots sit on the shadow side in the darker ink", () => {
    const [plate, dots] = halftoneItems;
    const first = points(plate!.commands)[0]!;
    expect(first.x).toBeCloseTo(LO + observed.halftoneShift.x, 9);
    expect(first.y).toBeCloseTo(LO + observed.halftoneShift.y, 9);
    expect(plate!.fill!.color).toBe(V.palette.swatches.red);
    expect(dots!.fill!.color).toBe(V.variant.halftoneInk);
    expect(expected.halftone).toMatchObject({ inside: true, shadowSide: true });
    expect(expected.halftone.count).toBeGreaterThan(100);
  });

  group("flat-wash");
  it("halftone: every dot is drawn out, so no tile and no seam exists in the SVG or the PDF at any zoom", () => {
    expect(halftoneItems.some((item) => item.fill?.screen !== undefined)).toBe(false);
    expect(writeSvg(sceneOf(halftoneItems), { compact: true })).not.toContain("<pattern");
    expect(Buffer.from(writePdf([sceneOf(halftoneItems)])).toString("latin1")).not.toContain("/PatternType");
  });

  it("a line view fills with the paper of the style and a glazing shape in a line view with nothing and in a solid view with its opaque swatch", () => {
    const line = fillItems(preparedOf("red"), context(styleOf(V.paints.wash!.fill), false));
    expect(line.map((item) => [item.id, item.fill?.color])).toEqual([["shape:block", V.palette.paper.light]]);
    expect(fillItems(preparedOf("red", "pane", "glazing"), context(styleOf(V.paints.flat!.fill), false))).toEqual([]);
    expect(fillItems(preparedOf("red", "pane", "glazing"), context(styleOf(V.paints.wash!.fill), true))[0]!.fill).toEqual({ color: V.palette.swatches.red });
  });

  it("is bit-identical across runs and differs with the shape id and the viewpoint", () => {
    const a = fillItems(preparedOf("red"), context(styleOf(V.paints.wash!.fill)));
    expect(JSON.stringify(fillItems(preparedOf("red"), context(styleOf(V.paints.wash!.fill))))).toBe(JSON.stringify(a));
    expect(JSON.stringify(fillItems(preparedOf("red", "other"), context(styleOf(V.paints.wash!.fill))).map((i) => i.commands))).not.toBe(JSON.stringify(a.map((i) => i.commands)));
    expect(JSON.stringify(fillItems(preparedOf("red"), context(styleOf(V.paints.wash!.fill), true, "plan")).map((i) => i.commands))).not.toBe(JSON.stringify(a.map((i) => i.commands)));
  });

  it("refuses a swatch the style does not have, in both languages", () => {
    try {
      fillItems(preparedOf("nope"), context(styleOf(V.paints.flat!.fill)));
      expect.unreachable();
    } catch (error) {
      expect(error).toBeInstanceOf(StyleError);
      expect((error as StyleError).code).toBe("style-swatch-unknown");
      expect((error as StyleError).reason.de).toContain("Farbfläche");
    }
  });
});

describe("🖊️ outlines", () => {
  group("outlines");
  const run = { points: [...ring, ring[0]!].slice(0, 4), closed: true };
  const outline = (name: string, items = preparedOf("red")) => outlineItems(items, run, 0, context(styleOf(V.paints.flat!.fill, V.outlines[name]!)));

  it("uniform and brush: one stroke of pen times factor", () => {
    expect(outline("uniform").map((item) => [item.id, item.stroke!.widthMm, item.stroke!.cap])).toEqual([["outline:block:0", weightMm, "round"]]);
    expect(outline("brush")[0]!.stroke!.widthMm).toBeCloseTo(weightMm * 2.5, 12);
  });

  it("roles: a role left out has no key line in the solid views, every role has one in the line views", () => {
    const style = styleOf(V.paints.flat!.fill, { ...V.outlines.uniform!, roles: V.outlineRoles.roles });
    const count = (role: Shape["role"], solid: boolean): number => outlineItems(preparedOf("red", "s", role), run, 0, context(style, solid)).length;
    expect(count("body", true)).toBe(V.outlineRoles.bodyInSolid);
    expect(count("detail", true)).toBe(V.outlineRoles.detailInSolid);
    expect(count("body", false)).toBe(V.outlineRoles.bodyInLine);
  });

  it("an unfilled shape strokes in its swatch, a filled one in the ink, a pen override sets the width", () => {
    const line = { ...preparedOf("red", "accent", "detail"), shape: { ...preparedOf("red", "accent", "detail").shape, filled: false }, weightMm: 0.1 };
    const style = styleOf(V.paints.flat!.fill);
    expect(outlineItems(line, run, 0, context(style))[0]!.stroke).toMatchObject({ color: V.palette.swatches.red, widthMm: 0.1 });
    expect(outlineItems(preparedOf("red"), run, 0, context(style))[0]!.stroke!.color).toBe(V.palette.ink.light);
    expect(outlineItems({ ...line, shape: { ...line.shape, swatch: "none" } as Shape }, run, 0, context(style))[0]!.stroke!.color).toBe(V.palette.ink.light);
  });

  it("lineRoles: a role left out is not drawn in a line view at all, so it neither fills nor occludes", () => {
    const style = { ...styleOf(V.paints.flat!.fill, { ...V.outlines.uniform!, lineRoles: ["detail"] }) };
    const shape = (id: string, role: Shape["role"], order: number): Prepared => ({ ...preparedOf("red", id, role), order });
    const draw = (view: string): string[] => {
      const canvas = new Canvas();
      drawStyled(canvas, { theme: "light", options: { view }, state: { asset: { id: "demo" } }, colours: { ink: V.palette.ink.light } } as never, [shape("line", "detail", 0), shape("cloud", "body", 1)], sharedOf(), { style, rendition: {} as Rendition }, "elevation");
      return canvas.finish(0).layers.flatMap((layer) => layer.items.map((item) => item.id));
    };
    const line = draw("light-line");
    expect(line.filter((id) => id.includes("cloud"))).toEqual([]);
    expect(line).toContain("shape:line");
    expect(line.some((id) => id.startsWith("outline:line:"))).toBe(true);
    expect(draw("light-solid").some((id) => id.includes("cloud"))).toBe(true);
  });

  it("lineRoles: the roles outlined in the line views, independent of the solid roles", () => {
    const style = styleOf(V.paints.flat!.fill, { ...V.outlines.uniform!, roles: V.outlineRoles.roles, lineRoles: ["body"] });
    const count = (role: Shape["role"], solid: boolean): number => outlineItems(preparedOf("red", "s", role), run, 0, context(style, solid)).length;
    expect([count("body", false), count("detail", false), count("body", true), count("detail", true)]).toEqual([1, 0, 0, 1]);
  });

  it("glow: three stacked strokes from wide and faint to thin and full", () => {
    const items = outline("glow");
    expect(items.map((item) => item.stroke!.widthMm)).toEqual(V.glow.widthFactors.map((f) => weightMm * f));
    expect(items.map((item) => item.stroke!.opacity)).toEqual(V.glow.opacities);
    expect(items.at(-1)!.id).toBe("outline:block:0");
  });

  it("pencil: two thin passes of broken, seeded stretches that stay near the line", () => {
    const items = outline("pencil");
    expect(items.length).toBeGreaterThanOrEqual(2);
    expect(JSON.stringify(outline("pencil"))).toBe(JSON.stringify(items));
    for (const item of items) {
      expect(item.stroke!.widthMm).toBeCloseTo(weightMm * 0.5, 12);
      expect(item.stroke!.opacity).toBe(0.75);
      for (const p of points(item.commands)) expect(Math.min(Math.abs(p.x - LO), Math.abs(p.x - HI), Math.abs(p.y - LO), Math.abs(p.y - HI))).toBeLessThan(0.2);
    }
  });
});

describe("🎨️ the palette", () => {
  group("palette-raster");
  it("every colour of every paint is a swatch, the ink, the paper or a documented variant", () => {
    const allowed = new Set([...Object.values(V.palette.swatches), V.palette.ink.light, V.palette.paper.light, ...Object.values(V.variant)]);
    for (const name of Object.keys(V.paints)) for (const swatch of Object.keys(V.palette.swatches)) for (const color of colours(paintOf(name, swatch))) expect(allowed.has(color), `${name}/${swatch}: ${color}`).toBe(true);
  });
});

describe("🧮️ a site-sized screentone", () => {
  group("screentone-site");
  const bounds = V.site.bounds;
  const fill = V.site.fill as { spacingMm: number; angleDeg: number };
  const key = (d: Dot): string => `${d.x.toFixed(6)},${d.y.toFixed(6)}`;
  const lum2 = (image: ReturnType<typeof renderSvg>): number => {
    let sum = 0;
    for (let y = 0; y < image.height; y++) for (let x = 0; x < image.width; x++) sum += lum(pixel(image, x, y));
    return sum / (image.width * image.height);
  };
  const apart = (a: ReturnType<typeof renderSvg>, b: ReturnType<typeof renderSvg>, block = 20): number => {
    let worst = 0;
    for (let y0 = 0; y0 + block <= a.height; y0 += block)
      for (let x0 = 0; x0 + block <= a.width; x0 += block) {
        let sum = 0;
        for (let y = y0; y < y0 + block; y++) for (let x = x0; x < x0 + block; x++) sum += lum(pixel(a, x, y)) - lum(pixel(b, x, y));
        worst = Math.max(worst, Math.abs(sum / (block * block)));
      }
    return worst;
  };
  const small = siteItems(V.site.small);
  const reference = dotsIn(siteShape(V.site.small).rings, fill.spacingMm, fill.angleDeg, () => expected.small.radius);
  const explicit = [small[0]!, { layer: "fill", id: "reference", commands: reference.flatMap((d) => circleCommands(d.at, d.r)), fill: { color: V.palette.ink.light } } as PaintItem];
  const sizeMm: [number, number] = [45, 35];
  const ONE_LEVEL = 1 / 255;
  const shiftedDots = (perMm: number): PaintItem[] => explicit.map((item, index) => (index === 0 ? item : { ...item, commands: item.commands.map((c) => (c.op === "Z" ? c : "x1" in c ? { ...c, x: c.x + 0.5 / perMm, y: c.y + 0.5 / perMm, x1: c.x1 + 0.5 / perMm, y1: c.y1 + 0.5 / perMm, x2: c.x2 + 0.5 / perMm, y2: c.y2 + 0.5 / perMm } : { ...c, x: c.x + 0.5 / perMm, y: c.y + 0.5 / perMm })) }));

  it("the screen and its edge dots are exactly the dots of the brute-force grid: same positions, same radii, same count as shapely", () => {
    const mine = dotsOfPaint(small);
    expect(mine.length).toBe(reference.length);
    expect(mine.length).toBe(expected.small.total);
    const byKey = new Map(reference.map((d) => [key({ x: d.at.x, y: d.at.y, r: d.r }), d.r]));
    for (const d of mine) expect(Math.abs(byKey.get(key(d))! - d.r)).toBeLessThan(1e-6);
    expect(expected.small.report.inside).toBe(true);
    expect(expected.small.report.cellsInside).toBe(true);
    expect(small.map((item) => item.id)).toEqual(["shape:lawn", "tone:lawn", "tone-edge:lawn"]);
    expect(small[1]!.fill!.screen).toMatchObject({ spacingMm: fill.spacingMm, angleDeg: fill.angleDeg, origin: { x: 0, y: 0 } });
  });

  it("a lawn of about four million dots costs a handful of items, a bounded path and a bounded SVG and PDF, and keeps the dot count shapely finds", async () => {
    const start = performance.now();
    const items = siteItems(V.site.lawn);
    expect(items.length).toBeLessThanOrEqual(bounds.maxItems);
    expect(items.reduce((sum, item) => sum + item.commands.length, 0)).toBeLessThanOrEqual(bounds.maxCommands);
    const count = screenCount(items) + items.filter((item) => item.id.startsWith("tone-edge:")).reduce((sum, item) => sum + dotsOf(item).length, 0);
    expect(expected.site.total).toBeGreaterThan(3_000_000);
    expect(count).toBe(expected.site.total);
    const svg = writeSvg(sceneOf(items, 700, 600), { compact: true });
    const pdf = writePdf([sceneOf(items, 700, 600)]);
    expect((performance.now() - start) / 1000).toBeLessThan(bounds.maxSeconds);
    expect(svg.length).toBeLessThanOrEqual(bounds.maxSvgBytes);
    expect(pdf.length).toBeLessThanOrEqual(bounds.maxPdfBytes);
    expect(svg).toContain("<pattern");
    const report = await withScratch((directory) => {
      const file = join(directory, "lawn.pdf");
      writeFileSync(file, pdf);
      return inspectPdf(file);
    });
    expect(report.problems).toEqual([]);
  });

  it("an SVG reader finds the dots of the screen where the grid puts them: pattern tile, pattern transform and the cells of the path", async () => {
    const screen = small.filter((item) => item.fill?.screen);
    const read = await withScratch((directory) => {
      const file = join(directory, "small.svg");
      writeFileSync(file, writeSvg(sceneOf(screen, ...sizeMm), { compact: true }));
      return JSON.parse(python(ORACLE, "geometry", ["svg-screen", file])) as { patterns: number; radius: number; dots: [number, number][] };
    });
    const mine = dotsOfPaint(screen);
    expect(read.patterns).toBe(1);
    expect(Math.abs(read.radius - expected.small.radius)).toBeLessThan(1e-4);
    expect(read.dots.length).toBe(mine.length);
    const placed = new Map(mine.map((d) => [`${d.x.toFixed(2)},${d.y.toFixed(2)}`, d]));
    for (const [x, y] of read.dots) expect(placed.has(`${x!.toFixed(2)},${y!.toFixed(2)}`), `${x},${y}`).toBe(true);
  });

  it("librsvg (the rasteriser of the frames and the video) draws the pattern of the screen as the explicit dots: the same ink per square millimetre at the size of a frame, the same dots in a patch when they can be told apart", async () => {
    const [w, h] = sizeMm;
    const raster = async (items: readonly PaintItem[], perMm: number) => {
      const { data, info } = await sharp(Buffer.from(writeSvg(sceneOf(items, w, h), { compact: true })), { density: Math.sqrt(perMm * 72 * 25.4) }).flatten({ background: "#ff00ff" }).raw().toBuffer({ resolveWithObject: true });
      return { width: info.width, height: info.height, data: new Uint8Array(data) } as ReturnType<typeof renderSvg>;
    };
    const grey = (image: ReturnType<typeof renderSvg>, x: number, y: number): number => (pixel(image, x, y)[0] + pixel(image, x, y)[1] + pixel(image, x, y)[2]) / 765;
    const inkApart = (a: ReturnType<typeof renderSvg>, b: ReturnType<typeof renderSvg>, block: number): { mean: number; worst: number } => {
      let total = 0;
      let worst = 0;
      for (let y0 = 0; y0 + block <= a.height; y0 += block)
        for (let x0 = 0; x0 + block <= a.width; x0 += block) {
          let sum = 0;
          for (let y = y0; y < y0 + block; y++) for (let x = x0; x < x0 + block; x++) sum += grey(a, x, y) - grey(b, x, y);
          total += sum;
          worst = Math.max(worst, Math.abs(sum / (block * block)));
        }
      return { mean: Math.abs(total / (a.width * a.height)), worst };
    };
    const floorFrame = inkApart(await raster(explicit, 8), await raster(shiftedDots(8), 8), 8);
    const floorFine = inkApart(await raster(explicit, 40), await raster(shiftedDots(40), 40), 40);
    const frame = inkApart(await raster(small, 8), await raster(explicit, 8), 8);
    expect(frame.mean).toBeLessThan(ONE_LEVEL);
    expect(frame.worst).toBeLessThan(floorFrame.worst);
    const perMm = 40;
    const [screen, dots] = [await raster(small, perMm), await raster(explicit, perMm)];
    expect(Math.abs(screen.width - w * perMm)).toBeLessThanOrEqual(1);
    expect(screen.width).toBe(dots.width);
    const fine = inkApart(screen, dots, 40);
    expect(fine.mean).toBeLessThan(ONE_LEVEL);
    expect(fine.worst).toBeLessThan(floorFine.worst);
    const middle = (lum(hex(V.palette.ink.light)) + lum(hex(V.palette.paper.light))) / 2;
    const patch = { x0: 12, y0: 10, x1: 22, y1: 20 };
    const blobs = (image: ReturnType<typeof renderSvg>): number => {
      const seen = new Uint8Array(image.width * image.height);
      let count = 0;
      for (let y = (patch.y0 - 1) * perMm; y < (patch.y1 + 1) * perMm; y++)
        for (let x = (patch.x0 - 1) * perMm; x < (patch.x1 + 1) * perMm; x++) {
          if (seen[y * image.width + x] || lum(pixel(image, x, y)) >= middle) continue;
          const stack = [[x, y]] as [number, number][];
          let [n, sx, sy] = [0, 0, 0];
          seen[y * image.width + x] = 1;
          while (stack.length) {
            const [cx, cy] = stack.pop()!;
            n++;
            sx += cx;
            sy += cy;
            for (const [nx, ny] of [[cx + 1, cy], [cx - 1, cy], [cx, cy + 1], [cx, cy - 1]] as [number, number][])
              if (nx >= 0 && ny >= 0 && nx < image.width && ny < image.height && !seen[ny * image.width + nx] && lum(pixel(image, nx, ny)) < middle) { seen[ny * image.width + nx] = 1; stack.push([nx, ny]); }
          }
          const [mx, my] = [(sx / n + 0.5) / perMm, (sy / n + 0.5) / perMm];
          if (mx >= patch.x0 && mx < patch.x1 && my >= patch.y0 && my < patch.y1) count++;
        }
      return count;
    };
    const inside = dotsOfPaint(small).filter((d) => d.x >= patch.x0 && d.x < patch.x1 && d.y >= patch.y0 && d.y < patch.y1).length;
    expect(inside).toBeGreaterThan(50);
    const [counted, reference] = [blobs(screen), blobs(dots)];
    expect(counted).toBe(reference);
    expect(counted).toBe(inside);
  });

  it("two figures inlined in one page cannot collide on a pattern id: one id is one definition, other parameters or inks are other ids", () => {
    const withScreen = (item: PaintItem, spacingMm: number, color: string): PaintItem => ({ ...item, fill: { color, screen: { ...item.fill!.screen!, spacingMm } } });
    const tone = small.find((item) => item.fill?.screen)!;
    const definitions = (svg: string): Map<string, string> => new Map([...svg.matchAll(/<pattern id="([^"]+)".*?<\/pattern>/gsu)].map((match) => [match[1]!, match[0]]));
    const first = definitions(writeSvg(sceneOf([tone, withScreen(tone, 1.5, "#112233")], ...sizeMm), { compact: true }));
    const second = definitions(writeSvg(sceneOf([withScreen(tone, 1.5, "#112233"), tone, withScreen(tone, 2, tone.fill!.color)], ...sizeMm), { compact: true }));
    expect(first.size).toBe(2);
    expect(second.size).toBe(3);
    for (const [id, definition] of first) if (second.has(id)) expect(second.get(id)).toBe(definition);
    expect([...first.keys()].filter((id) => second.has(id)).length).toBe(2);
    expect(new Set([...first.keys(), ...second.keys()]).size).toBe(3);
  });

  it("PDFium, tiles on whole pixels: a lattice at 0 degrees whose tile is a whole number of pixels and whose tile corner lies on a pixel is drawn by PDFium as the independent pikepdf reference tiling pattern, within one 8-bit level", async () => {
    const [w, h] = sizeMm;
    const perMm = 20;
    const whole = (value: number): boolean => Math.abs(value - Math.round(value)) < 1e-9;
    expect(whole(SCREEN_BLOCK * fill.spacingMm * perMm)).toBe(true);
    expect(whole((fill.spacingMm / 2) * perMm)).toBe(true);
    const aligned = fillItems(siteShape(V.site.small), context(styleOf({ ...V.site.fill, angleDeg: 0 } as StylePaint["fill"])));
    const laid = await withScratch((directory) => {
      const file = join(directory, "aligned.pdf");
      writeFileSync(file, writePdf([sceneOf(aligned, w, h)]));
      return JSON.parse(python(join(STAFFAGE_ROOT, "🧪️tests/🧰️support/🐍️oracles/📕️pdf-pattern.py"), "documents", [file, String(perMm), String(expected.small.radius)])) as { patterns: number; discs: number; corner: number[]; firstCentre: number[]; stepX: number[]; stepY: number[]; bboxSize: number[] };
    });
    const pixels = fill.spacingMm * perMm;
    const near = (a: number, b: number): void => expect(Math.abs(a - b)).toBeLessThan(1e-6 * perMm);
    expect(laid.patterns).toBe(1);
    expect(laid.discs).toBe(SCREEN_BLOCK * SCREEN_BLOCK);
    near(laid.corner[0]!, -pixels / 2);
    near(laid.corner[1]!, -pixels / 2);
    near(laid.firstCentre[0]!, 0);
    near(laid.firstCentre[1]!, 0);
    near(laid.stepX[0]!, SCREEN_BLOCK * pixels);
    near(laid.stepX[1]!, 0);
    near(laid.stepY[0]!, 0);
    near(laid.stepY[1]!, SCREEN_BLOCK * pixels);
    near(laid.bboxSize[0]! * perMm, SCREEN_BLOCK * pixels);
    near(laid.bboxSize[1]! * perMm, SCREEN_BLOCK * pixels);
    const [pattern, reference] = [await rasterPdf([tone(aligned)], perMm, w, h), await referencePdf(tone(aligned), perMm, w, h)];
    expect(Math.abs(lum2(pattern) - lum2(reference))).toBeLessThan(ONE_LEVEL);
    expect(apart(pattern, reference)).toBeLessThan(ONE_LEVEL);
  });

  it("PDFium draws our PDF of the screen as the independent pikepdf reference pattern: the same mean and the same luminance in every square millimetre, within one 8-bit level", async () => {
    const [w, h] = sizeMm;
    const [pdfScreen, pdfReference] = [await rasterPdf([tone(small)], 20, w, h), await referencePdf(tone(small), 20, w, h)];
    expect(Math.abs(lum2(pdfScreen) - lum2(pdfReference))).toBeLessThan(ONE_LEVEL);
    expect(apart(pdfScreen, pdfReference)).toBeLessThan(ONE_LEVEL);
  });
});

describe("🖼️ rendered by MuPDF", () => {
  group("palette-raster");
  const perMm = 20;
  const at = (xMm: number, yMm: number): [number, number] => [Math.round(xMm * perMm), Math.round(yMm * perMm)];

  it("a flat square paints its swatch inside and leaves the paper outside", async () => {
    const image = await raster(paintOf("flat", "red"));
    expect(near(pixel(image, ...at(15, 15)), hex(V.palette.swatches.red!), 2)).toBe(true);
    expect(near(pixel(image, ...at(2, 2)), hex(V.palette.paper.light), 2)).toBe(true);
    expect(near(pixel(image, ...at(HI + 2, 15)), hex(V.palette.paper.light), 2)).toBe(true);
    let painted = 0;
    for (let y = 0; y < image.height; y++) for (let x = 0; x < image.width; x++) if (!near(pixel(image, x, y), hex(V.palette.paper.light), 8)) painted++;
    expect(painted / (perMm * perMm) / expected.squareArea).toBeCloseTo(1, 1);
  });

  it("the screentone averages the luminance of its swatch and uses paper and ink only", async () => {
    const image = await rasterPdf(toneItem);
    const m = V.luminance.sampleMarginMm;
    let sum = 0;
    let count = 0;
    let stray = 0;
    for (let y = Math.ceil((LO + m) * perMm); y < (HI - m) * perMm; y++)
      for (let x = Math.ceil((LO + m) * perMm); x < (HI - m) * perMm; x++) {
        const p = pixel(image, x, y);
        sum += lum(p);
        count++;
        if (!near(p, hex(V.palette.paper.light), 90) && !near(p, hex(V.palette.ink.light), 90) && lum(p) > 0.15 && lum(p) < 0.85) stray++;
      }
    expect(Math.abs(sum / count - expected.luminance.grey!)).toBeLessThan(V.luminance.meanTolerance);
    expect(stray / count).toBeLessThan(0.45);
  });
});

describe("🎭️ a style through evaluate and depict", () => {
  group("style-through-depict");
  const asset = fixture<{ asset: Asset }>("👤️sample-figure").asset;
  const rendition = fixture<{ rendition: Rendition }>("🎭️styles/rendition").rendition;
  const style = fixture<{ style: FileStyle }>("🎭️styles/style").style;
  const styling = { style, rendition };
  const query = { kind: "pose", pose: asset.presentation.defaultPose } as const;
  const selector = { kind: "scale", scale: { denominator: 50 } } as const;
  const drawn = (view: "light-solid" | "dark-line", viewpoint: "elevation" | "front" | "plan" = "elevation"): DrawingScene => depict(evaluate(asset, query, selector, styling), defaultDepictionOptions("goofy", view, "en", 50, viewpoint));

  it("draws the swatches of the rendition on the paper of the style", () => {
    const scene = drawn("light-solid");
    expect(scene.metadata.style).toBe("goofy");
    expect(scene.background).toBe(style.paper.light);
    const fills = scene.layers.find((layer) => layer.id === "fill")!.items.flatMap((item) => (item.kind === "path" && item.fill ? [item.fill.color] : []));
    const palette = new Set(Object.values(style.swatches).map((s) => s.light));
    expect(fills.length).toBeGreaterThan(3);
    for (const color of fills) expect(palette.has(color), color).toBe(true);
  });

  it("is bit-identical and draws every view of every viewpoint", () => {
    expect(JSON.stringify(drawn("light-solid"))).toBe(JSON.stringify(drawn("light-solid")));
    for (const viewpoint of ["elevation", "front", "plan"] as const) expect(drawn("dark-line", viewpoint).layers.length).toBeGreaterThan(0);
  });

  it("a multiview sheet of the three orthographic views draws the rendition on the paper of the style", () => {
    const { view: _view, viewpoint: _viewpoint, scale: _scale, representation: _representation, ...rest } = defaultDepictionOptions("goofy", "light-solid", "en", 50);
    const sheet = resolveSheet(asset, query, { kind: "scale", denominator: 50 }, "light-solid", { ...rest, styling } as never, "third", "en");
    expect(sheet.state?.styled?.style.id).toBe("goofy");
    const scene = sheet.sheet as DrawingScene;
    const palette = new Set([...Object.values(style.swatches).map((swatch) => swatch.light), style.ink.light, style.paper.light]);
    const fills = scene.layers.flatMap((layer) => layer.items.flatMap((item) => (item.kind === "path" && item.fill && layer.id === "fill" ? [item.fill.color] : [])));
    expect(fills.length).toBeGreaterThan(9);
    for (const color of fills) expect(palette.has(color), color).toBe(true);
  });

  it("refuses the analytic views, a style the state was not evaluated with and a scale outside the range", () => {
    const state = evaluate(asset, query, selector, styling);
    const code = (action: () => unknown): string | undefined => {
      try {
        action();
      } catch (error) {
        return error instanceof StyleError ? error.code : String(error);
      }
      return undefined;
    };
    expect(code(() => depict(state, defaultDepictionOptions("goofy", "thermal", "en", 50)))).toBe("style-analytic-view");
    expect(code(() => depict(state, defaultDepictionOptions("realistic", "light-line", "en", 50)))).toBe("style-mismatch");
    expect(code(() => depict(evaluate(asset, query, selector), defaultDepictionOptions("goofy", "light-line", "en", 50)))).toBe("style-mismatch");
    expect(code(() => evaluate(asset, query, { kind: "scale", scale: { denominator: 200 } }, styling))).toBe("style-unavailable");
  });
});

const r6 = (value: number): number => Math.round(value * 1e6) / 1e6;
const pairs = (items: readonly PaintItem[]): (string | undefined)[][] => items.map((item) => [item.id, item.fill?.color]);

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "seeded-streams": {
      subject: async () => {
        await runChecks("seeded-streams");
        return { projection: V.seeds.map((seed) => { const next = prng(seedOf(seed)); return { seed, hash: seedOf(seed), values: [next(), next(), next()] }; }) };
      },
    },
    "flat-wash": {
      subject: async () => {
        await runChecks("flat-wash");
        const wash = paintOf("wash", "red");
        return {
          projection: {
            flat: pairs(paintOf("flat", "red")),
            untreated: ["wash", "tone", "bands", "halftone"].map((name) => pairs(fillItems(preparedOf("red"), context(styleOf(V.paints[name]!.fill, V.outlines.uniform, ["red"]))))),
            washIds: wash.map((item) => item.id),
            washFills: wash.slice(1, 4).map((item) => item.fill),
            washEdge: [wash[4]!.stroke!.color],
            lineView: pairs(fillItems(preparedOf("red"), context(styleOf(V.paints.wash!.fill), false))),
            glazing: [fillItems(preparedOf("red", "pane", "glazing"), context(styleOf(V.paints.flat!.fill), false)).length, fillItems(preparedOf("red", "pane", "glazing"), context(styleOf(V.paints.wash!.fill), true))[0]!.fill],
            refusal: (() => { try { fillItems(preparedOf("nope"), context(styleOf(V.paints.flat!.fill))); return null; } catch (error) { return (error as StyleError).code; } })(),
          },
        };
      },
    },
    screentone: {
      subject: async () => {
        await runChecks("screentone");
        return { projection: { black: pairs(paintOf("tone", "black")), white: pairs(paintOf("tone", "white")), grey: pairs(toneItem), coverage: r6((lum(hex(V.greyCoverage.swatch)) - lum(hex(V.palette.paper.light))) / (lum(hex(V.palette.ink.light)) - lum(hex(V.palette.paper.light)))), greyLuminance: r6(lum(hex(V.palette.swatches.grey!))) } };
      },
    },
    "screentone-site": {
      subject: async () => {
        await runChecks("screentone-site");
        const lawn = siteItems(V.site.lawn);
        const count = screenCount(lawn) + lawn.filter((item) => item.id.startsWith("tone-edge:")).reduce((sum, item) => sum + dotsOf(item).length, 0);
        return { projection: { smallCount: dotsOfPaint(siteItems(V.site.small)).length, lawnItemsBounded: lawn.length <= V.site.bounds.maxItems, lawnCountExact: count === expected.site.total } };
      },
    },
    bands: {
      subject: async () => {
        await runChecks("bands");
        return { projection: { items: pairs(bandItems), areas: bandItems.slice(1).map((item) => r6(polygons(item.commands).reduce((sum, polygon) => sum + area(polygon), 0))) } };
      },
    },
    halftone: {
      subject: async () => {
        await runChecks("halftone");
        const [plate, dots] = halftoneItems;
        const first = points(plate!.commands)[0]!;
        return { projection: { plateOrigin: [r6(first.x), r6(first.y)], plateColor: plate!.fill!.color, dotColor: dots!.fill!.color } };
      },
    },
    outlines: {
      subject: async () => {
        await runChecks("outlines");
        const ringRun = { points: [...ring, ring[0]!].slice(0, 4), closed: true };
        const outline = (name: string) => outlineItems(preparedOf("red"), ringRun, 0, context(styleOf(V.paints.flat!.fill, V.outlines[name]!)));
        const roleCount = (roles: object, role: Shape["role"], solid: boolean): number => outlineItems(preparedOf("red", "s", role), ringRun, 0, context(styleOf(V.paints.flat!.fill, { ...V.outlines.uniform!, ...roles }), solid)).length;
        const pencil = outline("pencil");
        return {
          projection: {
            uniform: outline("uniform").map((item) => [item.id, item.stroke!.widthMm, item.stroke!.cap]),
            brush: r6(outline("brush")[0]!.stroke!.widthMm),
            glow: [outline("glow").map((item) => r6(item.stroke!.widthMm)), outline("glow").map((item) => item.stroke!.opacity)],
            pencil: [r6(pencil[0]!.stroke!.widthMm), pencil[0]!.stroke!.opacity],
            roles: [roleCount({ roles: V.outlineRoles.roles }, "body", true), roleCount({ roles: V.outlineRoles.roles }, "detail", true), roleCount({ roles: V.outlineRoles.roles }, "body", false)],
            twig: (["body", "detail", "texture"] as const).map((role) => { const line = preparedOf("red", "s", role); return outlineItems({ ...line, shape: { ...line.shape, filled: false } as Shape }, ringRun, 0, context(styleOf(V.paints.flat!.fill, { ...V.outlines.uniform!, roles: V.outlineRoles.roles }), true)).length; }),
            lineRoles: [roleCount({ roles: V.outlineRoles.roles, lineRoles: ["body"] }, "body", false), roleCount({ roles: V.outlineRoles.roles, lineRoles: ["body"] }, "detail", false), roleCount({ roles: V.outlineRoles.roles, lineRoles: ["body"] }, "body", true), roleCount({ roles: V.outlineRoles.roles, lineRoles: ["body"] }, "detail", true)],
          },
        };
      },
    },
    "palette-raster": {
      subject: async () => {
        await runChecks("palette-raster");
        const image = await raster(paintOf("flat", "red"));
        let painted = 0;
        for (let y = 0; y < image.height; y++) for (let x = 0; x < image.width; x++) if (!near(pixel(image, x, y), hex(V.palette.paper.light), 8)) painted++;
        const allowed = new Set([...Object.values(V.palette.swatches), V.palette.ink.light, V.palette.paper.light, ...Object.values(V.variant)]);
        const unknown = new Set<string>();
        for (const name of Object.keys(V.paints)) for (const swatch of Object.keys(V.palette.swatches)) for (const color of colours(paintOf(name, swatch))) if (!allowed.has(color)) unknown.add(color);
        return { projection: { paintedAreaRatio: Math.round((painted / (20 * 20) / expected.squareArea) * 10) / 10, unknownColours: [...unknown] } };
      },
    },
    "style-through-depict": {
      subject: async () => {
        await runChecks("style-through-depict");
        const asset = fixture<{ asset: Asset }>("👤️sample-figure").asset;
        const rendition = fixture<{ rendition: Rendition }>("🎭️styles/rendition").rendition;
        const style = fixture<{ style: FileStyle }>("🎭️styles/style").style;
        const query = { kind: "pose", pose: asset.presentation.defaultPose } as const;
        const scene = depict(evaluate(asset, query, { kind: "scale", scale: { denominator: 50 } }, { style, rendition }), defaultDepictionOptions("goofy", "light-solid", "en", 50, "elevation"));
        const code = (action: () => unknown): string | undefined => { try { action(); } catch (error) { return error instanceof StyleError ? error.code : String(error); } return undefined; };
        const state = evaluate(asset, query, { kind: "scale", scale: { denominator: 50 } }, { style, rendition });
        return { projection: { style: scene.metadata.style, background: scene.background, refusals: [code(() => depict(state, defaultDepictionOptions("goofy", "thermal", "en", 50))), code(() => depict(state, defaultDepictionOptions("realistic", "light-line", "en", 50))), code(() => depict(evaluate(asset, query, { kind: "scale", scale: { denominator: 50 } }), defaultDepictionOptions("goofy", "light-line", "en", 50))), code(() => evaluate(asset, query, { kind: "scale", scale: { denominator: 200 } }, { style, rendition }))] } };
      },
    },
  },
});
