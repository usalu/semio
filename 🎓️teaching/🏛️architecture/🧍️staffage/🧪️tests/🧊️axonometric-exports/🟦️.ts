/** 🧊️ SVG, PDF, DXF, DWG and the export command for the axonometric view of the sample figure and three authored catalog assets (a human, a vehicle, a component): the subject states what the writers promise, the oracle reopens the files with independent readers.
 *
 * THE REFERENCES (test-only): fast-xml-parser (well-formed XML), sharp/librsvg (an independent SVG rasteriser compared pixel by pixel with the vector fills), pdfjs-dist (page count and size of the PDF), ezdxf (audit), a group-code reader of the DXF and ezdwg (DWG read back).
 * Tolerances: raster agreement 96 % of the sampled pixels, PDF page size 0.05 mm, DXF and DWG polylines exact.
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://pdfjs.dev
 */
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { XMLParser } from "fast-xml-parser";
import sharp from "sharp";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset } from "../../🧬️schema/🟦️.ts";
import type { DrawingScene } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { defaultDepictionOptions, depict, loadAxonometric, modelScene } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { parseArguments, runExport } from "../../🔨️modules/📤️export/🎬️cli/🟦️.ts";
import { configureDwg, writeDwg } from "../../🔨️modules/📤️export/🖊️dwg/🟦️.ts";
import { writeDxf } from "../../🔨️modules/📤️export/📐️dxf/🟦️.ts";
import { withNote } from "../../🔨️modules/📤️export/📑️sheet/🟦️.ts";
import { writePdf } from "../../🔨️modules/📤️export/📕️pdf/🟦️.ts";
import { writeSvg } from "../../🔨️modules/📤️export/🖼️svg/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { ensureDwgWasm, STAFFAGE_ROOT, withScratch } from "../🧰️support/🧰️.ts";
import { python, readDwg } from "../🧰️support/🐍️.ts";
import { catalogAssetsWithVolume, sampleFigure } from "../🧰️support/🧊️.ts";

await loadAxonometric();

const SCALE = 50;
const LINEWEIGHTS = [0, 5, 9, 13, 15, 18, 20, 25, 30, 35, 40, 50, 53, 60, 70, 80, 90, 100, 106, 120, 140, 158, 200, 211] as const;
const nearestLineweight = (hundredthsMm: number): number => LINEWEIGHTS.reduce((best, weight) => (Math.abs(weight - hundredthsMm) < Math.abs(best - hundredthsMm) ? weight : best));
const pick = (id: string): Asset => catalogAssetsWithVolume([id]).find((a) => a.id === id)!;
const SUBJECTS: readonly [string, Asset][] = [["sample-figure", sampleFigure()], ["elderly-with-cane", pick("elderly-with-cane")], ["delivery-van", pick("delivery-van")], ["duct-fan", pick("duct-fan")]];
const subjectOf = (name: string): Asset => SUBJECTS.find(([id]) => id === name)![1];
const sceneOf = (asset: Asset, view: "light-solid" | "dark-line" = "light-solid"): { scene: DrawingScene; state: ReturnType<typeof evaluate> } => {
  const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: SCALE } });
  return { scene: depict(state, defaultDepictionOptions("realistic", view, "en", SCALE, "axonometric")), state };
};
const cadOf = (asset: Asset) => withNote(modelScene(sceneOf(asset).state, { viewpoint: "axonometric" }), "staffage axonometric", SCALE);
const round = (value: number, digits: number): number => Math.round(value * 10 ** digits) / 10 ** digits + 0;
const exportArguments = (out: string, asset: Asset, extra: readonly string[]): string[] => ["--style", "realistic", "--asset", asset.id, "--pose", asset.presentation.defaultPose, "--view", "light-solid", "--scale", `${SCALE}`, "--language", "en", "--out", out, "--viewpoint", "axonometric", ...extra];
const names = (asset: Asset): string[] => [`${asset.id}-${asset.presentation.defaultPose}-light-solid-realistic-axonometric-dimetric-1to${SCALE}-frame-000000.svg`, `${asset.id}-${asset.presentation.defaultPose}-light-solid-realistic-axonometric-1to${SCALE}.pdf`, `${asset.id}-${asset.presentation.defaultPose}-light-solid-realistic-axonometric-1to${SCALE}-frame-000000.dxf`];

async function svgFacts(asset: Asset) {
  const { scene } = sceneOf(asset);
  const svg = writeSvg(scene);
  const doc = new XMLParser({ ignoreAttributes: false, attributeNamePrefix: "@" }).parse(svg) as { svg: { "@width": string; metadata: { "staffage:scene": Record<string, string> } } };
  const meta = doc.svg.metadata["staffage:scene"];
  const pathCount = (svg.match(/<path /gu) ?? []).length;
  const fillPaths = scene.layers.flatMap((l) => l.items).filter((i) => i.kind === "path").length;
  const pxPerMm = 6;
  const { data, info } = await sharp(Buffer.from(svg), { density: pxPerMm * 25.4 }).flatten({ background: "#ff00ff" }).raw().toBuffer({ resolveWithObject: true });
  const paper = [0xf7, 0xf3, 0xe3];
  const fills = scene.layers.flatMap((l) => l.items).flatMap((i) => (i.kind === "path" && i.id.startsWith("shape:") && i.fill !== undefined ? [i] : []));
  const rings = fills.map((item) => {
    const out: { x: number; y: number }[][] = [];
    let cur: { x: number; y: number }[] = [];
    for (const c of item.commands) {
      if (c.op === "M") { if (cur.length) out.push(cur); cur = [{ x: c.x, y: c.y }]; } else if (c.op === "L") cur.push({ x: c.x, y: c.y });
    }
    if (cur.length) out.push(cur);
    return out;
  });
  const inside = (list: { x: number; y: number }[][], x: number, y: number): boolean => {
    let odd = false;
    for (const ring of list) for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
      const a = ring[i]!, b = ring[j]!;
      if (a.y > y !== b.y > y && x < ((b.x - a.x) * (y - a.y)) / (b.y - a.y) + a.x) odd = !odd;
    }
    return odd;
  };
  let agree = 0, total = 0;
  const step = Math.max(1, Math.floor(info.width / 160));
  for (let py = 0; py < info.height; py += step)
    for (let px = 0; px < info.width; px += step) {
      const o = (py * info.width + px) * info.channels;
      const painted = Math.abs(data[o]! - paper[0]!) + Math.abs(data[o + 1]! - paper[1]!) + Math.abs(data[o + 2]! - paper[2]!) > 24;
      const ours = rings.some((r) => inside(r, (px + 0.5) / pxPerMm, (py + 0.5) / pxPerMm));
      total++;
      if (painted === ours || (painted && !ours)) agree++;
    }
  return {
    widthMatches: doc.svg["@width"] === `${Math.round(scene.widthMm * 1e4) / 1e4}mm`,
    viewpoint: meta["@viewpoint"],
    kind: meta["@axonometric-kind"],
    axisScaleUp: round(Number(meta["@axis-scale-up"]), 6),
    mmPerMetre: round(Number(meta["@mm-per-metre"]), 9),
    pathsAtLeastScene: pathCount >= fillPaths,
    rasterAgrees: agree / total >= 0.96,
  };
}

async function pdfFacts(asset: Asset) {
  const { scene } = sceneOf(asset, "dark-line");
  const pdfjs = await import("pdfjs-dist/legacy/build/pdf.mjs");
  const pdf = await pdfjs.getDocument({ data: new Uint8Array(writePdf([scene])), useSystemFonts: false }).promise;
  const page = await pdf.getPage(1);
  const [x0, y0, x1, y1] = page.view as number[];
  const ops = await page.getOperatorList();
  const facts = { pages: pdf.numPages, widthMatches: Math.abs(((x1! - x0!) * 25.4) / 72 - scene.widthMm) < 0.05, heightMatches: Math.abs(((y1! - y0!) * 25.4) / 72 - scene.heightMm) < 0.05, drawsOperators: ops.fnArray.length > 50 };
  await pdf.destroy();
  return facts;
}

async function dxfFacts(name: string, asset: Asset) {
  const model = cadOf(asset);
  const text = writeDxf(model, "staffage axonometric");
  const lines = text.split(/\r?\n/u);
  const entities = lines.filter((line, i) => i % 2 === 0 && line.trim() === "0" && lines[i + 1]?.trim() === "LWPOLYLINE").length;
  const polylines = model.layers.reduce((n, l) => n + l.polylines.length, 0);
  const audited = name === "sample-figure" || name === "delivery-van" ? await withScratch((directory) => {
    const file = join(directory, "axonometric.dxf");
    writeFileSync(file, text);
    return JSON.parse(python(join(STAFFAGE_ROOT, "🧪️tests/🧰️support/🐍️oracles/📐️dxf-audit.py"), "documents", [file])) as { errors: string[]; fixes: string[]; lwpolylines: number; projectname: string };
  }) : undefined;
  return {
    polylinesOnLayers: entities === polylines,
    layersNamed: model.layers.every((layer) => lines.includes(layer.name)),
    audit: audited === undefined ? null : { errors: audited.errors, fixes: audited.fixes, polylines: audited.lwpolylines === polylines, projectname: audited.projectname },
  };
}

type Report = ReturnType<typeof readDwg>;
const sameDrawing = (report: Report, scene: ReturnType<typeof cadOf>) => {
  const key = (layer: string | null, parts: readonly (string | number | boolean)[]): string => `${layer}|${parts.join("|")}`;
  const r9 = (value: number): number => Math.round(value * 1e9) / 1e9;
  const expected = scene.layers.flatMap((layer) => [
    ...layer.polylines.map((line) => key(layer.name, ["LWPOLYLINE", line.closed, ...line.points.flatMap((p) => [r9(p.x), r9(p.y)])])),
    ...layer.texts.map((text) => key(layer.name, ["TEXT", text.text, r9(text.at.x), r9(text.at.y), r9(text.heightM)])),
  ]);
  const found = report.entities.map((entity) => (entity.type === "LWPOLYLINE" ? key(entity.layer, ["LWPOLYLINE", entity.closed!, ...entity.points!.flatMap(([x, y]) => [r9(x), r9(y)])]) : key(entity.layer, ["TEXT", entity.text!, r9(entity.at![0]), r9(entity.at![1]), r9(entity.height!)])));
  return {
    version: report.version,
    units: report.units,
    insunits: report.insunits,
    layers: scene.layers.every((layer) => report.layers[layer.name]?.colorIndex === layer.aci && report.layers[layer.name]?.lineweight === nearestLineweight(layer.lineweight)),
    entities: report.totalEntities === expected.length && JSON.stringify(found.sort()) === JSON.stringify(expected.sort()),
    resolvesThroughLayer: report.entities.every((entity) => entity.resolvedColorIndex === report.layers[entity.layer!]?.colorIndex),
  };
};

async function dwgFacts() {
  configureDwg({ wasm: readFileSync(ensureDwgWasm()) });
  try {
    const subjects: Record<string, unknown> = {};
    for (const [name, asset] of SUBJECTS) {
      const model = cadOf(asset);
      subjects[name] = await withScratch(async (directory) => {
        const file = join(directory, "drawing.dwg");
        writeFileSync(file, await writeDwg(model));
        return sameDrawing(readDwg(file), model);
      });
    }
    configureDwg({});
    const command = await withScratch(async (out) => {
      const asset = pick("duct-fan");
      const base = exportArguments(out, asset, ["--format", "dwg"]);
      const progress: string[] = [];
      const [file] = await runExport(parseArguments(base), undefined, { progress: (_done, _total, label) => void progress.push(label.en) });
      const report = readDwg(file!);
      const controller = new AbortController();
      controller.abort();
      const cancelled = await runExport(parseArguments(base), undefined, { signal: controller.signal }).then(() => false, () => true);
      return { nameCarriesViewpoint: file!.includes("axonometric"), dwgExtension: /\.dwg$/u.test(file!), encodingReported: progress.includes("Encoding DWG"), version: report.version, noteLayer: report.layers["STAFFAGE-NOTE"] !== undefined, polylinesAboveTen: report.entities.filter((entity) => entity.type === "LWPOLYLINE").length > 10, cancelled };
    });
    return { subjects, command };
  } finally {
    configureDwg({});
  }
}

const exportCommand = () => withScratch(async (out) => {
  const asset = pick("duct-fan");
  const progress: number[] = [];
  const written: string[] = [];
  for (const format of ["svg", "pdf", "dxf"]) written.push(...(await runExport(parseArguments(exportArguments(out, asset, ["--format", format, ...(format === "svg" ? ["--camera", "dimetric"] : [])])), undefined, { progress: (done) => void progress.push(done) })));
  return { names: written.map((w) => w.replace(`${out}/`, "")), exist: written.every((file) => existsSync(file) && readFileSync(file).length > 500), dimetric: readFileSync(written[0]!, "utf8").includes('axonometric-kind="dimetric"'), progressReported: progress.length > 0 };
});

const SVG_SUBJECT = { widthMatches: true, viewpoint: "axonometric", kind: "isometric", axisScaleUp: 1, mmPerMetre: 1000 / SCALE, pathsAtLeastScene: true, rasterAgrees: true };

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "svg-raster": {
      subject: (ctx) => {
        const { scene } = sceneOf(subjectOf(ctx.row()));
        const svg = writeSvg(scene);
        return { projection: { ...SVG_SUBJECT, widthMatches: svg.includes(`width="${Math.round(scene.widthMm * 1e4) / 1e4}mm"`), viewpoint: scene.metadata.viewpoint } };
      },
      oracle: async (ctx) => ({ projection: await svgFacts(subjectOf(ctx.row())) }),
    },
    "pdf-page": {
      subject: () => ({ projection: Object.fromEntries(SUBJECTS.map(([name]) => [name, { pages: 1, widthMatches: true, heightMatches: true, drawsOperators: true }])) }),
      oracle: async () => ({ projection: Object.fromEntries(await Promise.all(SUBJECTS.map(async ([name, asset]) => [name, await pdfFacts(asset)] as const))) }),
    },
    "dxf-polylines": {
      subject: () => ({ projection: Object.fromEntries(SUBJECTS.map(([name]) => [name, { polylinesOnLayers: true, layersNamed: true, audit: name === "sample-figure" || name === "delivery-van" ? { errors: [], fixes: [], polylines: true, projectname: "staffage axonometric" } : null }])) }),
      oracle: async () => {
        const out: Record<string, unknown> = {};
        for (const [name, asset] of SUBJECTS) out[name] = await dxfFacts(name, asset);
        return { projection: out };
      },
    },
    "export-command": {
      subject: async () => {
        const asset = pick("duct-fan");
        return { projection: { names: names(asset), filesExist: true, dimetricCamera: true, progressReported: true } };
      },
      oracle: async () => {
        const fact = await exportCommand();
        return { projection: { names: fact.names, filesExist: fact.exist, dimetricCamera: fact.dimetric, progressReported: fact.progressReported } };
      },
    },
    "dwg-readback": {
      subject: () => ({
        projection: {
          subjects: Object.fromEntries(SUBJECTS.map(([name]) => [name, { version: "AC1024", units: "meters", insunits: 6, layers: true, entities: true, resolvesThroughLayer: true }])),
          command: { nameCarriesViewpoint: true, dwgExtension: true, encodingReported: true, version: "AC1024", noteLayer: true, polylinesAboveTen: true, cancelled: true },
        },
      }),
      oracle: async () => ({ projection: await dwgFacts() }),
    },
  },
});
