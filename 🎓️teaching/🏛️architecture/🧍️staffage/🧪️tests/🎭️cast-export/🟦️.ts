/** 🎭️ The cast exporter: figure-only frames, frame counts, mirror, thermal clips and timelines, one stable viewBox, the manifest schema and the command line; the subject reads the output with string scans, ajv and jsdom (the oracle) with an XML parser and a JSON Schema validator.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🎭️cast-export/🔣️.json — the language-agnostic vectors
 * @see ../../🔨️modules/📤️export/🎭️cast/🟦️.ts — the exporter
 */
import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import Ajv from "ajv";
import { JSDOM } from "jsdom";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { castManifestIssues, type CastIndex, type CastManifest } from "../../🔨️modules/📤️export/🎭️cast/🧬️schema/🟦️.ts";
import { FLOW_STYLE } from "../../🔨️modules/🎨️depiction/🌊️flow-view/🟦️.ts";
import { exportCast, isEntry, parseArguments, processAlive, watchParent } from "../../🔨️modules/📤️export/🎭️cast/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadEnvironments } from "../../🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { STAFFAGE_ROOT, fixture, withScratch } from "../🧰️support/🧰️.ts";

type Expected = { asset: string; view: string; frames: number; fps: number; durationS: number; loop: boolean; mmPerMetre: number };
type Vectors = { manifest: CastManifest; inks: Record<"dark" | "light", string>; expected: Record<string, Expected>; mirrorOf: Record<string, string>; viewpoints: Record<string, string>; viewpointsDiffer: [string, string][]; identicalOutput: Record<string, string>; refused: { name: string; cast: unknown; message: string; withdrawn?: number }[]; invalid: { name: string; cast: unknown; issue: string }[] };
type Cancellation = { manifest: CastManifest; completeIds: string[]; slowIds: string[]; slowFrames: number; cancelAfterFrames: number; cancelledExitCode: number; linkedEntry: { ids: string[]; mustReport: string; mustWrite: string }; progress: Record<"pid" | "cast" | "frames" | "cancelled", string>; expectedProgress: Record<string, string[]> };
type Reader = "string" | "dom";

const vectors = fixture<Vectors>("🎭️cast-export");
const cancellation = fixture<Cancellation>("🎭️cast-cancellation");
const schema = JSON.parse(readFileSync(join(STAFFAGE_ROOT, "🔨️modules/📤️export/🎭️cast/🧬️schema/🔣️.schema.json"), "utf8"));
const validate = new Ajv({ strict: true, allErrors: true }).compile(schema);
const ids = Object.keys(vectors.manifest.casts);
const cli = join(STAFFAGE_ROOT, "🔨️modules/📤️export/🎭️cast/🟦️.ts");
const bun = process.versions.bun ? process.execPath : "bun";
const read = (root: string, id: string): CastIndex => JSON.parse(readFileSync(join(root, id, "🔣️.json"), "utf8")) as CastIndex;
const svgOf = (root: string, id: string, name: string): string => readFileSync(join(root, id, name), "utf8");
const listing = (directory: string): string[] => readdirSync(directory, { recursive: true, encoding: "utf8" }).sort();
const digits = (value: number): number => Number(value.toPrecision(9));
const near = (a: number, b: number, tolerance: number): boolean => Math.abs(a - b) <= tolerance;
const requireBun = (): void => {
  if (spawnSync(bun, ["--version"], { encoding: "utf8" }).status !== 0) throw new Error(`Bun is provisioned by repo, but \`${bun} --version\` failed: fix the environment (repo tools setup) instead of skipping this case.`);
};

const { window } = new JSDOM();
const parser = new window.DOMParser();
const parseSvg = (svg: string): Document => {
  const document = parser.parseFromString(svg, "image/svg+xml");
  if (document.documentElement.localName !== "svg" || document.documentElement.namespaceURI !== "http://www.w3.org/2000/svg") throw Error(`Invalid cast SVG: ${document.documentElement.textContent}`);
  return document;
};

type Stroke = { width: number; opacity: number; parcel: string };
type SvgFacts = { viewBox: string | null; texts: number; tspans: number; paths: number; cast: boolean; background: boolean; legendEmpty: boolean; annotationsEmpty: boolean; strokes: (prefix: string) => Stroke[]; hasId: (prefix: string) => boolean };
const emptyGroup = (svg: string, id: string): boolean => !svg.includes(`id="${id}"`) || new RegExp(`id="${id}"[^>]*/>`, "u").test(svg) || new RegExp(`id="${id}"[^>]*>\\s*</g>`, "u").test(svg);
const attribute = (tag: string | undefined, name: string): number | undefined => {
  const found = new RegExp(`${name}="([^"]*)"`, "u").exec(tag ?? "");
  return found === null ? undefined : Number(found[1]);
};
function facts(svg: string, reader: Reader): SvgFacts {
  if (reader === "string")
    return {
      viewBox: /viewBox="([^"]*)"/u.exec(svg)?.[1] ?? null,
      texts: (svg.match(/<text\b/gu) ?? []).length,
      tspans: (svg.match(/<tspan\b/gu) ?? []).length,
      paths: (svg.match(/<path\b/gu) ?? []).length,
      cast: svg.includes('id="staffage-cast"'),
      background: svg.includes('id="staffage-background"'),
      legendEmpty: emptyGroup(svg, "staffage-legend"),
      annotationsEmpty: emptyGroup(svg, "staffage-annotations"),
      hasId: (prefix) => svg.includes(`id="${prefix}`),
      strokes: (prefix) =>
        svg.split("<g ").slice(1).flatMap((chunk) => {
          const id = /\bid="([^"]*)"/u.exec(chunk.split(">")[0]!)?.[1];
          if (id === undefined || !id.startsWith(prefix)) return [];
          const tag = /<path\b[^>]*>/u.exec(chunk)?.[0];
          return [{ width: attribute(tag, "stroke-width") ?? Number.NaN, opacity: attribute(tag, "stroke-opacity") ?? 1, parcel: id.replace(/-\d+$/u, "") }];
        }),
    };
  const document = parseSvg(svg);
  return {
    viewBox: document.documentElement.getAttribute("viewBox"),
    texts: document.querySelectorAll("text").length,
    tspans: document.querySelectorAll("tspan").length,
    paths: document.querySelectorAll("path").length,
    cast: document.getElementById("staffage-cast") !== null,
    background: document.getElementById("staffage-background") !== null,
    legendEmpty: (document.getElementById("staffage-legend")?.children.length ?? 0) === 0,
    annotationsEmpty: (document.getElementById("staffage-annotations")?.children.length ?? 0) === 0,
    hasId: (prefix) => document.querySelector(`[id^='${prefix}']`) !== null,
    strokes: (prefix) => [...document.querySelectorAll(`g[id^='${prefix}']`)].map((g) => ({ width: Number(g.querySelector("path")?.getAttribute("stroke-width")), opacity: Number(g.querySelector("path")?.getAttribute("stroke-opacity") ?? 1), parcel: g.id.replace(/-\d+$/u, "") })),
  };
}

type Shared = { root: string; indexes: readonly CastIndex[] };
let shared: Promise<Shared> | undefined;
const exported = (): Promise<Shared> => {
  shared ??= (async () => {
    const root = mkdtempSync(join(tmpdir(), "staffage-cast-"));
    process.on("exit", () => rmSync(root, { recursive: true, force: true }));
    return { root, indexes: await exportCast(vectors.manifest, ids, root) };
  })();
  return shared;
};
const scratch = async <T>(body: (directory: string) => Promise<T>): Promise<T> => {
  const out = mkdtempSync(join(tmpdir(), "staffage-cast-scratch-"));
  try {
    return await body(out);
  } finally {
    rmSync(out, { recursive: true, force: true });
  }
};
const cast = (overrides: Record<string, unknown>) => overrides as unknown;
const manifestOf = (casts: Record<string, unknown>) => ({ version: 1, casts }) as unknown as CastManifest;
const run = (args: string[]) => spawnSync(bun, [cli, ...args], { encoding: "utf8" });
const common = (out: string) => ["--out", out, "--lod", "full", "--output-fps", "30"];

const manifestRows = async (decide: (manifest: unknown) => boolean) => {
  const course = JSON.parse(readFileSync(join(STAFFAGE_ROOT, "../⚡️energy/🏗️authoring/🎨️visuals/🧍️staffage/🔣️.json"), "utf8")) as CastManifest;
  return [
    { name: "fixture manifest", valid: decide(vectors.manifest) },
    ...vectors.invalid.map(({ name, cast: bad }) => ({ name, valid: decide({ version: 1, casts: { bad } }) })),
    { name: "course manifest", valid: decide(course) },
    { name: "a cast id that is not a slug and a wrong version", valid: decide({ version: 2, casts: { "Bad Id": vectors.manifest.casts["radiator-rated"] } }) },
  ];
};

async function framesAndIndex(reader: Reader) {
  const { root, indexes } = await exported();
  return ids.map((id) => {
    const index = read(root, id);
    const expected = vectors.expected[id]!;
    const unique = [...new Set(index.frames)];
    return {
      id,
      frames: index.frames.length,
      expectedFrames: expected.frames,
      uniqueFiles: unique.length,
      directoryMatches: JSON.stringify(readdirSync(join(root, id)).sort()) === JSON.stringify(["🔣️.json", ...unique].sort()),
      first: index.frames[0],
      fps: digits(index.fps),
      loop: index.loop,
      durationS: digits(index.durationS),
      view: index.view,
      mmPerMetre: index.mmPerMetre,
      returned: JSON.stringify(indexes.find((candidate) => candidate.cast === id)) === JSON.stringify(index),
      svgRoots: unique.filter((name) => (reader === "dom" ? parseSvg(svgOf(root, id, name)).documentElement.localName === "svg" : /<svg\b[^>]*xmlns="http:\/\/www\.w3\.org\/2000\/svg"/u.test(svgOf(root, id, name)))).length,
      tallEnough: index.logical.heightM > 0.3,
      roundsDurationTimesFps: id === "walker-line" ? index.frames.length === Math.round(index.durationS * index.fps) : true,
    };
  });
}

async function thinning() {
  return scratch(async (out) => {
    const toast = manifestOf({ toast: cast({ asset: "toaster", clip: "toast-cycle", view: "thermal", environment: "indoor-heated-winter", theme: "dark", viewpoint: "elevation", scale: 50, fps: 15 }) });
    const [clip] = await exportCast(toast, ["toast"], out);
    const slow = manifestOf({ slow: cast({ asset: "panel-radiator", pose: "comfort", view: "thermal", theme: "dark", viewpoint: "elevation", fps: 15, timeline: [{ t: 0, environment: "office-neutral", ease: "linear" }, { t: 100, environment: "summer-hot-sun", ease: "linear" }], scale: 50 }) });
    const [timeline] = await exportCast(slow, ["slow"], out);
    return {
      clip: { frames: clip!.frames.length, fractionalFps: near(clip!.fps, 599 / clip!.durationS, 1e-9), filesOncePerDistinctFrame: readdirSync(join(out, "toast")).length === new Set(clip!.frames).size + 1 },
      timeline: { durationS: timeline!.durationS, loop: timeline!.loop, frames: timeline!.frames.length, fractionalFps: near(timeline!.fps, 599 / 100, 1e-9), endsOnLastKey: near((timeline!.frames.length - 1) / timeline!.fps, 100, 1e-9) },
    };
  });
}

async function mirror(reader: Reader) {
  const { root } = await exported();
  return Object.entries(vectors.mirrorOf).map(([mirrored, plain]) => {
    const a = read(root, plain);
    const b = read(root, mirrored);
    const first = (id: string) => svgOf(root, id, "0000.svg");
    const matrix = (id: string) => (reader === "string" ? first(id).includes("matrix(-1 0 0 1") : [...parseSvg(first(id)).querySelectorAll("[transform]")].some((node) => node.getAttribute("transform")!.includes("matrix(-1 0 0 1")));
    return {
      mirrored,
      minXReflected: near(b.boundsM.minX, -a.boundsM.maxX, 1e-5),
      maxXReflected: near(b.boundsM.maxX, -a.boundsM.minX, 1e-5),
      maxYSame: near(b.boundsM.maxY, a.boundsM.maxY, 1e-6),
      originReflected: near(b.originMm[0] + a.originMm[0], (a.boundsM.maxX - a.boundsM.minX) * a.mmPerMetre, 1e-2),
      mirroredHasMatrix: matrix(mirrored),
      plainHasNoMatrix: !matrix(plain),
    };
  });
}

async function viewpoints() {
  const { root } = await exported();
  const first = (id: string) => svgOf(root, id, "0000.svg");
  const plan = read(root, "commuter-plan");
  const elevation = read(root, "walker-line");
  const depth = plan.boundsM.maxY - plan.boundsM.minY;
  return {
    declared: Object.entries(vectors.viewpoints).map(([id, viewpoint]) => ({ id, ok: vectors.manifest.casts[id]!.viewpoint === viewpoint })),
    differ: vectors.viewpointsDiffer.map(([a, b]) => ({ a, b, differs: first(a) !== first(b) })),
    heightEqual: near(plan.logical.heightM, elevation.logical.heightM, 1e-5),
    planShallow: depth < elevation.logical.heightM / 2,
    planDeep: depth > 0.4,
    limbsStretch: new Set(plan.frames).size > 1 && svgOf(root, "commuter-plan", plan.frames[0]!) !== svgOf(root, "commuter-plan", plan.frames[Math.floor(plan.frames.length / 2)]!),
  };
}

async function timelineSorted() {
  const { root } = await exported();
  return Object.entries(vectors.identicalOutput).map(([unsorted, sorted]) => {
    const a = read(root, unsorted);
    const b = read(root, sorted);
    return { unsorted, sorted, sameIndex: JSON.stringify({ ...a, cast: "" }) === JSON.stringify({ ...b, cast: "" }), sameFrames: [...new Set(a.frames)].every((name) => svgOf(root, unsorted, name) === svgOf(root, sorted, name)) };
  });
}

async function themeInk() {
  const { root } = await exported();
  const { inks } = vectors;
  const dark = svgOf(root, "radiator-thermal-dark", "0000.svg");
  const light = svgOf(root, "radiator-thermal-light", "0000.svg");
  return { darkHasDarkInk: dark.includes(`"${inks.dark}"`), darkHasNoLightStroke: !dark.includes(`stroke="${inks.light}"`), lightHasLightStroke: light.includes(`stroke="${inks.light}"`), lightHasNoDarkStroke: !light.includes(`stroke="${inks.dark}"`) };
}

async function flowView(reader: Reader) {
  const { root } = await exported();
  const frames = read(root, "breather-plume").frames;
  const paths = (id: string) => frames.map((name) => facts(svgOf(root, id, name), reader).paths);
  const plain = paths("breather-plain");
  const plume = paths("breather-plume");
  const layers = ["flow-stream-", "flow-vapour-", "flow-path-"];
  const retired = ['id="emitter', 'id="parcel-', 'id="pathline-', 'id="streamline', 'id="condensation-', "<text", 'id="flow-tracer', 'id="flow-fog'];
  const svgs = frames.map((name) => svgOf(root, "breather-plume", name));
  const a = read(root, "breather-plume");
  const b = read(root, "breather-plain");
  return {
    moreMarks: Math.min(...plume) > Math.max(...plain),
    everyLayer: svgs.every((svg) => layers.every((layer) => facts(svg, reader).hasId(layer))),
    noRetired: svgs.every((svg) => retired.every((marker) => !svg.includes(marker))),
    scenario: { kind: a.provenance.scenario.kind, flow: (a.provenance.scenario as { flow?: string[] }).flow },
    plainScenario: { kind: b.provenance.scenario.kind, flow: (b.provenance.scenario as { flow?: string[] }).flow },
    offsetS: a.provenance.clock.offsetS,
    maxPaths: a.logical.maxPaths === Math.max(...plume),
    sameBounds: JSON.stringify(a.logical.figureBoundsM) === JSON.stringify(b.logical.figureBoundsM),
    sameParts: JSON.stringify(a.logical.partsM) === JSON.stringify(b.logical.partsM),
    sameHeight: a.logical.heightM === b.logical.heightM,
  };
}

async function airDeveloped(reader: Reader) {
  return scratch(async (out) => {
    const base = { asset: "standing-adult", clip: "idle-breathing", view: "thermal", environment: "office-still", theme: "dark", viewpoint: "elevation", flow: ["pathlines"], fps: 2, scale: 50 };
    const still = { asset: "standing-adult", pose: "relaxed", view: "thermal", environment: "office-still", theme: "dark", viewpoint: "elevation", flow: ["streams", "pathlines"], flowDevelopS: 5, scale: 50 };
    const manifest = manifestOf({ cold: { ...base, flowDevelopS: 0.001, flowStrokeMm: 0.75 }, warm: { ...base, flowDevelopS: 5, flowStrokeMm: 0.75, flowSpacingMm: 0.2 }, sparse: { ...base, flowDevelopS: 5, flowSpacingMm: 6 }, trail: { ...base, flowDevelopS: 5, flowSpacingMm: 0.2, flowTrailS: 1 }, still });
    const refused = await exportCast(manifestOf({ undeveloped: base }), ["undeveloped"], out).then(() => "", (error: Error) => error.message);
    await exportCast(manifest, ["cold", "warm", "sparse", "trail", "still"], out);
    const strokes = (id: string, frame: number, prefix = "flow-path") => facts(svgOf(out, id, read(out, id).frames[frame]!), reader).strokes(prefix);
    const warm = strokes("warm", 0);
    const sparse = strokes("sparse", 0);
    const trail = strokes("trail", 0);
    const index = read(out, "warm");
    const posed = read(out, "still");
    return {
      undevelopedRefused: refused.includes("flow layers need flowDevelopS"),
      coldHasNoPath: strokes("cold", 0).length === 0,
      warmParcelsAbove20: new Set(warm.map((line) => line.parcel)).size > 20,
      warmWidth: warm.every((line) => near(line.width, (FLOW_STYLE.pathMm * 0.75) / FLOW_STYLE.streamMaxMm, 5e-5)),
      warmOpacity: JSON.stringify([...new Set(warm.map((line) => line.opacity))]) === JSON.stringify([0.9]),
      sparseThinner: sparse.length > 0 && sparse.length < warm.length / 2,
      sparseWidth: sparse.every((line) => near(line.width, FLOW_STYLE.pathMm, 5e-5)),
      sparseOneParcelEach: new Set(sparse.map((line) => line.parcel)).size === sparse.length,
      trailBands: new Set(trail.map((line) => line.opacity)).size === FLOW_STYLE.trailBands,
      trailMax: near(Math.max(...trail.map((line) => line.opacity)), 0.9, 1e-6),
      trailMin: near(Math.min(...trail.map((line) => line.opacity)), 0.9 / FLOW_STYLE.trailBands, 1e-6),
      figureAlone: index.logical.figureBoundsM.maxY < index.boundsM.maxY - 0.3 && near(index.logical.figureBoundsM.maxY, index.logical.heightM, 0.05),
      sameFigureBounds: JSON.stringify(read(out, "cold").logical.figureBoundsM) === JSON.stringify(index.logical.figureBoundsM) && JSON.stringify(read(out, "trail").logical.figureBoundsM) === JSON.stringify(index.logical.figureBoundsM),
      loopFrames: index.frames.length,
      loopFramesDiffer: new Set(index.frames).size > 1,
      poseOneFrame: JSON.stringify(posed.frames) === JSON.stringify(["0000.svg"]),
      poseHasStreams: strokes("still", 0, "flow-stream").length > 0,
      poseHasPaths: strokes("still", 0).length > 0,
      poseProvenance: posed.provenance.state.kind === "pose" && posed.provenance.clock.offsetS === 0 && posed.provenance.clock.frames === 1 && JSON.stringify((posed.provenance.scenario as { flow?: string[] }).flow) === JSON.stringify(["streams", "pathlines"]),
      poseFigureAlone: posed.logical.figureBoundsM.maxY < posed.boundsM.maxY - 0.3,
    };
  });
}

async function viewBoxes(reader: Reader) {
  const { root } = await exported();
  return ids.map((id) => {
    const index = read(root, id);
    const unique = [...new Set(index.frames)];
    const all = unique.map((name) => facts(svgOf(root, id, name), reader));
    const boxes = new Set(all.map((f) => f.viewBox));
    const [, , width, height] = [...boxes][0]!.split(" ").map(Number);
    const one = all[0]!;
    return {
      id,
      oneViewBox: boxes.size === 1,
      originInside: index.originMm[0] > 0 && index.originMm[0] <= width! && index.originMm[1] <= height!,
      widthMatches: near((index.boundsM.maxX - index.boundsM.minX) * index.mmPerMetre, width!, 5e-3),
      heightMatches: near((index.boundsM.maxY - index.boundsM.minY) * index.mmPerMetre, height!, 5e-3),
      figureOnly: one.texts === 0 && one.legendEmpty && one.annotationsEmpty && !one.background && one.cast,
      noTextInAnyFrame: all.every((f) => f.texts === 0 && f.tspans === 0),
    };
  });
}

async function soundFrames(reader: Reader) {
  const { root } = await exported();
  const thermal = ["walker-thermal", "radiator-transient"].map((id) => {
    const index = read(root, id);
    return { id, changes: svgOf(root, id, index.frames[0]!) !== svgOf(root, id, index.frames.at(-1)!) };
  });
  return scratch(async (out) => {
    await exportCast(vectors.manifest, ["radiator-rated"], out, {});
    const kettle = manifestOf({ kettle: cast({ asset: "electric-kettle", clip: "boil", view: "thermal", environment: "office-neutral", theme: "dark", viewpoint: "elevation", thermalSpanK: 78, scale: 50, fps: 5 }) });
    const [index] = await exportCast(kettle, ["kettle"], out);
    const files = readdirSync(join(out, "kettle")).filter((file) => file.endsWith(".svg"));
    return {
      thermal,
      deterministic: svgOf(out, "radiator-rated", "0000.svg") === svgOf(root, "radiator-rated", "0000.svg") && facts(svgOf(out, "radiator-rated", "0000.svg"), reader).cast,
      kettleFrames: index!.frames.length > 1,
      noNaN: files.every((name) => !svgOf(out, "kettle", name).includes("NaN")),
    };
  });
}

/** 🚫️ Fills `root` with the catalog in which `asset` declares its representation at 1:`denominator` unavailable: every other entry is linked, the category of the asset holds only the rewritten asset.
 * @see ../../🧬️schema/🟦️.ts — `UnavailableRepresentation` */
async function withdraw(root: string, asset: string, denominator: number): Promise<string> {
  const { loaded } = await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set([asset]));
  const { categoryFolder, folder, document } = loaded[0]!;
  for (const entry of readdirSync(DEFAULT_CATALOG_ROOT, { withFileTypes: true })) {
    if (entry.name === categoryFolder) continue;
    const source = join(DEFAULT_CATALOG_ROOT, entry.name);
    if (entry.isDirectory()) symlinkSync(source, join(root, entry.name), "junction");
    else copyFileSync(source, join(root, entry.name));
  }
  mkdirSync(join(root, categoryFolder, folder), { recursive: true });
  const unavailable = { status: "unavailable", denominator, cause: "below-printable-feature", reason: { en: "Withdrawn for this test.", de: "Für diesen Test zurückgezogen." }, limitingFeature: { en: "leaf", de: "Blatt" }, limitingSizeM: 0.001, alternatives: [{ kind: "scale", denominator: 200 }] };
  writeFileSync(join(root, categoryFolder, folder, "🔣️.json"), JSON.stringify({ ...document, asset: { ...document.asset, representations: { ...document.asset.representations, [denominator]: unavailable } } }));
  return root;
}

async function badInput() {
  const aborted = await withScratch(async (directory) => {
    const controller = new AbortController();
    controller.abort();
    const rejected = await exportCast(vectors.manifest, ["walker-line"], directory, { signal: controller.signal }).then(() => false, () => true);
    return { rejected, nothingWritten: !existsSync(join(directory, "walker-line")) };
  });
  const refused = [];
  for (const { name, cast: bad, message, withdrawn } of vectors.refused)
    refused.push(
      await withScratch(async (directory) => {
        const manifest = { version: 1, casts: { fine: vectors.manifest.casts["radiator-rated"], bad } } as unknown as CastManifest;
        const run = (catalog?: string) => exportCast(manifest, ["fine", "bad"], directory, { catalog }).then(() => "", (e: Error) => e.message);
        const error = withdrawn === undefined ? await run() : await withScratch(async (catalog) => run(await withdraw(catalog, (bad as { asset: string }).asset, withdrawn)));
        return { name, refused: new RegExp(message, "u").test(error) || error.includes(message), nothingWritten: readdirSync(directory).length === 0 };
      }),
    );
  const unknown = await withScratch(async (directory) => {
    const error = await exportCast(vectors.manifest, ["nobody"], directory).then(() => "", (e: Error) => e.message);
    return { refused: /unknown cast ids/u.test(error), nothingWritten: readdirSync(directory).length === 0 };
  });
  const base = ["--manifest", "m.json", "--out", "o", "--lod", "full", "--output-fps", "30"];
  const throws = (args: string[], pattern: RegExp) => { try { parseArguments(args); return false; } catch (error) { return pattern.test((error as Error).message); } };
  return {
    aborted,
    refused,
    unknown,
    arguments: {
      ids: JSON.stringify(parseArguments(["--manifest", "m.json", "--ids", "a,b", "--out", "o", "--lod", "preview", "--output-fps", "15"]).ids) === JSON.stringify(["a", "b"]),
      previewFpsCap: parseArguments(["--manifest", "m.json", "--ids", "a,b", "--out", "o", "--lod", "preview", "--output-fps", "15"]).lod.fpsCap === 7.5,
      noLanguage: !Object.hasOwn(parseArguments(base), "language"),
      outRequired: throws(["--manifest", "m.json", "--lod", "full", "--output-fps", "30"], /--out/u),
      lodRequired: throws(["--manifest", "m.json", "--out", "o", "--output-fps", "30"], /--lod/u),
      fpsRequired: throws(["--manifest", "m.json", "--out", "o", "--lod", "full"], /--output-fps/u),
      unknownLod: throws(["--manifest", "m.json", "--out", "o", "--lod", "thumb", "--output-fps", "30"], /unknown level of detail/u),
      languageRefused: throws([...base, "--language", "de"], /--language/u),
      parentParsed: parseArguments(base).parent === undefined && parseArguments([...base, "--parent", "4242"]).parent === 4242,
      badParents: ["abc", "0", "-3", "1.5"].map((bad) => throws([...base, "--parent", bad], /--parent/u)),
    },
  };
}

async function watching() {
  let alive = true;
  let calls = 0;
  const stop = watchParent(1, () => calls++, 5, () => alive);
  await new Promise((done) => setTimeout(done, 40));
  const whileAlive = calls;
  alive = false;
  await new Promise((done) => setTimeout(done, 60));
  const afterVanish = calls;
  stop();
  let stopped = 0;
  watchParent(1, () => stopped++, 5, () => false)();
  await new Promise((done) => setTimeout(done, 40));
  return { calledWhileAlive: whileAlive, calledAfterVanish: afterVanish, calledAfterStop: stopped, selfAlive: processAlive(process.pid) };
}

const progressRun = (directory: string) => {
  const manifest = join(directory, "manifest.json");
  writeFileSync(manifest, JSON.stringify(cancellation.manifest));
  const result = run(["--manifest", manifest, "--ids", cancellation.completeIds.join(","), ...common(join(directory, "out"))]);
  const lines = result.stderr.split(/\r?\n/u);
  return {
    status: result.status,
    stderr: result.stderr,
    pid: lines.some((line) => new RegExp(cancellation.progress.pid, "u").test(line)),
    lines: Object.fromEntries(Object.entries(cancellation.expectedProgress).map(([id, expected]) => [id, expected.map((line) => lines.some((candidate) => candidate.startsWith(line)))])),
    listing: listing(join(directory, "out")),
  };
};

const killed = async (directory: string, mode: "sigterm" | "parent") => {
  const manifest = join(directory, "manifest.json");
  writeFileSync(manifest, JSON.stringify(cancellation.manifest));
  const parent = mode === "parent" ? spawn(bun, ["-e", "setTimeout(() => {}, 120000)"], { stdio: "ignore" }) : undefined;
  const child = spawn(bun, [cli, "--manifest", manifest, "--ids", cancellation.slowIds.join(","), ...common(join(directory, "out")), ...(parent ? ["--parent", String(parent.pid!)] : [])]);
  let stderr = "";
  let startedAt = 0;
  child.stderr.on("data", (chunk: Buffer) => {
    stderr += chunk.toString("utf8");
    if (startedAt === 0 && new RegExp(cancellation.progress.cast, "mu").test(stderr)) {
      startedAt = Date.now();
      setTimeout(() => (parent ? parent.kill("SIGKILL") : child.kill("SIGTERM")), 300);
    }
  });
  const code = await new Promise<number | null>((done) => child.on("close", done));
  return { code, stderr, within: Date.now() - startedAt < 30_000, started: startedAt > 0, cancelledLine: new RegExp(cancellation.progress.cancelled, "mu").test(stderr), listing: listing(join(directory, "out")) };
};

const linkedRun = (directory: string) => {
  const manifest = join(directory, "manifest.json");
  writeFileSync(manifest, JSON.stringify(cancellation.manifest));
  const link = join(directory, "link");
  symlinkSync(STAFFAGE_ROOT, link, "junction");
  const linked = join(link, "🔨️modules/📤️export/🎭️cast/🟦️.ts");
  const result = spawnSync(bun, [linked, "--manifest", manifest, "--ids", cancellation.linkedEntry.ids.join(","), ...common(join(directory, "out"))], { encoding: "utf8" });
  return { linked, result, reported: result.stderr.includes(cancellation.linkedEntry.mustReport), written: existsSync(join(directory, "out", cancellation.linkedEntry.mustWrite)) };
};

const PYTHON_TEST = join(STAFFAGE_ROOT, "../⚡️energy/🏗️authoring/🎨️visuals/🧍️staffage/🧪️tests/🐍️.py");
const pythonKillTest = (): { ensureCasts: boolean; keyboardInterrupt: boolean } => {
  const text = readFileSync(PYTHON_TEST, "utf8");
  return { ensureCasts: text.includes("ensure_casts"), keyboardInterrupt: text.includes("KeyboardInterrupt") };
};

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "manifest-schema": {
      subject: async () => {
        const course = JSON.parse(readFileSync(join(STAFFAGE_ROOT, "../⚡️energy/🏗️authoring/🎨️visuals/🧍️staffage/🔣️.json"), "utf8")) as CastManifest;
        const catalog = await loadCatalogFromFiles(join(STAFFAGE_ROOT, "🗂️catalog"), undefined, new Set(Object.values(course.casts).map((entry) => entry.asset)));
        const presets = new Set(((await loadEnvironments(join(STAFFAGE_ROOT, "🗂️catalog")))?.presets ?? []).map((preset) => preset.id));
        for (const [id, entry] of Object.entries(course.casts)) {
          const asset = catalog.assets.find((candidate) => candidate.id === entry.asset);
          assert.ok(asset, `${id}: asset ${entry.asset}`);
          if (entry.pose !== undefined) assert.ok(asset.poses.map((pose) => pose.id).includes(entry.pose), `${id}: pose`);
          if (entry.clip !== undefined) assert.ok(asset.clips.map((clip) => clip.id).includes(entry.clip), `${id}: clip`);
          for (const slug of [entry.environment, ...(entry.timeline ?? []).map((key) => key.environment)]) if (slug !== undefined) assert.ok(presets.has(slug), `${id}: preset ${slug}`);
        }
        for (const { name, cast: bad, issue } of vectors.invalid) assert.ok(castManifestIssues({ version: 1, casts: { bad } }).join("\n").includes(issue), name);
        assert.ok(castManifestIssues({ version: 2, casts: { "Bad Id": vectors.manifest.casts["radiator-rated"] } }).length >= 2);
        return { projection: await manifestRows((manifest) => castManifestIssues(manifest as CastManifest).length === 0) };
      },
      oracle: async () => ({ projection: await manifestRows((manifest) => validate(manifest) as boolean) }),
    },
    "frames-and-index": {
      subject: async () => {
        const rows = await framesAndIndex("string");
        for (const row of rows) {
          assert.equal(row.frames, row.expectedFrames, row.id);
          assert.ok(row.directoryMatches && row.returned && row.tallEnough && row.roundsDurationTimesFps, row.id);
          assert.equal(row.first, "0000.svg");
        }
        return { projection: rows };
      },
      oracle: async () => ({ projection: await framesAndIndex("dom") }),
    },
    thinning: { subject: async () => ({ projection: await thinning() }), oracle: async () => ({ projection: await thinning() }) },
    mirror: {
      subject: async () => {
        const rows = await mirror("string");
        for (const row of rows) assert.ok(Object.values(row).every((value) => value === true || typeof value === "string"), row.mirrored);
        return { projection: rows };
      },
      oracle: async () => ({ projection: await mirror("dom") }),
    },
    viewpoints: {
      subject: async () => {
        const result = await viewpoints();
        assert.ok(result.declared.every((row) => row.ok) && result.differ.every((row) => row.differs) && result.heightEqual && result.planShallow && result.planDeep && result.limbsStretch);
        return { projection: result };
      },
      oracle: async () => ({ projection: await viewpoints() }),
    },
    "timeline-sorted": {
      subject: async () => {
        const rows = await timelineSorted();
        assert.ok(rows.every((row) => row.sameIndex && row.sameFrames));
        return { projection: rows };
      },
      oracle: async () => ({ projection: await timelineSorted() }),
    },
    "theme-ink": {
      subject: async () => {
        const result = await themeInk();
        assert.ok(Object.values(result).every(Boolean));
        return { projection: result };
      },
      oracle: async () => ({ projection: await themeInk() }),
    },
    "flow-view": {
      subject: async () => {
        const result = await flowView("string");
        assert.ok(result.moreMarks && result.everyLayer && result.noRetired && result.maxPaths && result.sameBounds && result.sameParts && result.sameHeight && result.offsetS === 0);
        assert.deepEqual(result.scenario, { kind: "thermal", flow: ["streams", "moisture", "pathlines"] });
        assert.deepEqual(result.plainScenario, { kind: "thermal", flow: [] });
        return { projection: result };
      },
      oracle: async () => ({ projection: await flowView("dom") }),
    },
    "air-developed": {
      subject: async () => {
        const result = await airDeveloped("string");
        assert.equal(result.loopFrames, 10);
        assert.ok(Object.entries(result).every(([key, value]) => key === "loopFrames" || value === true), JSON.stringify(result));
        return { projection: result };
      },
      oracle: async () => ({ projection: await airDeveloped("dom") }),
    },
    "stable-viewbox-figure-only": {
      subject: async () => {
        const rows = await viewBoxes("string");
        assert.ok(rows.every((row) => Object.values(row).every((value) => value === true || typeof value === "string")), JSON.stringify(rows.filter((row) => Object.values(row).includes(false))));
        return { projection: rows };
      },
      oracle: async () => ({ projection: await viewBoxes("dom") }),
    },
    "sound-frames": {
      subject: async () => {
        const result = await soundFrames("string");
        assert.ok(result.thermal.every((row) => row.changes) && result.deterministic && result.kettleFrames && result.noNaN);
        return { projection: result };
      },
      oracle: async () => ({ projection: await soundFrames("dom") }),
    },
    "bad-input": {
      subject: async () => {
        const result = await badInput();
        assert.ok(result.aborted.rejected && result.aborted.nothingWritten && result.refused.every((row) => row.refused && row.nothingWritten) && result.unknown.refused && result.unknown.nothingWritten);
        assert.ok(Object.entries(result.arguments).every(([, value]) => (Array.isArray(value) ? value.every(Boolean) : value === true)));
        return { projection: result };
      },
      oracle: async () => ({ projection: await badInput() }),
    },
    "parent-watch": {
      subject: async () => {
        const result = await watching();
        assert.deepEqual(result, { calledWhileAlive: 0, calledAfterVanish: 1, calledAfterStop: 0, selfAlive: true });
        return { projection: result };
      },
      oracle: async () => ({ projection: await watching() }),
    },
    cancellation: {
      subject: async () => {
        await withScratch(async (directory) => {
          await exportCast(cancellation.manifest, cancellation.completeIds, directory);
          const before = listing(directory);
          const bytes = readFileSync(join(directory, "quick", "🔣️.json"), "utf8");
          const controller = new AbortController();
          const started: string[] = [];
          let frames = 0;
          const rejected = await exportCast(cancellation.manifest, cancellation.slowIds, directory, { signal: controller.signal, started: (id) => started.push(id), progress: () => { if (++frames === cancellation.cancelAfterFrames) controller.abort(); } }).then(() => false, () => true);
          assert.ok(rejected);
          assert.equal(frames, cancellation.cancelAfterFrames);
          assert.deepEqual(started, [cancellation.slowIds[0]]);
          assert.deepEqual(listing(directory), before);
          assert.equal(readFileSync(join(directory, "quick", "🔣️.json"), "utf8"), bytes);
        });
        await withScratch(async (directory) => {
          const controller = new AbortController();
          const rejected = await exportCast(cancellation.manifest, cancellation.completeIds, directory, { signal: controller.signal, progress: (done, total) => { if (done === total) controller.abort(); } }).then(() => false, () => true);
          assert.ok(rejected);
          assert.deepEqual(listing(directory), []);
        });
        requireBun();
        return { projection: await withScratch(async (directory) => { const r = await killed(directory, "sigterm"); assert.equal(r.code, cancellation.cancelledExitCode, r.stderr); assert.ok(r.cancelledLine); assert.deepEqual(r.listing, []); return { exitCode: r.code, cancelledLine: r.cancelledLine, leftover: r.listing }; }) };
      },
      oracle: async () => {
        requireBun();
        return { projection: await withScratch(async (directory) => { const r = await killed(directory, "sigterm"); return { exitCode: r.code, cancelledLine: r.cancelledLine, leftover: r.listing }; }) };
      },
    },
    "hard-killed-parent": {
      subject: async () => {
        requireBun();
        return { projection: await withScratch(async (directory) => { const r = await killed(directory, "parent"); assert.ok(r.started, r.stderr); assert.ok(r.within); assert.equal(r.code, cancellation.cancelledExitCode, r.stderr); assert.ok(r.cancelledLine); assert.deepEqual(r.listing, []); return { exitCode: r.code, cancelledLine: r.cancelledLine, withinThirtySeconds: r.within, leftover: r.listing }; }) };
      },
      oracle: async () => {
        requireBun();
        return { projection: await withScratch(async (directory) => { const r = await killed(directory, "parent"); return { exitCode: r.code, cancelledLine: r.cancelledLine, withinThirtySeconds: r.within, leftover: r.listing }; }) };
      },
    },
    progress: {
      subject: async () => {
        requireBun();
        return { projection: await withScratch(async (directory) => { const r = progressRun(directory); assert.equal(r.status, 0, r.stderr); assert.ok(r.pid); assert.ok(Object.values(r.lines).every((row) => row.every(Boolean))); assert.deepEqual(r.listing, ["quick", join("quick", "0000.svg"), join("quick", "🔣️.json")]); return { status: r.status, pid: r.pid, lines: r.lines, listing: r.listing.map((entry) => entry.replaceAll("\\", "/")) }; }) };
      },
      oracle: async () => {
        requireBun();
        return { projection: await withScratch(async (directory) => { const r = progressRun(directory); return { status: r.status, pid: r.pid, lines: r.lines, listing: r.listing.map((entry) => entry.replaceAll("\\", "/")) }; }) };
      },
    },
    "python-tree-kill": {
      subject: () => {
        const found = pythonKillTest();
        assert.ok(found.ensureCasts && found.keyboardInterrupt);
        return { projection: found };
      },
      oracle: () => ({ projection: pythonKillTest() }),
    },
    "linked-entry": {
      subject: async () => {
        requireBun();
        assert.equal(isEntry(pathToFileURL(cli).href, cli), true);
        assert.equal(isEntry(pathToFileURL(cli).href, undefined), false);
        assert.equal(isEntry(pathToFileURL(cli).href, join(STAFFAGE_ROOT, "not-the-exporter.ts")), false);
        return { projection: await withScratch(async (directory) => { const r = linkedRun(directory); assert.equal(isEntry(pathToFileURL(cli).href, r.linked), true); assert.ok(r.reported, r.result.stderr); assert.equal(r.result.status, 0, r.result.stderr); assert.ok(r.written); return { status: r.result.status, reported: r.reported, written: r.written }; }) };
      },
      oracle: async () => {
        requireBun();
        return { projection: await withScratch(async (directory) => { const r = linkedRun(directory); return { status: r.result.status, reported: r.reported, written: r.written }; }) };
      },
    },
  },
});
