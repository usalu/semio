/** 🎭️ Styles at every scale: a rendition drawn and modelled at 1:50, 1:100, 1:200 and 1:500 is measured against the realistic asset of the same scale, drawn with the pens of its scale, modelled with the outline of its scale and offered exactly at the scales it has.
 *
 * THE REFERENCES: a python oracle (🐍️.py) recomputes, without our code, which drawn scale answers a request and the outline width per scale; three's `GLTFLoader` and the Khronos glTF validator judge the GLB of a scale; MuPDF rasterises the styled drawing of a scale; and ajv and python-jsonschema judge the multi-scale fixtures against `semio.staffage-style/v1`.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🎭️style-scales/🔣️.json — the vectors
 */
import { readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import Ajv from "ajv";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { expect, suite } from "../🧰️support/✅️suite.ts";
import { tessellate } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { qualityOf } from "../../🔨️modules/🧊️volume/⏱️job/🟦️.ts";
import type { Asset, AssetDocument } from "../../🧬️schema/🟦️.ts";
import type { FileStyle, Rendition, RenditionDocument, StyleDocument } from "../../🧬️schema/🎭️style/🟦️.ts";
import type { DrawingItem, DrawingScene, Styling } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { defaultDepictionOptions, depict, loadAxonometric } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { evaluate, styledPick } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { validateRendition } from "../../🔨️modules/🗂️catalog/🎭️styles/🟦️.ts";
import { writeSvg } from "../../🔨️modules/📤️export/🖼️svg/🟦️.ts";
import { writeGlb } from "../../🔨️modules/📤️export/🧊️glb/🟦️.ts";
import { modelOf, modelOfAsset } from "../../🔨️modules/🧊️volume/🟦️.ts";
import { outlineWidthMm } from "../../🔨️modules/🧊️volume/🎨️looks/🟦️.ts";
import { STAFFAGE_ROOT, fixture, requireTool, withScratch } from "../🧰️support/🧰️.ts";
import { loadGlb, validateGlb } from "../🧰️support/🧊️.ts";
import { renderSvg } from "../🧰️support/🐍️.ts";

requireTool("uv");
const { it, describe, group, run, beforeAll } = suite();

type Vectors = {
  readonly ranges: Readonly<Record<string, readonly [number, number]>>;
  readonly picks: readonly { readonly drawn: readonly string[]; readonly requested: number; readonly expect: number | null }[];
  readonly outlines: readonly { readonly widthMm: number; readonly scales?: Readonly<Record<string, number>>; readonly denominator: number; readonly expect: number }[];
  readonly figures: readonly { readonly widthMm: number; readonly scales?: Readonly<Record<string, number>>; readonly denominator: number; readonly figureMm?: number; readonly expect: number }[];
};

const V = fixture<Vectors>("🎭️style-scales");
const asset: Asset = fixture<AssetDocument>("👤️sample-figure").asset;
const style: FileStyle = fixture<StyleDocument>("🎭️styles/style-scales").style as FileStyle;
const rendition: Rendition = fixture<RenditionDocument>("🎭️styles/rendition-scales").rendition;
const SCALES = [50, 100, 200, 500] as const;
const stylingOf = (rend: Rendition = rendition, st: FileStyle = style): Styling => ({ style: st, rendition: rend });
const only = (scales: readonly number[]): Rendition => ({ ...rendition, representations: Object.fromEntries(scales.map((s) => [`${s}`, rendition.representations[`${s}` as "50"]!])), volumes: Object.fromEntries(scales.map((s) => [`${s}`, rendition.volumes[`${s}` as "50"]!])) });
const codes = (issues: readonly { code: string; path: string }[]): string[] => [...new Set(issues.map((i) => `${i.code} ${i.path.split(".").slice(0, 2).join(".")}`))].sort();
const paths = (scene: DrawingScene): Extract<DrawingItem, { kind: "path" }>[] => scene.layers.flatMap((l) => l.items).flatMap((i) => (i.kind === "path" ? [i] : []));

beforeAll(loadAxonometric);

const pickOf = (vector: Vectors["picks"][number]): number | null => {
  const name = `${vector.drawn.join("+")} @1:${vector.requested}`;
  try {
    return styledPick(asset, stylingOf(only(vector.drawn.map(Number))), vector.requested).denominator;
  } catch (error) {
    expect((error as { code?: string }).code ?? (error as Error).name, name).toMatch(/style-unavailable|StyleError/u);
    return null;
  }
};
const outlineOf = (vector: Vectors["outlines"][number], figureMm?: number): number | undefined => outlineWidthMm({ ...style, look: { ...style.look, outline: { widthMm: vector.widthMm, ...(vector.scales === undefined ? {} : { scales: vector.scales }) } } } as FileStyle, vector.denominator, figureMm);

describe("🎭️ which scale of a rendition draws a request, judged by a python oracle", () => {
  group("pick-and-outline");
  it("picks the drawn scale of every vector, and none outside the valid ranges or the drawn scales", () => {
    V.picks.forEach((vector) => expect(pickOf(vector), `${vector.drawn.join("+")} @1:${vector.requested}`).toBe(vector.expect));
    V.outlines.forEach((vector) => expect(outlineOf(vector)).toBe(vector.expect));
    V.figures.forEach((vector) => expect(outlineOf(vector, vector.figureMm)).toBe(vector.expect));
    expect(outlineWidthMm({ ...style, look: { shading: "unlit", roughness: 1, metallic: 0 } } as FileStyle, 50)).toBeUndefined();
  });
});

describe("🎭️ the rendition of every scale is measured against the realistic asset of that scale", () => {
  group("scale-envelope");
  it("validates the multi-scale fixture without an issue, 2D and 3D, at all four scales", () => {
    expect(validateRendition(asset, style, rendition)).toEqual([]);
  });

  it("measures 1:200 against the realistic 1:200 and names only that scale when its drawing leaves the envelope", () => {
    const wide = structuredClone(rendition) as unknown as { representations: Record<string, { geometry: Record<string, { rx?: number; ry?: number; kind: string; rect?: unknown }[]> }> };
    for (const view of ["elevation", "front", "plan"]) for (const shape of wide.representations["200"]!.geometry[view]!) if (shape.kind === "ellipse") { shape.rx! *= 6; shape.ry! *= 6; }
    const issues = validateRendition(asset, style, wide as unknown as Rendition);
    expect(codes(issues)).toEqual(expect.arrayContaining(["style-envelope representations.200"]));
    expect(issues.filter((i) => i.path.startsWith("representations.50") || i.path.startsWith("representations.100") || i.path.startsWith("representations.500"))).toEqual([]);
  });

  it("measures the 3D body of 1:500 against the realistic body of 1:500 and names only that scale", () => {
    const tall = structuredClone(rendition) as unknown as { volumes: Record<string, { body: { transform?: { translation: number[] } }[] }> };
    for (const solid of tall.volumes["500"]!.body) solid.transform = { translation: [0, (solid.transform?.translation[1] ?? 0) + 1.2, 0] };
    const issues = validateRendition(asset, style, tall as unknown as Rendition);
    expect(codes(issues)).toEqual(["style-envelope volumes.500"]);
  });

  it("requires the valid range of the asset, pens of the style at the scale, and the same scales drawn and modelled", () => {
    const shifted = structuredClone(rendition) as unknown as { representations: Record<string, { validRange: { maxDenominator: number } }> };
    shifted.representations["100"]!.validRange.maxDenominator = 140;
    expect(codes(validateRendition(asset, style, shifted as unknown as Rendition))).toEqual(["style-range-invalid representations.100"]);
    const noPens = { ...style, pens: { "50": style.pens["50"]! } } as FileStyle;
    expect(codes(validateRendition(asset, noPens, rendition))).toEqual(["style-range-invalid representations.100", "style-range-invalid representations.200", "style-range-invalid representations.500"]);
    const unmodelled = { ...rendition, volumes: Object.fromEntries(Object.entries(rendition.volumes).filter(([scale]) => scale !== "200")) } as Rendition;
    expect(codes(validateRendition(asset, style, unmodelled))).toEqual(["style-volumes-mismatch volumes"]);
    const undrawn = { ...rendition, representations: Object.fromEntries(Object.entries(rendition.representations).filter(([scale]) => scale !== "200")) } as Rendition;
    expect(codes(validateRendition(asset, style, undrawn))).toEqual(["style-volumes-mismatch volumes"]);
  });

  it("allows a body without a drawing exactly where the asset has no drawing at that scale", () => {
    const unavailable: Asset = { ...asset, representations: { ...asset.representations, "500": { status: "unavailable", denominator: 500, cause: "below-printable-feature", reason: { en: "Too small.", de: "Zu klein." }, limitingFeature: { en: "Limb", de: "Glied" }, limitingSizeM: 0.05, alternatives: [{ kind: "scale", denominator: 200 }] } } };
    const bodyOnly = { ...rendition, representations: Object.fromEntries(Object.entries(rendition.representations).filter(([scale]) => scale !== "500")) } as Rendition;
    expect(validateRendition(unavailable, style, bodyOnly)).toEqual([]);
    expect(codes(validateRendition(asset, style, bodyOnly))).toEqual(["style-volumes-mismatch volumes"]);
    expect(codes(validateRendition(unavailable, style, rendition))).toEqual(expect.arrayContaining(["style-range-invalid representations.500"]));
  });
});

describe("🎭️ the drawing of a scale uses the pens of that scale", () => {
  group("drawn-scale");
  const selectorOf = (denominator: number) => ({ kind: "scale", scale: { denominator } }) as const;
  const stateAt = (denominator: number, rend: Rendition = rendition) => evaluate(asset, { kind: "pose", pose: "stand" }, selectorOf(denominator), stylingOf(rend));

  it.each(SCALES)("draws 1:%i with the representation of that scale and an outline of pen times factor", (denominator) => {
    const state = stateAt(denominator);
    expect(state.representation).toMatchObject({ kind: "scale", denominator });
    const scene = depict(state, defaultDepictionOptions("goofy", "light-solid", "en", denominator));
    const head = paths(scene).find((item) => item.id.startsWith("outline:head:"));
    expect(head, "outline of the head").toBeDefined();
    expect(head!.stroke!.widthMm).toBeCloseTo(style.pens[`${denominator}` as "50"]!.body * style.paint.outline.factor, 12);
  });

  group("partial-rendition");
  it("offers a partial rendition exactly where it has drawn and refuses the other scales by name", () => {
    const partial = only([50, 200]);
    expect(stateAt(50, partial).representation).toMatchObject({ denominator: 50 });
    expect(stateAt(200, partial).representation).toMatchObject({ denominator: 200 });
    expect(stateAt(300, partial).representation).toMatchObject({ denominator: 200, requested: 300 });
    for (const refused of [100, 500, 120]) expect(() => stateAt(refused, partial), `1:${refused}`).toThrow(/style-unavailable|not available|unavailable/u);
  });

  group("drawn-scale");
  it("rasterises every scale in the swatch colours with MuPDF", { timeout: 120_000 }, async () => {
    await withScratch((directory) => {
      for (const denominator of SCALES) {
        const scene = depict(stateAt(denominator), defaultDepictionOptions("goofy", "light-solid", "en", denominator));
        const file = join(directory, `s${denominator}.svg`);
        writeFileSync(file, writeSvg(scene));
        const ppm = renderSvg(file, 12);
        const colours = new Set<string>();
        for (let i = 0; i + 2 < ppm.data.length; i += 3 * 97) colours.add(`${ppm.data[i]},${ppm.data[i + 1]},${ppm.data[i + 2]}`);
        expect(colours.size, `1:${denominator}`).toBeGreaterThan(3);
        rmSync(file);
      }
    });
  });
});

describe("🎭️ the model of a scale uses the body and the outline of that scale", () => {
  group("model-scale");
  const options = { poses: [], clips: [] } as const;

  it.each(SCALES)("builds the styled body of 1:%i with an outline shell of the width of that scale", { timeout: 300_000 }, async (scale) => {
    const model = await modelOf(asset, { ...options, scale, view: "light-solid", style: "goofy", styling: stylingOf() });
    expect(model.solids.length).toBe(rendition.volumes[`${scale}` as "50"]!.body.length);
    const expected = V.outlines.find((o) => o.denominator === scale && o.widthMm === 0.5 && o.scales?.["100"] === 0.4)!.expect;
    expect(outlineWidthMm(style, scale)).toBe(expected);
    for (const solid of model.solids) expect(solid.shell).toEqual({ material: "hull", offsetM: expected * (scale / 1000) });
    const resolved = await tessellate(model, qualityOf(asset, scale));
    expect(resolved.meshes.flatMap((m) => m.primitives).some((p) => p.shell === true)).toBe(true);
  });

  it("measures the hull of a scale in paper millimetres: the same ink width on paper, a larger offset in metres", async () => {
    const offsets = await Promise.all(SCALES.map(async (scale) => (await modelOf(asset, { ...options, scale, view: "light-solid", style: "goofy", styling: stylingOf() })).solids[0]!.shell!.offsetM));
    SCALES.forEach((scale, index) => expect(offsets[index]! / (scale / 1000)).toBeCloseTo(outlineWidthMm(style, scale)!, 12));
  });

  it("makes one document over the scales the rendition models and refuses the ones it does not", { timeout: 300_000 }, async () => {
    const all = await modelOfAsset(asset, { ...options, style: "goofy", styling: stylingOf() });
    expect(all.scenes!.map((s) => s.id).filter((id) => id.endsWith("-body"))).toEqual(["s50-body", "s100-body", "s200-body", "s500-body"]);
    const partial = await modelOfAsset(asset, { ...options, style: "goofy", styling: stylingOf(only([100, 500])) });
    expect(partial.scenes!.map((s) => s.id).filter((id) => id.endsWith("-body"))).toEqual(["s100-body", "s500-body"]);
    await expect(modelOf(asset, { ...options, scale: 50, view: "light-solid", style: "goofy", styling: stylingOf(only([100, 500])) })).rejects.toMatchObject({ code: "model-style-scale-unavailable" });
  });

  group("glb-files");
  it.each([200, 500] as const)("writes a GLB of 1:%i that three reads and the Khronos validator accepts", { timeout: 300_000 }, async (scale) => {
    const bytes = await writeGlb(asset, { pose: "stand", scales: [scale], style: "goofy", styling: stylingOf() });
    const { parser } = await loadGlb(bytes);
    expect((parser.json.meshes as unknown[]).length).toBeGreaterThan(0);
    const report = await validateGlb(bytes, `scale-${scale}.glb`);
    expect(report.errors, JSON.stringify(report.messages)).toBe(0);
  });
});

describe("🎭️ a figure that states its own hull width follows its own contour", () => {
  group("figure-hull");
  const FIGURE_MM = 0.1;
  const thin = (scale: number): Rendition => ({ ...rendition, volumes: { ...rendition.volumes, [`${scale}`]: { ...rendition.volumes[`${scale}` as "50"]!, outlineMm: FIGURE_MM } } });
  const unlitStyle = { ...style, look: { shading: "unlit", roughness: 1, metallic: 0 } } as FileStyle;

  it("models the hull of that scale at the width of the figure, the other scales at the width of the style, in every export", { timeout: 300_000 }, async () => {
    const options = { poses: [], clips: [] } as const;
    const styling = stylingOf(thin(500));
    const thinModel = await modelOf(asset, { ...options, scale: 500, view: "light-solid", style: "goofy", styling });
    for (const solid of thinModel.solids) expect(solid.shell).toEqual({ material: "hull", offsetM: FIGURE_MM * 0.5 });
    const normal = await modelOf(asset, { ...options, scale: 200, view: "light-solid", style: "goofy", styling });
    for (const solid of normal.solids) expect(solid.shell).toEqual({ material: "hull", offsetM: outlineWidthMm(style, 200)! * 0.2 });
    const all = await modelOfAsset(asset, { ...options, style: "goofy", styling });
    const offsets = (id: string): Set<number> => new Set(all.solids.filter((s) => s.node !== undefined && all.scenes!.find((x) => x.id === id)!.nodes.includes(s.node)).map((s) => s.shell?.offsetM ?? -1));
    expect([...offsets("s500-body")]).toEqual([FIGURE_MM * 0.5]);
    expect([...offsets("s100-body")]).toEqual([outlineWidthMm(style, 100)! * 0.1]);
    const report = await validateGlb(await writeGlb(asset, { pose: "stand", scales: [500], style: "goofy", styling }), "figure-hull.glb");
    expect(report.errors, JSON.stringify(report.messages)).toBe(0);
  });

  it("draws the axonometric edges of that scale at the width of the figure", () => {
    const edges = (rend: Rendition): number[] => {
      const state = evaluate(asset, { kind: "pose", pose: "stand" }, { kind: "scale", scale: { denominator: 500 } }, stylingOf(rend));
      const scene = depict(state, { ...defaultDepictionOptions("goofy", "light-solid", "en", 500, "axonometric"), axonometric: { kind: "free", azimuthDeg: -35, elevationDeg: 20 } });
      return [...new Set(paths(scene).filter((p) => p.id.startsWith("edge:")).map((p) => p.stroke!.widthMm))];
    };
    expect(edges(thin(500))).toEqual([FIGURE_MM]);
    expect(edges(rendition)).toEqual([outlineWidthMm(style, 500)]);
  });

  it("refuses a hull width for a style without an outline, by name, and the schema refuses a width that is not positive", () => {
    expect(codes(validateRendition(asset, unlitStyle, thin(500)))).toEqual(["style-outline-unused volumes.500"]);
    expect(validateRendition(asset, style, thin(500))).toEqual([]);
    const schema = JSON.parse(readFileSync(join(STAFFAGE_ROOT, "🧬️schema/🎭️style/🔣️.json"), "utf8"));
    const ajv = new Ajv({ strict: true, allErrors: true });
    ajv.addSchema(JSON.parse(readFileSync(join(STAFFAGE_ROOT, "🧬️schema/🔣️.json"), "utf8")));
    ajv.addSchema(schema);
    const valid = (rend: Rendition): boolean => ajv.compile({ $ref: `${schema.$id}#/$defs/RenditionDocument` })({ ...fixture<RenditionDocument>("🎭️styles/rendition-scales"), rendition: rend }) as boolean;
    expect(valid(thin(500))).toBe(true);
    for (const bad of [0, -0.1]) expect(valid({ ...rendition, volumes: { ...rendition.volumes, "500": { ...rendition.volumes["500"]!, outlineMm: bad } } })).toBe(false);
  });
});

describe("🎭️ the multi-scale fixtures conform to the schema, judged by ajv", () => {
  group("fixtures-conform");
  it("accepts the style with pens and outline widths per scale and the rendition with four scales, and refuses an outline width at a scale that does not exist", () => {
    const schema = JSON.parse(readFileSync(join(STAFFAGE_ROOT, "🧬️schema/🎭️style/🔣️.json"), "utf8"));
    const main = JSON.parse(readFileSync(join(STAFFAGE_ROOT, "🧬️schema/🔣️.json"), "utf8"));
    const ajv = new Ajv({ strict: true, allErrors: true });
    ajv.addSchema(main);
    ajv.addSchema(schema);
    const valid = (def: string, doc: unknown): boolean => ajv.compile({ $ref: `${schema.$id}#/$defs/${def}` })(doc) as boolean;
    const styleDoc = fixture<StyleDocument>("🎭️styles/style-scales");
    expect(valid("StyleDocument", styleDoc)).toBe(true);
    expect(valid("RenditionDocument", fixture<RenditionDocument>("🎭️styles/rendition-scales"))).toBe(true);
    const wrong = structuredClone(styleDoc) as unknown as { style: { look: { outline: { scales: Record<string, number> } } } };
    wrong.style.look.outline.scales["75"] = 0.3;
    expect(valid("StyleDocument", wrong)).toBe(false);
    const negative = structuredClone(styleDoc) as unknown as { style: { look: { outline: { scales: Record<string, number> } } } };
    negative.style.look.outline.scales["200"] = -1;
    expect(valid("StyleDocument", negative)).toBe(false);
  });
});

const SCHEMAS = { style: JSON.parse(readFileSync(join(STAFFAGE_ROOT, "🧬️schema/🎭️style/🔣️.json"), "utf8")), main: JSON.parse(readFileSync(join(STAFFAGE_ROOT, "🧬️schema/🔣️.json"), "utf8")) };
const ajvOf = (): Ajv => {
  const instance = new Ajv({ strict: true, allErrors: true });
  instance.addSchema(SCHEMAS.main);
  instance.addSchema(SCHEMAS.style);
  return instance;
};
const mm = (value: number | undefined): number | null => (value === undefined ? null : Math.round(value * 1e9) / 1e9);

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "pick-and-outline": {
      subject: async () => {
        await run("pick-and-outline");
        return { projection: { picks: V.picks.map(pickOf), outlines: V.outlines.map((vector) => mm(outlineOf(vector))), figures: V.figures.map((vector) => mm(outlineOf(vector, vector.figureMm))) } };
      },
    },
    "scale-envelope": {
      subject: async () => {
        await run("scale-envelope");
        return { projection: { drawn: Object.keys(rendition.representations), modelled: Object.keys(rendition.volumes), ranges: Object.fromEntries(SCALES.map((scale) => [`${scale}`, [rendition.representations[`${scale}` as "50"]!.validRange, asset.representations[`${scale}` as "50"] && (asset.representations[`${scale}` as "50"] as { validRange?: unknown }).validRange]])), pens: SCALES.map((scale) => style.pens[`${scale}` as "50"] !== undefined) } };
      },
    },
    "drawn-scale": {
      subject: async () => {
        await run("drawn-scale");
        const rows = SCALES.map((denominator) => {
          const scene = depict(evaluate(asset, { kind: "pose", pose: "stand" }, { kind: "scale", scale: { denominator } }, stylingOf()), defaultDepictionOptions("goofy", "light-solid", "en", denominator));
          return { scale: denominator, headOutlineMm: mm(paths(scene).find((item) => item.id.startsWith("outline:head:"))!.stroke!.widthMm) };
        });
        return { projection: rows };
      },
    },
    "partial-rendition": {
      subject: async () => {
        await run("partial-rendition");
        const partial = only([50, 200]);
        const answer = (requested: number): number | null => {
          try {
            return (evaluate(asset, { kind: "pose", pose: "stand" }, { kind: "scale", scale: { denominator: requested } }, stylingOf(partial)).representation as { denominator: number }).denominator;
          } catch {
            return null;
          }
        };
        return { projection: [50, 200, 300, 100, 500, 120].map((requested) => ({ requested, drawn: answer(requested) })) };
      },
    },
    "model-scale": {
      subject: async () => {
        await run("model-scale");
        const options = { poses: [], clips: [] } as const;
        const rows = [];
        for (const scale of SCALES) {
          const model = await modelOf(asset, { ...options, scale, view: "light-solid", style: "goofy", styling: stylingOf() });
          rows.push({ scale, solids: model.solids.length, offsets: [...new Set(model.solids.map((solid) => mm(solid.shell?.offsetM)))] });
        }
        const all = await modelOfAsset(asset, { ...options, style: "goofy", styling: stylingOf() });
        const partial = await modelOfAsset(asset, { ...options, style: "goofy", styling: stylingOf(only([100, 500])) });
        return { projection: { rows, all: all.scenes!.map((s) => s.id).filter((id) => id.endsWith("-body")), partial: partial.scenes!.map((s) => s.id).filter((id) => id.endsWith("-body")) } };
      },
    },
    "glb-files": {
      subject: async () => {
        await run("glb-files");
        const rows = [];
        for (const scale of [200, 500] as const) rows.push({ scale, errors: (await validateGlb(await writeGlb(asset, { pose: "stand", scales: [scale], style: "goofy", styling: stylingOf() }), `scale-${scale}.glb`)).errors });
        return { projection: rows };
      },
    },
    "figure-hull": {
      subject: async () => {
        await run("figure-hull");
        const thinFigure = rendition.volumes["500"]!;
        const options = { poses: [], clips: [] } as const;
        const model = await modelOf(asset, { ...options, scale: 500, view: "light-solid", style: "goofy", styling: stylingOf({ ...rendition, volumes: { ...rendition.volumes, "500": { ...thinFigure, outlineMm: 0.1 } } }) });
        const edges = (rend: Rendition): number[] => {
          const scene = depict(evaluate(asset, { kind: "pose", pose: "stand" }, { kind: "scale", scale: { denominator: 500 } }, stylingOf(rend)), { ...defaultDepictionOptions("goofy", "light-solid", "en", 500, "axonometric"), axonometric: { kind: "free", azimuthDeg: -35, elevationDeg: 20 } });
          return [...new Set(paths(scene).filter((p) => p.id.startsWith("edge:")).map((p) => p.stroke!.widthMm))];
        };
        return { projection: { hullOffsetM: [...new Set(model.solids.map((solid) => mm(solid.shell?.offsetM)))], edgesThin: edges({ ...rendition, volumes: { ...rendition.volumes, "500": { ...thinFigure, outlineMm: 0.1 } } }), edgesPlain: edges(rendition), unusedCode: codes(validateRendition(asset, { ...style, look: { shading: "unlit", roughness: 1, metallic: 0 } } as FileStyle, { ...rendition, volumes: { ...rendition.volumes, "500": { ...thinFigure, outlineMm: 0.1 } } })) } };
      },
    },
    "fixtures-conform": {
      subject: async () => {
        await run("fixtures-conform");
        const ajv = ajvOf();
        const valid = (def: string, doc: unknown): boolean => ajv.compile({ $ref: `${SCHEMAS.style.$id}#/$defs/${def}` })(doc) as boolean;
        const styleDoc = fixture<StyleDocument>("🎭️styles/style-scales");
        const renditionDoc = fixture<RenditionDocument>("🎭️styles/rendition-scales");
        const wrong = structuredClone(styleDoc) as any;
        wrong.style.look.outline.scales["75"] = 0.3;
        const negative = structuredClone(styleDoc) as any;
        negative.style.look.outline.scales["200"] = -1;
        const thin = (outlineMm: number) => ({ ...renditionDoc, rendition: { ...renditionDoc.rendition, volumes: { ...renditionDoc.rendition.volumes, "500": { ...renditionDoc.rendition.volumes["500"]!, outlineMm } } } });
        return { projection: [["style", valid("StyleDocument", styleDoc)], ["rendition", valid("RenditionDocument", renditionDoc)], ["unknown scale outline", valid("StyleDocument", wrong)], ["negative outline", valid("StyleDocument", negative)], ["figure hull 0.1", valid("RenditionDocument", thin(0.1))], ["figure hull 0", valid("RenditionDocument", thin(0))], ["figure hull -0.1", valid("RenditionDocument", thin(-0.1))]].map(([name, ok]) => ({ name, valid: ok })) };
      },
    },
  },
});
