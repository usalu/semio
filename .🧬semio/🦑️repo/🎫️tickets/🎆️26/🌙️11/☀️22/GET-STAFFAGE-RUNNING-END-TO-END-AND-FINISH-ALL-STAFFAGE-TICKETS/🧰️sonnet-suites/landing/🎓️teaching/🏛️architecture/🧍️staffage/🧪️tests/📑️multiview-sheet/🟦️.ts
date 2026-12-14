/** 📑️ Subject of the aligned multiview sheet and every export path that names its view: the plan, front and side elevation of ONE evaluated state, written as SVG, PDF and DXF at the physical size `mm = m * 1000 / denominator`, read back by independent parsers (lxml, PyMuPDF, ezdxf), byte-deterministic, and addressed by view in every output name, metadata note and CAD content.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ./🐍️.py — the oracle: lxml, PyMuPDF, ezdxf and ezdwg read the bytes the subject hands over as `raw`
 * @see ../../🔨️modules/📤️export/📑️sheet/🟦️.ts — the sheet
 */
import { copyFileSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, Viewpoint } from "../../🧬️schema/🟦️.ts";
import type { EvaluationQuery, View } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { defaultDepictionOptions, modelScene } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { configureDwg, writeDwg } from "../../🔨️modules/📤️export/🖊️dwg/🟦️.ts";
import { parseArguments, runExport } from "../../🔨️modules/📤️export/🎬️cli/🟦️.ts";
import type { ToolPort } from "../../🔨️modules/📤️export/🔌️tools/🟦️.ts";
import { writeDxf } from "../../🔨️modules/📤️export/📐️dxf/🟦️.ts";
import { PROJECTIONS, SheetUnavailableError, modelSheet, projectionSymbolGeometry, resolveSheet, withNote, type Projection } from "../../🔨️modules/📤️export/📑️sheet/🟦️.ts";
import { writePdf } from "../../🔨️modules/📤️export/📕️pdf/🟦️.ts";
import { frameName, frameSchedule, writePngSequenceZip } from "../../🔨️modules/📤️export/🎞️frames/🟦️.ts";
import { encodeClip, videoFileName, type VideoFrame } from "../../🔨️modules/📤️export/🎥️video/🟦️.ts";
import { writeSvg } from "../../🔨️modules/📤️export/🖼️svg/🟦️.ts";
import { catalogAssetsById } from "../🧰️support/🧊️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { type DrawOptions, resolveViews } from "../../🔨️modules/🔭️multiview/🟦️.ts";
import { solveStructure } from "../../🔨️modules/🏗️structure/🟦️.ts";
import { authoredScales, extentOf } from "../🧰️support/🧊️three-views/🟦️.ts";
import { ensureDwgWasm, withScratch } from "../🧰️support/🧰️.ts";
import { expectSameDrawing, readDwgBytes } from "../🧰️support/🖊️.ts";

type Case = { readonly name: string; readonly asset: string; readonly query: EvaluationQuery | "default"; readonly view: View; readonly scaleIndex: number };
const CASES: readonly Case[] = [
  { name: "a pointing adult in line", asset: "standing-adult", query: { kind: "pose", pose: "pointing" }, view: "light-line", scaleIndex: 0 },
  { name: "a walking commuter at 0.3 s of the walk cycle, solid", asset: "walking-commuter", query: { kind: "clip", clip: "walk-cycle", timeS: 0.3 }, view: "dark-solid", scaleIndex: 1 },
  { name: "a tilted window under the thermal mode", asset: "tilt-window", query: { kind: "pose", pose: "tilted-open" }, view: "thermal", scaleIndex: 0 },
  { name: "a forklift in the moments mode", asset: "forklift", query: "default", view: "moments", scaleIndex: 0 },
];


let assets: ReadonlyMap<string, Asset>;
let ready: Promise<void> | undefined;
const prepare = (): Promise<void> => (ready ??= (async () => {
  assets = await catalogAssetsById([...new Set([...CASES.map((entry) => entry.asset), "jogger", "standing-adult", "forklift", "skateboarder"])]);
})());

const queryOf = (asset: Asset, query: EvaluationQuery | "default"): EvaluationQuery => (query === "default" ? { kind: "pose", pose: asset.presentation.defaultPose } : query);
const scaleOf = (asset: Asset, index: number): number => {
  const scales = authoredScales(asset);
  return scales[Math.min(index, scales.length - 1)]!;
};
const mm = (metres: number, denominator: number): number => (metres * 1000) / denominator;
const near = (actual: number, expected: number, label: string, tolerance = 0.02): void => expect(Math.abs(actual - expected), `${label}: ${actual} against ${expected}`).toBeLessThanOrEqual(tolerance);
const optionsOf = (view: View, denominator: number, language: "en" | "de"): DrawOptions => {
  const { view: _view, viewpoint: _viewpoint, scale: _scale, representation: _representation, ...rest } = defaultDepictionOptions("realistic", view, language, denominator);
  return rest as DrawOptions;
};
const diagramsOf = (view: View) => (view === "forces" || view === "moments" ? (["moment"] as const) : []);
const b64 = (bytes: Uint8Array): string => Buffer.from(bytes).toString("base64");
const raw = (value: unknown): string => JSON.stringify(value);

function built(entry: Case, projection: Projection, language: "en" | "de") {
  const asset = assets.get(entry.asset)!;
  const denominator = scaleOf(asset, entry.scaleIndex);
  const resolved = resolveSheet(asset, queryOf(asset, entry.query), { kind: "scale", denominator }, entry.view, optionsOf(entry.view, denominator, language), projection, language);
  return { asset, denominator, ...resolved };
}

const cad = (b: ReturnType<typeof built>, projection: Projection, language: "en" | "de", view: View): string => writeDxf(withNote(modelSheet(b.state, { projection, denominator: b.denominator, language, analysis: b.analysis, diagrams: diagramsOf(view) }), "note", b.denominator), "note");

const SIZE_CHECKS = ["svgWidth", "svgHeight", "svgViewBox", "svgScale", "svgMmPerMetre", "svgProjection", "pdfPages", "pdfWidth", "pdfHeight", "dxfErrors", "dxfInsunits", "dxfProject", "dxfLayers", "elevationSvg", "elevationPdf", "elevationDxf", "frontSvg", "frontPdf", "frontDxf", "planSvg", "planPdf", "planDxf", "planSharesX", "frontSharesY", "arrangement", "noRawModeId", "attrView", "attrTitleDe", "attrFidelity", "descPhysical", "subjectPhysical", "subjectViews", "dxfNote"] as const;
const ALL_TRUE = Object.fromEntries(SIZE_CHECKS.map((name) => [name, true]));

function sizeScenario(entry: Case) {
  return {
    subject: async () => {
      await prepare();
      const sheets: Record<string, unknown> = {};
      for (const projection of PROJECTIONS) {
        const b = built(entry, projection, "en");
        const metres = Object.fromEntries((["elevation", "front", "plan"] as const).map((view) => {
          const extent = extentOf(b.state.shapes[view])!;
          return [view, { w: extent.maxX - extent.minX, h: extent.maxY - extent.minY }];
        }));
        sheets[projection] = { svg: writeSvg(b.sheet), pdf: b64(writePdf([b.sheet])), dxf: cad(b, projection, "en", entry.view), widthMm: b.sheet.widthMm, heightMm: b.sheet.heightMm, denominator: b.denominator, view: entry.view, metres };
      }
      return { raw: raw(sheets), projection: Object.fromEntries(PROJECTIONS.map((projection) => [projection, ALL_TRUE])) };
    },
  };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "size-pointing-adult": sizeScenario(CASES[0]!),
    "size-walking-commuter": sizeScenario(CASES[1]!),
    "size-tilted-window": sizeScenario(CASES[2]!),
    "size-forklift-moments": sizeScenario(CASES[3]!),
    "conventional-symbol": {
      subject: async () => {
        await prepare();
        const asset = assets.get("jogger")!;
        const query = { kind: "pose", pose: asset.presentation.defaultPose } as const;
        const symbol = asset.symbols.find((candidate) => candidate.id === "runner-direction-mark")!;
        const denominator = symbol.denominators[0]!;
        const make = (language: "en" | "de") => resolveSheet(asset, query, { kind: "symbol", symbol: symbol.id, denominator }, "light-line", optionsOf("light-line", denominator, language), "third", language).sheet;
        const sheet = make("en");
        expect(sheet.metadata.fidelity).toBe("conventional-symbol");
        expect(Object.values(sheet.sheet.fidelity)).toEqual(["conventional-symbol", "conventional-symbol", "conventional-symbol"]);
        const svg = writeSvg(sheet);
        expect(svg).toContain(`fidelity="conventional-symbol"`);
        expect(svg).toContain(">Conventional symbol, not to scale<");
        const german = writeSvg(make("de"));
        expect(german).toContain(">Konventionelles Symbol, nicht maßstäblich<");
        return { raw: raw({ svg, german, pdf: b64(writePdf([sheet])) }), projection: { svgFidelity: true, svgNote: true, germanNote: true, titleDe: true, pdfSubject: true } };
      },
    },
    "catalog-dimensions": {
      subject: async () => {
        await prepare();
        const rows = CASES.map((entry) => {
          const asset = assets.get(entry.asset)!;
          const { sheet } = built({ ...entry, query: "default" }, "third", "en");
          return { asset: asset.id, denominator: scaleOf(asset, entry.scaleIndex), svg: writeSvg(sheet), dimensions: { widthM: asset.dimensions.widthM, heightM: asset.dimensions.heightM, depthM: asset.dimensions.depthM } };
        });
        return { raw: raw(rows), projection: { outside: [], checked: rows.length * 6 } };
      },
    },
    "projection-symbol": {
      subject: async () => {
        await prepare();
        const geometry = Object.fromEntries(PROJECTIONS.map((projection) => [projection, projectionSymbolGeometry(projection)]));
        const circlesLeft = (g: ReturnType<typeof projectionSymbolGeometry>): boolean => g.circles.cx + g.circles.radii[0] <= Math.min(...g.frustum.map((p) => p.x));
        expect(circlesLeft(projectionSymbolGeometry("first")), "first-angle: circles left").toBe(true);
        expect(circlesLeft(projectionSymbolGeometry("third")), "third-angle: circles not left").toBe(false);
        const { sheet } = built(CASES[0]!, "third", "en");
        const frustum = sheet.layers.flatMap((layer) => layer.items).find((item) => item.id === "projection-symbol:frustum");
        const circle = sheet.layers.flatMap((layer) => layer.items).find((item) => item.id === "projection-symbol:outer");
        expect(frustum && circle, "the sheet draws the symbol").toBeTruthy();
        const corner = (item: typeof frustum): number => ((item as unknown as { commands: { x: number }[] }).commands[0]!.x);
        expect(corner(circle) > corner(frustum), "third-angle sheet: circles right of the frustum").toBe(true);
        return { raw: raw({ geometry, sheetCircleRightOfFrustum: corner(circle) > corner(frustum) }), projection: { first: { frustum: true, outer: true, inner: true, centre: true, circlesLeft: true }, third: { frustum: true, outer: true, inner: true, centre: true, circlesLeft: false }, sheetCircleRightOfFrustum: true } };
      },
    },
    "ground-line": {
      subject: async () => {
        await prepare();
        const { sheet, state } = built({ name: "", asset: "skateboarder", query: "default", view: "dark-line", scaleIndex: 1 }, "third", "en");
        const k = sheet.metadata.mmPerMetre;
        const xs = (pick: (id: string, layer: string) => boolean): number[] => sheet.layers.flatMap((layer) => layer.items.filter((item) => item.kind === "path" && pick(item.id, layer.id)).flatMap((item) => (item as unknown as { commands: ({ x?: number })[] }).commands.flatMap((c) => (c.x === undefined ? [] : [c.x]))));
        const ground = xs((id) => id === "front:ground:line");
        const figure = xs((id, layer) => id.startsWith("front:") && layer !== "ground" && layer !== "annotations");
        const span = extentOf(state.shapes.front)!;
        near(Math.min(...figure) - Math.min(...ground), 0.3 * k, "left overhang");
        near(Math.max(...ground) - Math.max(...figure), 0.3 * k, "right overhang");
        near(Math.max(...figure) - Math.min(...figure), (span.maxX - span.minX) * k, "figure span against the front shapes");
        const extension = sheet.layers.flatMap((layer) => layer.items).find((item) => item.id === "dimension:height:extension-1");
        expect(extension, "the height dimension has a bottom extension line at ground level").toBeTruthy();
        return { raw: raw({ k, groundMin: Math.min(...ground), groundMax: Math.max(...ground), figureMin: Math.min(...figure), figureMax: Math.max(...figure), spanM: span.maxX - span.minX, extension: extension !== undefined }), projection: { leftOverhang: true, rightOverhang: true, figureSpan: true, extension: true } };
      },
    },
    "unavailable-views": {
      subject: async () => {
        await prepare();
        const asset = assets.get("standing-adult")!;
        const attempt = (): unknown => resolveSheet(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", denominator: 5 }, "light-line", optionsOf("light-line", 5, "en"), "third", "en");
        expect(attempt).toThrow(SheetUnavailableError);
        let unavailable: { viewpoint: string; code: string }[] = [];
        try {
          attempt();
        } catch (error) {
          unavailable = (error as SheetUnavailableError).unavailable.map((u) => ({ viewpoint: u.viewpoint, code: u.code }));
        }
        expect(unavailable.map((u) => u.viewpoint).sort()).toEqual(["elevation", "front", "plan"]);
        for (const u of unavailable) expect(u.code).toMatch(/^scale-/u);
        return { raw: raw(unavailable), projection: { viewpoints: ["elevation", "front", "plan"], codesStartWithScale: true } };
      },
    },
    "rerun-bytes": {
      subject: async () => {
        await prepare();
        const first = built(CASES[1]!, "third", "en");
        const second = built(CASES[1]!, "third", "en");
        expect(writeSvg(second.sheet)).toBe(writeSvg(first.sheet));
        expect(Buffer.from(writePdf([second.sheet])).equals(Buffer.from(writePdf([first.sheet])))).toBe(true);
        expect(cad(second, "third", "en", "dark-solid")).toBe(cad(first, "third", "en", "dark-solid"));
        const run = (b: typeof first) => ({ svg: writeSvg(b.sheet), pdf: b64(writePdf([b.sheet])), dxf: cad(b, "third", "en", "dark-solid") });
        return { raw: raw({ first: run(first), second: run(second) }), projection: { svg: true, pdf: true, dxf: true, dxfReadable: true } };
      },
    },
    "language-labels": {
      subject: async () => {
        await prepare();
        const en = writeSvg(built(CASES[0]!, "first", "en").sheet);
        const de = writeSvg(built(CASES[0]!, "first", "de").sheet);
        const texts = (svg: string): string => [...svg.matchAll(/<text [^>]*>([^<]*)<\/text>/gu)].map((match) => match[1]).join("|");
        expect(texts(en)).toContain("First-angle projection");
        expect(en).toContain("Overall width / Gesamtbreite");
        expect(texts(de)).toContain("Projektionsmethode 1");
        for (const caption of ["Draufsicht", "Vorderansicht", "Seitenansicht"]) {
          expect(texts(de)).toContain(caption);
          expect(texts(en)).not.toContain(caption);
        }
        expect(texts(de)).not.toContain("First-angle");
        return { raw: raw({ en, de }), projection: { enFirstAngle: true, enDimension: true, deMethod: true, deCaptions: true, enNoGermanCaptions: true, deNoEnglish: true } };
      },
    },
    "one-state": {
      subject: async () => {
        await prepare();
        const { sheet } = built(CASES[0]!, "third", "en");
        expect(sheet.metadata.query).toEqual({ kind: "pose", pose: "pointing" });
        const asset = assets.get("standing-adult")!;
        const multi = resolveViews(asset, { kind: "pose", pose: "pointing" }, { kind: "scale", denominator: 50 }, "light-line", optionsOf("light-line", 50, "en"));
        const views = Object.values(multi.views).map((view) => view.kind === "drawing" && view.state === multi.state);
        for (const same of views) expect(same).toBe(true);
        return { raw: raw({ query: sheet.metadata.query, views }), projection: { query: { kind: "pose", pose: "pointing" }, sameState: [true, true, true] } };
      },
    },
    "cli-arguments": {
      subject: async () => {
        const base = (extra: readonly string[]): readonly string[] => ["--style", "realistic", "--asset", "standing-adult", "--pose", "relaxed", "--view", "light-line", "--scale", "100", "--language", "en", "--out", "scratch", ...extra];
        expect(() => parseArguments([...base(["--format", "svg"])])).toThrow(/missing --viewpoint/);
        expect(() => parseArguments([...base(["--format", "sheet-svg"])])).toThrow(/missing --projection/);
        expect(() => parseArguments([...base(["--format", "sheet-svg", "--viewpoint", "plan", "--projection", "third"])])).toThrow(/does not apply/);
        expect(() => parseArguments([...base(["--format", "svg", "--viewpoint", "plan", "--projection", "third"])])).toThrow(/sheet formats only/);
        expect(() => parseArguments([...base(["--format", "svg", "--viewpoint", "plan", "--time", "1"])])).toThrow(/needs --clip/);
        return { projection: { refusals: ["missing --viewpoint", "missing --projection", "does not apply", "sheet formats only", "needs --clip"] } };
      },
    },
    "export-file-names": {
      subject: async () => {
        await prepare();
        const base = (extra: readonly string[]): readonly string[] => ["--style", "realistic", "--asset", "standing-adult", "--pose", "relaxed", "--view", "light-line", "--scale", "100", "--language", "en", "--out", "scratch", ...extra];
        return withScratch(async (directory) => {
          const names: string[] = [];
          const run = async (extra: readonly string[]): Promise<void> => {
            const options = parseArguments(base(extra).map((value) => (value === "scratch" ? directory : value)));
            names.push(...(await runExport(options)).map((path) => path.slice(directory.length + 1)));
          };
          for (const viewpoint of ["elevation", "front", "plan"]) for (const format of ["svg", "dxf"]) await run(["--format", format, "--viewpoint", viewpoint]);
          for (const projection of PROJECTIONS) for (const format of ["sheet-svg", "sheet-dxf"]) await run(["--format", format, "--projection", projection]);
          expect(new Set(names).size).toBe(names.length);
          expect(names.length).toBe(10);
          expect(readdirSync(directory).sort()).toEqual([...names].sort());
          for (const viewpoint of ["elevation", "front", "plan"]) expect(names.filter((name) => name.includes(`-${viewpoint}-`)).length).toBe(2);
          const dxfName = names.find((name) => name.endsWith(".dxf") && name.includes("-plan-"))!;
          const dxf = readFileSync(join(directory, dxfName), "utf8");
          expect(dxf).toContain("staffage standing-adult relaxed light-line plan 1:100 physical");
          expect(dxf).toContain("STAFFAGE-NOTE");
          return { raw: raw({ names: [...names].sort(), dxf }), projection: { distinct: true, count: 10, perViewpoint: { elevation: 2, front: 2, plan: 2 }, note: "staffage standing-adult relaxed light-line plan 1:100 physical", noteLayer: true } };
        });
      },
    },
    "clip-instant-name": {
      subject: async () => withScratch(async (directory) => {
        const options = parseArguments(["--style", "realistic", "--asset", "walking-commuter", "--clip", "walk-cycle", "--time", "0.3", "--view", "light-line", "--viewpoint", "front", "--scale", "100", "--language", "en", "--format", "svg", "--out", directory]);
        const written = await runExport(options);
        expect(written).toHaveLength(1);
        expect(written[0]).toContain("-t0.3-light-line-realistic-front-1to100-");
        const svg = readFileSync(written[0]!, "utf8");
        expect(svg).toContain(`viewpoint="front"`);
        return { raw: raw({ name: written[0]!.slice(directory.length + 1), svg }), projection: { count: 1, instantInName: true, viewpointAttribute: "front" } };
      }),
    },
    "analysis-dxf-layers": {
      subject: async () => {
        await prepare();
        const out: Record<string, { cli: string; browser: string }> = {};
        for (const view of ["forces", "moments"] as const)
          await withScratch(async (directory) => {
            const asset = assets.get("forklift")!;
            const denominator = scaleOf(asset, 0);
            const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator } });
            const browser = writeDxf(modelScene(state, { viewpoint: "elevation", analysis: { structure: solveStructure(state) }, diagrams: ["moment"] }));
            const options = parseArguments(["--style", "realistic", "--asset", "forklift", "--pose", asset.presentation.defaultPose, "--view", view, "--viewpoint", "elevation", "--scale", String(denominator), "--language", "en", "--format", "dxf", "--out", directory]);
            const cli = readFileSync((await runExport(options))[0]!, "utf8");
            const layers = (text: string): string[] => [...new Set([...text.matchAll(/\n {2}8\n([^\n]+)\n/gu)].map((match) => match[1]!))].filter((name) => name !== "STAFFAGE-NOTE").sort();
            const count = (text: string): number => [...text.matchAll(/\n {2}0\nLWPOLYLINE\n/gu)].length;
            expect(layers(cli)).toEqual(layers(browser));
            expect(count(cli), `layers ${layers(cli).join(",")} against ${layers(browser).join(",")}`).toBe(count(browser));
            expect(layers(cli)).toContain(view === "moments" ? "ANALYSIS-DIAGRAM" : "ANALYSIS-ARROWS");
            out[view] = { cli, browser };
          });
        return { raw: raw(out), projection: { forces: { sameLayers: true, samePolylines: true, analysisLayer: "ANALYSIS-ARROWS" }, moments: { sameLayers: true, samePolylines: true, analysisLayer: "ANALYSIS-DIAGRAM" } } };
      },
    },
    "dwg-encoder-handoff": {
      subject: async () => {
        configureDwg({});
        const previous = process.env["SEMIO_STAFFAGE_DWG_CLI"];
        process.env["SEMIO_STAFFAGE_DWG_CLI"] = "fake-encoder";
        const copy: ToolPort = { run: async (_tool, args) => (copyFileSync(args[0]!, args[1]!), "") };
        try {
          return await withScratch(async (directory) => {
            const run = async (name: string): Promise<string> => {
              const options = parseArguments(["--style", "realistic", "--asset", "standing-adult", "--pose", "relaxed", "--view", "light-line", "--viewpoint", "front", "--scale", "100", "--language", "en", "--format", "dwg", "--out", join(directory, name)]);
              return readFileSync((await runExport(options, copy))[0]!, "utf8");
            };
            const first = await run("a");
            expect(first).toBe(await run("b"));
            const scene = JSON.parse(first) as { layers: { name: string; texts: { text: string }[] }[] };
            expect(scene.layers.find((layer) => layer.name === "STAFFAGE-NOTE")!.texts[0]!.text).toBe("staffage standing-adult relaxed light-line front 1:100 physical");
            return { raw: first, projection: { note: "staffage standing-adult relaxed light-line front 1:100 physical", rerunIdentical: true } };
          });
        } finally {
          if (previous === undefined) delete process.env["SEMIO_STAFFAGE_DWG_CLI"];
          else process.env["SEMIO_STAFFAGE_DWG_CLI"] = previous;
          configureDwg({});
        }
      },
    },
    "dwg-sheets": {
      subject: async () => {
        await prepare();
        configureDwg({ wasm: readFileSync(ensureDwgWasm()) });
        try {
          const sheets: { dwg: string; dxf: string }[] = [];
          for (const entry of CASES)
            for (const projection of PROJECTIONS) {
              const b = built(entry, projection, "en");
              const model = withNote(modelSheet(b.state, { projection, denominator: b.denominator, language: "en", analysis: b.analysis, diagrams: diagramsOf(entry.view) }), "note", b.denominator);
              const bytes = await writeDwg(model);
              expectSameDrawing(await readDwgBytes(bytes), model);
              sheets.push({ dwg: b64(bytes), dxf: writeDxf(model, "note") });
            }
          return { raw: raw(sheets), projection: { count: sheets.length, sameDrawing: true } };
        } finally {
          configureDwg({});
        }
      },
    },
    "dwg-sheet-export": {
      subject: async () => {
        await prepare();
        ensureDwgWasm();
        configureDwg({});
        return withScratch(async (directory) => {
          const options = parseArguments(["--style", "realistic", "--asset", "standing-adult", "--pose", "relaxed", "--view", "light-line", "--projection", "third", "--scale", "100", "--language", "en", "--format", "sheet-dwg", "--out", directory]);
          const files = await runExport(options);
          expect(files).toHaveLength(1);
          expect(files[0]).toContain("sheet-third");
          const bytes = readFileSync(files[0]!);
          const report = await readDwgBytes(bytes);
          const note = report.entities.find((entity) => entity.layer === "STAFFAGE-NOTE")!.text!;
          expect(note).toMatch(/^staffage standing-adult relaxed light-line sheet-third 1:100 /u);
          const asset = assets.get("standing-adult")!;
          const state = evaluate(asset, { kind: "pose", pose: "relaxed" }, { kind: "scale", scale: { denominator: 100 } });
          const model = withNote(modelSheet(state, { projection: "third", denominator: 100, language: "en", analysis: {}, diagrams: [], axonometric: false }), note, 100);
          expectSameDrawing(report, model);
          return { raw: raw({ dwg: b64(bytes), dxf: writeDxf(model, note), note }), projection: { files: 1, sheetInName: true, noteMatches: true, sameDrawing: true } };
        });
      },
    },
    "mp4-name": {
      subject: async () => withScratch(async (directory) => {
        const calls: { tool: string; args: readonly string[] }[] = [];
        const record: ToolPort = { run: async (tool, args) => (calls.push({ tool, args }), "") };
        const options = parseArguments(["--style", "realistic", "--asset", "standing-adult", "--pose", "relaxed", "--view", "light-line", "--viewpoint", "plan", "--scale", "100", "--language", "en", "--format", "mp4", "--out", directory]);
        const written = await runExport(options, record);
        expect(written[0]).toContain("-light-line-realistic-plan-1to100.mp4");
        const ffmpeg = calls.find((call) => call.tool === "ffmpeg")!;
        expect(ffmpeg.args.join(" ")).toContain("comment=staffage standing-adult relaxed light-line plan 1:100 physical");
        return { raw: raw({ name: written[0]!.slice(directory.length + 1), arguments: ffmpeg.args.join(" ") }), projection: { nameEnds: true, comment: "comment=staffage standing-adult relaxed light-line plan 1:100 physical" } };
      }),
    },
    "clip-and-zip": {
      subject: async () => {
        expect(videoFileName("standing-adult", "walk", "light-line", "plan", 100, "mp4")).toBe("standing-adult-walk-light-line-plan-1to100.mp4");
        const frame = (value: number): VideoFrame => ({ data: new Uint8ClampedArray(Array.from({ length: 16 * 16 * 4 }, (_, at) => (at % 4 === 3 ? 255 : (value + at) % 256))), width: 16, height: 16 });
        const clip = async () => encodeClip((async function* () { for (const value of [1, 1, 9]) yield frame(value); })(), "mp4", { viewpoint: "front", fps: 10, frameCount: 3 });
        const [a, b] = [await clip(), await clip()];
        expect(a.viewpoint).toBe("front");
        expect(Buffer.from(a.bytes).equals(Buffer.from(b.bytes))).toBe(true);
        const schedule = frameSchedule({ durationS: 0.3, loop: false }, 10);
        const input = { asset: "standing-adult", clip: "relaxed", view: "light-line", viewpoint: "plan", scaleDenominator: 100, widthPx: 1, heightPx: 1, transparent: true } as const;
        const zip = async () => writePngSequenceZip(schedule, input, (async function* () { for (let i = 0; i < schedule.count; i++) yield new Uint8Array([137, 80, 78, 71, i]); })());
        const [x, y] = [await zip(), await zip()];
        expect(Buffer.from(x).equals(Buffer.from(y))).toBe(true);
        expect(new TextDecoder().decode(x)).toContain(`"viewpoint": "plan"`);
        expect(new TextDecoder().decode(x)).toContain(frameName(0));
        return { raw: raw({ videoName: videoFileName("standing-adult", "walk", "light-line", "plan", 100, "mp4"), zip: b64(x), mp4: b64(a.bytes), firstFrame: frameName(0), count: schedule.count }), projection: { videoName: true, clipViewpoint: "front", mp4Identical: true, zipIdentical: true, manifestViewpoint: "plan", frameNamed: true, frames: schedule.count } };
      },
    },
    "model-space-extents": {
      subject: async () => {
        await prepare();
        const asset = assets.get("standing-adult")!;
        const state = evaluate(asset, { kind: "pose", pose: "relaxed" }, { kind: "scale", scale: { denominator: 100 } });
        const extent = (viewpoint: Viewpoint) => {
          const points = modelScene(state, { viewpoint }).layers.filter((layer) => layer.name !== "GROUND").flatMap((layer) => layer.polylines.flatMap((line) => line.points));
          return { x: Math.max(...points.map((p) => p.x)) - Math.min(...points.map((p) => p.x)), y: Math.max(...points.map((p) => p.y)) - Math.min(...points.map((p) => p.y)) };
        };
        near(extent("elevation").y, extent("front").y, "elevation height against front height");
        near(extent("front").x, extent("plan").y, "front depth against plan depth");
        near(extent("elevation").x, extent("plan").x, "elevation width against plan width");
        const dxf = Object.fromEntries((["elevation", "front", "plan"] as const).map((viewpoint) => [viewpoint, writeDxf(modelScene(state, { viewpoint }))]));
        return { raw: raw(dxf), projection: { elevationHeightIsFrontHeight: true, frontDepthIsPlanDepth: true, elevationWidthIsPlanWidth: true } };
      },
    },
  },
});
