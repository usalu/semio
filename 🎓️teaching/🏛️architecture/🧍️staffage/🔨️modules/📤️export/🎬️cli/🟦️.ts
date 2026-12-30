/** 🎬️ Node command line of the archive exports:
 * Season: `--season-place <station | latitude,longitude,elevation> --season-day <1..365>` or `--season-place site --season-date <YYYY-MM-DD> --season-hour <0..23>` and the other `--season-*` flags of {@link ./🍂️season/🟦️.ts} export plants and houses in season. Use `--season-place site` for a house’s authored site.
 * `repo tools exec bun -- 🟦️.ts --asset slug --style realistic|goofy|aquarell|manga|futuristic|retro --clip slug [--time s]|--pose slug --view dark-line --viewpoint elevation|front|plan|axonometric [--camera isometric|dimetric|<azimuth>,<elevation>] --scale 100 --fps 25 --format svg|pdf|dxf|dwg|png-sequence|mp4|webm --language en|de --out dir`
 * the architectural drawings of a house `--drawing <id>` (one) or `--drawings all` (every drawing of the scale) as svg, pdf, dxf, dwg or, with `--format sheet-svg|sheet-pdf|sheet-dxf|sheet-dwg`, laid out as the drawing set of that scale (needs `--pose`, a line or solid `--view` and `--style realistic`; no `--viewpoint`, `--projection`, `--views`, `--camera`),
 * and the aligned multiview sheet `--format sheet-svg|sheet-pdf|sheet-dxf|sheet-dwg --projection first|third [--views elevation,front,plan,axonometric]` (plan, front elevation and side elevation of one evaluated state, no `--viewpoint`; the optional fourth cell is the axonometric view in the free quadrant).
 * The axonometric viewpoint draws the 3D volume of the asset (see `🎨️depiction/🧊️axonometric`) through `--camera`: `isometric` (default), `dimetric` (ISO 5456-3, 1 : ½ : 1) or `<azimuth>,<elevation>` in degrees; the vertical axis is always true to scale.
 *
 * Every export names its viewpoint (or the sheet projection), representation (`--view`), style (`--style`, required), scale and pose or clip instant; nothing defaults and no file name omits them, so the exports of two viewpoints never overwrite each other.
 * `--time` writes the single instant of a clip instead of its frame schedule.
 *
 * One frame schedule feeds every format. SVG, DXF and DWG write one file per frame, PDF one page per frame. Raster formats render each SVG
 * frame with `rsvg-convert` onto one fixed canvas (all frames aligned on the world origin, so nothing jumps), then pack a PNG ZIP or encode
 * with `ffmpeg`: MP4 is libx264 yuv420p (no alpha, opaque background), WebM is libvpx-vp9 yuva420p (alpha), both at the exact constant fps.
 * The thermal view solves under `--environment <preset>` if given, else the asset's `thermal.referenceEnvironment`, else its `thermal.environment`.
 * Air flow. The thermal view shows the thermodynamic air flow by default everywhere in the product, so every thermal drawing carries its default layers (streams, tracers, moisture, fog; `--flow all` adds the parcel pathlines) unless `--flow none`; `--flow streams,tracers,moisture,fog,pathlines` picks layers. SVG, PDF and the raster formats draw it on paper (see `🎨️depiction/🌊️flow-view`), the sheets draw it in every cell from one developed field at one instant with the legends once, DXF and DWG carry it as model-space geometry in metres on the `FLOW-…` layers (see `🎨️depiction/🌊️flow-view/📐️model`; in a sheet `PLAN-FLOW-…`).
 * The flow is developed for `--flow-develop <s>` (default 14) before the first frame and then advances with the frame times; a looping clip makes field and tracers periodic with its duration, so the loop closes. A pose written as png-sequence, mp4 or webm plays its flow for `--duration <s>` (default 6) at `--fps` (default 25): the figure stands still, the air moves. With an explicit `--duration` the other single-view formats write the same frames (one SVG, DXF or DWG per frame, one PDF page per frame); without it they write the one developed instant.
 * Conditions (thermal view only, each refused by name elsewhere). The environment is `--environment <preset>`, else the asset's reference environment, else its own, and on top of it `--air-temp <°C>`, `--radiant-temp <°C>`, `--sky-temp <°C>`, `--ground-temp <°C>`, `--humidity <%>`, `--wind <m/s>`, `--wind-direction <°, 0 ahead, 90 to the asset's left>`, `--sun <W/m²>`, `--diffuse <0…1>`, `--pressure <Pa>`; they change the thermal solve and the flow alike. The air of the flow: `--turbulence <% of the wind speed>`, `--turbulence-floor <m/s>`, `--turbulence-time <s>`, `--wind-profile uniform|logarithmic` with `--roughness <m>` and `--reference-height <m>`, `--flow-life <s>` (the life of a parcel), `--flow-seed <n>`. The marks: `--flow-spacing <mm>`, `--flow-streak <mm>`, `--flow-period <s>`, `--flow-exposure <s>`, `--flow-trail <s>`, `--flow-stroke <mm>` (paper millimetres at the drawing scale).
 * External programs are reached only through {@link ToolPort}. Progress goes to stderr; SIGINT cancels and kills the running child.
 * <https://gitlab.gnome.org/GNOME/librsvg> · <https://ffmpeg.org/ffmpeg.html> */
import { mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { DEFAULT_FLOW_LAYERS, FLOW_LAYERS, VIEWS, type AxonometricSpec, type DepictionOptions, type DrawingScene, type EvaluationQuery, type FlowConditions, type FlowLayer, type FlowMarkDetail, type JobControl, type Styling, type View } from "../../🔗️contracts/🟦️.ts";
import { LANGUAGES, PLANAR_VIEWPOINTS, STYLE_IDS, VIEWPOINTS, type Asset, type Environment, type Language, type Slug, type StyleId, type Text, type Viewpoint } from "../../../🧬️schema/🟦️.ts";
import { loadCatalogFromFiles, loadEnvironments, loadStyles, readRendition, DEFAULT_CATALOG_ROOT, type LoadedAsset } from "../../🗂️catalog/📥️files/🟦️.ts";
import { resolveThermalEnvironment } from "../../🌡️thermal/🎯️reference/🟦️.ts";
import { StyleError } from "../../🎨️depiction/🎭️style/🚫️error/🟦️.ts";
import { evaluate } from "../../🧮️evaluation/🟦️.ts";
import { axonometricCamera } from "../../🎨️depiction/🔭️views/🟦️.ts";
import { shownFlow, FLOW_DEVELOP_S, defaultDepictionOptions, depict, depictDrawing, developFlow, loadAxonometric, modelDrawing, modelScene, transportOf, type Analysis, type DrawingOptions } from "../../🎨️depiction/🟦️.ts";
import { DEFAULT_TURBULENCE } from "../../💨️transport/🟦️.ts";
import { solveStructure } from "../../🏗️structure/🟦️.ts";
import { solveThermalAt } from "../../🌡️thermal/🟦️.ts";
import { writeSvg } from "../🖼️svg/🟦️.ts";
import { writePdf } from "../📕️pdf/🟦️.ts";
import { writeDxf } from "../📐️dxf/🟦️.ts";
import { configureDwg, DwgUnavailableError, writeDwg } from "../🖊️dwg/🟦️.ts";
import { frameName, frameSchedule, writePngSequenceZip, type FrameSchedule } from "../🎞️frames/🟦️.ts";
import { PROJECTIONS, drawingIdsOf, modelDrawingSheet, modelSheet, resolveDrawingSheet, resolveSheet, withNote, type Projection } from "../📑️sheet/🟦️.ts";
import { ModelRequestError } from "../../🧊️volume/🟦️.ts";
import { writeGlb } from "../🧊️glb/🟦️.ts";
import { writeFbx } from "../🎬️fbx/🟦️.ts";
import { fbxName, glbName, modelName, writeModel, zipName } from "../🗿️model/🟦️.ts";
import { writeModelBundle } from "../🗜️zip/📦️models/🟦️.ts";
import { repoToolPort, type ToolPort } from "../🔌️tools/🟦️.ts";
import { withHouseStyle } from "../../🗂️catalog/🏠️house/🌳️context/🟦️.ts";
import { seasonOf, splitSeasonFlags, type SeasonRequest } from "./🍂️season/🟦️.ts";


//#region 🔖️Options
/** 📄️ The formats. */
export const CLI_FORMATS = ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "sheet-svg", "sheet-pdf", "sheet-dxf", "sheet-dwg", "glb", "fbx", "model", "model-zip"] as const;
/** 🧊️ The formats of the 3D model pipeline: a GLB per static pose holding every authored scale and mode as scenes, an FBX per clip at one scale in one view, the multi-scene neutral JSON model of a pose or clip, and the ZIP bundle of all of them. */
export const MODEL_FORMATS = ["glb", "fbx", "model", "model-zip"] as const;
/** 📤️ One of {@link MODEL_FORMATS}. */
export type ModelFormat = (typeof MODEL_FORMATS)[number];
/** 📦️ Whether a CLI format belongs to the 3D model pipeline. */
export const isModelFormat = (format: CliFormat): format is ModelFormat => (MODEL_FORMATS as readonly string[]).includes(format);
/** 🗂️ One of {@link CLI_FORMATS}. */
export type CliFormat = (typeof CLI_FORMATS)[number];

/** ⚙️ The parsed command line. For the 3D model formats `scale` 0 means every authored scale (a GLB, a model JSON or a ZIP then holds all of them). `flow` is set for every thermal drawing (all layers unless `--flow` says otherwise, empty for `--flow none`) and absent for the other views; `environmentOverrides` are the single values laid over the resolved environment; `durationS` is set where a pose plays its flow as a frame sequence. */
export type CliOptions = { readonly asset: string; readonly style: StyleId; readonly clip?: string; readonly pose?: string; readonly view: View; readonly viewpoint?: Viewpoint; readonly drawing?: Slug; readonly drawings?: "all"; readonly projection?: Projection; readonly axonometric?: AxonometricSpec; readonly sheetAxonometric?: boolean; readonly time?: number; readonly environment?: Slug; readonly scale: number; readonly fps?: number; readonly format: CliFormat; readonly out: string; readonly catalog: string; readonly language: Language; readonly pxPerMm: number; readonly background: string; readonly spanK?: number; readonly flow?: readonly FlowLayer[]; readonly environmentOverrides?: Partial<Environment>; readonly flowConditions?: FlowConditions; readonly flowDetail?: FlowMarkDetail; readonly flowDevelopS?: number; readonly durationS?: number; readonly season?: SeasonRequest };

const SYNTAX = "--asset <slug> --style <realistic|goofy|aquarell|manga|futuristic|retro> (--clip <slug> | --pose <slug>) --view <view> --scale <denominator> [--fps <n>] --format <svg|pdf|dxf|dwg|png-sequence|mp4|webm|sheet-svg|sheet-pdf|sheet-dxf|sheet-dwg|glb|fbx|model|model-zip> --out <dir> --language <en|de> (--viewpoint elevation|front|plan|axonometric [--camera isometric|dimetric|<azimuth>,<elevation>] | --projection first|third [--views elevation,front,plan,axonometric] | --drawing <id> | --drawings all) [--time <s>] [--environment <preset>] [--air-temp <°C>] [--radiant-temp <°C>] [--sky-temp <°C>] [--ground-temp <°C>] [--humidity <%>] [--wind <m/s>] [--wind-direction <°>] [--sun <W/m²>] [--diffuse <0..1>] [--pressure <Pa>] [--flow all|none|streams,tracers,moisture,fog,pathlines] [--flow-develop <s>] [--duration <s>] [--turbulence <%>] [--turbulence-floor <m/s>] [--turbulence-time <s>] [--wind-profile uniform|logarithmic] [--roughness <m>] [--reference-height <m>] [--flow-life <s>] [--flow-seed <n>] [--flow-spacing <mm>] [--flow-streak <mm>] [--flow-period <s>] [--flow-exposure <s>] [--flow-trail <s>] [--flow-stroke <mm>] [--season-place <station|site|latitude,longitude,elevation>] [--season-day <1..365> | --season-date <YYYY-MM-DD> [--season-hour <0..23>]] [--season-rain <share>] [--season-rain-mm <mm>] [--catalog <dir>] [--px-per-mm <n>] [--background #rrggbb]";
const USAGE: Text = { en: `usage: ${SYNTAX}`, de: `Aufruf: ${SYNTAX}` };

const SYNTAX_MODEL = "--asset <slug> --style <realistic|goofy|aquarell|manga|futuristic|retro> --language <en|de> --out <dir> --format glb --pose <slug> [--scale <denominator>] | --format fbx --clip <slug> --scale <denominator> [--view <view>] | --format model (--pose <slug> | --clip <slug>) [--scale <denominator>] | --format model-zip [--scale <denominator>], each with [--environment <preset>] [--span-k <kelvin>] [--catalog <dir>]; without --scale a GLB, a model and a ZIP hold every authored scale and mode, with --scale only that scale";
const USAGE_MODEL: Text = { en: `3D models: ${SYNTAX_MODEL}`, de: `3D-Modelle: ${SYNTAX_MODEL}` };

/** 🚫️ Thrown for a malformed command line: the message carries English then German, `reason` both. */
export class CliUsageError extends Error {
  readonly reason: Text;
  constructor(reason: Text) {
    super(`${reason.en}\n${reason.de}`);
    this.reason = reason;
    this.name = "CliUsageError";
  }
}

const refuse = (en: string, de: string, usage: Text = USAGE): CliUsageError => new CliUsageError({ en: `${en}\n${usage.en}`, de: `${de}\n${usage.de}` });

/** 🔧️ Parses `--key value` arguments; every refusal names the offending flag. */
export function parseArguments(argv: readonly string[]): CliOptions {
  const { rest, season } = splitSeasonFlags(argv);
  return { ...parseCommand(rest), ...(season === undefined ? {} : { season }) };
}

/** 🔧️ The command without its season flags. */
function parseCommand(argv: readonly string[]): CliOptions {
  const values = new Map<string, string>();
  for (let index = 0; index < argv.length; index += 2) {
    const key = argv[index];
    const value = argv[index + 1];
    if (!key?.startsWith("--") || value === undefined) throw refuse(`bad argument ${key ?? ""}`, `ungültiges Argument ${key ?? ""}`);
    values.set(key.slice(2), value);
  }
  const need = (key: string): string => values.get(key) ?? (() => { throw refuse(`missing --${key}`, `--${key} fehlt`); })();
  const oneOf = <T extends string>(key: string, allowed: readonly T[]): T => { const value = need(key); if (!(allowed as readonly string[]).includes(value)) throw refuse(`--${key} must be one of ${allowed.join(", ")}, got ${value}`, `--${key} muss eines von ${allowed.join(", ")} sein, erhalten ${value}`); return value as T; };
  const positive = (key: string, fallback?: number): number => { const raw = values.get(key); const value = raw === undefined ? fallback : Number(raw); if (value === undefined || !(value > 0) || !Number.isFinite(value)) throw refuse(`--${key} must be a positive number`, `--${key} muss eine positive Zahl sein`); return value; };
  const nonNegative = (key: string): number => { const value = Number(need(key)); if (!(value >= 0) || !Number.isFinite(value)) throw refuse(`--${key} must be a number of seconds >= 0`, `--${key} muss eine Zahl von Sekunden >= 0 sein`); return value; };
  const clip = values.get("clip");
  const pose = values.get("pose");
  const asked = values.get("format");
  if (asked !== undefined && (MODEL_FORMATS as readonly string[]).includes(asked)) {
    const format = asked as ModelFormat;
    const drawn = [...values.keys()].find((key) => DRAWING_FLAGS.has(key));
    if (drawn !== undefined) throw refuse(`--${drawn} applies to the thermal view of the drawing formats (svg, pdf, dxf, dwg, png-sequence, mp4, webm and the sheets), not to ${format}`, `--${drawn} gilt für die thermische Ansicht der Zeichnungsformate (svg, pdf, dxf, dwg, png-sequence, mp4, webm und die Blätter), nicht für ${format}`, USAGE_MODEL);
    if (values.has("viewpoint") || values.has("projection")) throw new ModelRequestError("model-no-viewpoint");
    if (values.has("time") || values.has("fps")) throw new ModelRequestError("model-no-time");
    if (format === "glb" && (pose === undefined || clip !== undefined)) throw new ModelRequestError("glb-needs-pose");
    if (format === "fbx" && (clip === undefined || pose !== undefined)) throw new ModelRequestError("fbx-needs-clip");
    if (format === "model" && (clip === undefined) === (pose === undefined)) throw new ModelRequestError("model-needs-one");
    if (format === "model-zip" && (clip !== undefined || pose !== undefined)) throw new ModelRequestError("bundle-takes-neither");
    if (format !== "fbx" && values.has("view")) throw new ModelRequestError("model-all-views");
    if (format === "fbx" && !values.has("scale")) throw refuse("missing --scale: an FBX is one scale", "--scale fehlt: eine FBX hat einen Massstab", USAGE_MODEL);
    if (format === "fbx" && values.has("environment") && values.get("view") !== "thermal") throw new ModelRequestError("model-environment-view");
    const modelStyle = oneOf("style", STYLE_IDS);
    const modelView = values.has("view") ? oneOf("view", VIEWS) : "light-solid";
    if (modelStyle !== "realistic" && format === "fbx" && (modelView === "thermal" || modelView === "forces" || modelView === "moments")) throw new CliUsageError(new StyleError("style-analytic-view", modelStyle, modelView).reason);
    return { asset: need("asset"), style: modelStyle, ...(clip === undefined ? {} : { clip }), ...(pose === undefined ? {} : { pose }), view: modelView, ...(values.has("environment") ? { environment: values.get("environment")! as Slug } : {}), ...(values.has("span-k") ? { spanK: positive("span-k") } : {}), scale: values.has("scale") ? positive("scale") : 0, format, out: resolve(need("out")), catalog: resolve(values.get("catalog") ?? DEFAULT_CATALOG_ROOT), language: oneOf("language", LANGUAGES), pxPerMm: positive("px-per-mm", 8), background: values.get("background") ?? "#ffffff" };
  }
  if (values.has("span-k")) throw refuse("--span-k applies to the 3D model formats only", "--span-k gilt nur für die 3D-Modellformate", USAGE_MODEL);
  if (values.has("drawing") || values.has("drawings")) return parseDrawings(values, need, oneOf, positive);
  if ((clip === undefined) === (pose === undefined)) throw refuse("give exactly one of --clip and --pose", "genau eines von --clip und --pose angeben");
  if (values.has("environment") && values.get("view") !== "thermal") throw refuse("--environment applies to --view thermal only", "--environment gilt nur für --view thermal");
  const fps = values.get("fps");
  const format = oneOf("format", CLI_FORMATS);
  const thermal = values.get("view") === "thermal";
  if (values.has("flow") && !thermal) throw refuse("--flow draws the air flow of --view thermal only", "--flow zeichnet die Luftströmung nur für --view thermal");
  const flow = thermal ? (values.has("flow") ? parseFlow(need("flow")) : DEFAULT_FLOW_LAYERS) : undefined;
  const bounded = (spec: NumberFlag): number => { const value = Number(need(spec.flag)); if (!Number.isFinite(value) || value < spec.min || value > spec.max || (spec.whole === true && !Number.isInteger(value))) throw refuse(`--${spec.flag} must be a ${spec.whole === true ? "whole " : ""}number from ${spec.min} to ${spec.max} ${spec.unit}, got ${values.get(spec.flag)}`, `--${spec.flag} muss eine ${spec.whole === true ? "ganze " : ""}Zahl von ${spec.min} bis ${spec.max} ${spec.unit} sein, erhalten ${values.get(spec.flag)}`); return value * (spec.factor ?? 1); };
  const given = <T extends NumberFlag>(specs: readonly T[]): readonly T[] => specs.filter((spec) => values.has(spec.flag));
  const strayEnvironment = thermal ? undefined : ENVIRONMENT_FLAGS.find((spec) => values.has(spec.flag));
  if (strayEnvironment !== undefined) throw refuse(`--${strayEnvironment.flag} sets the environment of --view thermal only`, `--${strayEnvironment.flag} setzt die Umgebung nur für --view thermal`);
  const flowing = flow !== undefined && flow.length > 0;
  const strayFlow = flowing ? undefined : [...FLOW_FLAGS].find((key) => values.has(key));
  if (strayFlow !== undefined) throw thermal ? refuse(`--${strayFlow} shapes the air flow, which --flow none leaves out`, `--${strayFlow} formt die Luftströmung, die --flow none weglässt`) : refuse(`--${strayFlow} shapes the air flow, which only --view thermal draws`, `--${strayFlow} formt die Luftströmung, die nur --view thermal zeichnet`);
  const environmentOverrides = Object.fromEntries(given(ENVIRONMENT_FLAGS).map((spec) => [spec.field, bounded(spec)])) as Partial<Environment>;
  const profile = values.has("wind-profile") ? oneOf("wind-profile", WIND_PROFILES) : "uniform";
  const strayProfile = profile === "logarithmic" ? undefined : BOUNDARY_FLAGS.find((spec) => values.has(spec.flag));
  if (strayProfile !== undefined) throw refuse(`--${strayProfile.flag} describes the logarithmic wind profile: add --wind-profile logarithmic`, `--${strayProfile.flag} beschreibt das logarithmische Windprofil: --wind-profile logarithmic ergänzen`);
  const turbulence = Object.fromEntries(given(TURBULENCE_FLAGS).map((spec) => [spec.field, bounded(spec)]));
  const boundary = Object.fromEntries(given(BOUNDARY_FLAGS).map((spec) => [spec.field, bounded(spec)]));
  const flowConditions: FlowConditions = { ...(Object.keys(turbulence).length === 0 ? {} : { turbulence: { ...DEFAULT_TURBULENCE, ...turbulence } }), ...(profile === "logarithmic" ? { boundaryLayer: { ...DEFAULT_BOUNDARY_LAYER, ...boundary } } : {}), ...Object.fromEntries(given(SOLVER_FLAGS).map((spec) => [spec.field, bounded(spec)])) };
  const flowDetail = Object.fromEntries(given(MARK_FLAGS).map((spec) => [spec.field, bounded(spec)])) as FlowMarkDetail;
  const sequence = format === "png-sequence" || format === "mp4" || format === "webm";
  const playable = pose !== undefined && flowing && !format.startsWith("sheet-");
  if (values.has("duration") && !playable) throw refuse("--duration is how long a pose plays its air flow, frame by frame (--pose, --view thermal, not --flow none, not a sheet); a clip has its own duration", "--duration ist die Dauer, die eine Pose ihre Luftströmung Bild für Bild abspielt (--pose, --view thermal, nicht --flow none, kein Blatt); ein Clip hat seine eigene Dauer");
  const durationS = playable ? (values.has("duration") ? bounded(DURATION_FLAG) : sequence ? CLI_POSE_PLAY_S : undefined) : undefined;
  const sheet = format.startsWith("sheet-");
  if (sheet && values.has("viewpoint")) throw refuse(`--viewpoint does not apply to ${format}, a sheet draws all three views`, `--viewpoint gilt nicht für ${format}, ein Blatt zeigt alle drei Ansichten`);
  if (!sheet && values.has("projection")) throw refuse("--projection applies to the sheet formats only", "--projection gilt nur für die Blattformate");
  if (!sheet && values.has("views")) throw refuse("--views applies to the sheet formats only", "--views gilt nur für die Blattformate");
  const sheetAxonometric = sheet && values.has("views") ? parseSheetViews(need("views")) : false;
  const drawsAxonometric = sheet ? sheetAxonometric : values.get("viewpoint") === "axonometric";
  if (values.has("camera") && !drawsAxonometric) throw refuse("--camera applies to the axonometric view only: --viewpoint axonometric, or a sheet with --views elevation,front,plan,axonometric", "--camera gilt nur für die axonometrische Ansicht: --viewpoint axonometric oder ein Blatt mit --views elevation,front,plan,axonometric");
  if (values.has("time") && clip === undefined) throw refuse("--time needs --clip", "--time braucht --clip");
  if (values.has("time") && (fps !== undefined || !["svg", "pdf", "dxf", "dwg", "sheet-svg", "sheet-pdf", "sheet-dxf", "sheet-dwg"].includes(format))) throw refuse("--time writes one instant as a still format and excludes --fps", "--time schreibt einen Zeitpunkt als Standbildformat und schliesst --fps aus");
  const style = oneOf("style", STYLE_IDS);
  const shown = oneOf("view", VIEWS);
  if (style !== "realistic") {
    if (shown === "thermal" || shown === "forces" || shown === "moments") throw new CliUsageError(new StyleError("style-analytic-view", style, shown).reason);
  }
  return { asset: need("asset"), style, ...(clip === undefined ? {} : { clip }), ...(pose === undefined ? {} : { pose }), view: oneOf("view", VIEWS), ...(values.has("environment") ? { environment: values.get("environment")! as Slug } : {}), ...(sheet ? { projection: oneOf("projection", PROJECTIONS), ...(sheetAxonometric ? { sheetAxonometric: true } : {}) } : { viewpoint: oneOf("viewpoint", VIEWPOINTS) }), ...(values.has("camera") ? { axonometric: parseCamera(need("camera")) } : {}), ...(values.has("time") ? { time: nonNegative("time") } : {}), scale: positive("scale"), ...(fps === undefined ? {} : { fps: positive("fps") }), format, out: resolve(need("out")), catalog: resolve(values.get("catalog") ?? DEFAULT_CATALOG_ROOT), language: oneOf("language", LANGUAGES), pxPerMm: positive("px-per-mm", 8), background: values.get("background") ?? "#ffffff", ...(flow === undefined ? {} : { flow }), ...(Object.keys(environmentOverrides).length === 0 ? {} : { environmentOverrides }), ...(Object.keys(flowConditions).length === 0 ? {} : { flowConditions }), ...(Object.keys(flowDetail).length === 0 ? {} : { flowDetail }), ...(values.has("flow-develop") ? { flowDevelopS: bounded(DEVELOP_FLAG) } : {}), ...(durationS === undefined ? {} : { durationS }) };
}

/** ⏳️ Seconds of history the air flow of an exported drawing has before its first frame unless `--flow-develop` says otherwise. */
export const CLI_FLOW_DEVELOP_S = FLOW_DEVELOP_S;

/** ▶️ Seconds a pose plays its air flow as a frame sequence or video unless `--duration` says otherwise, and the frames per second of such a sequence without `--fps`. */
export const CLI_POSE_PLAY_S = 6;
export const CLI_POSE_PLAY_FPS = 25;

/** 🌬️ The wind profiles of `--wind-profile` and the logarithmic boundary layer where `--roughness` and `--reference-height` are not given: open grass (roughness length 0.03 m) with the wind speed of the environment measured at 10 m. */
export const WIND_PROFILES = ["uniform", "logarithmic"] as const;
export const DEFAULT_BOUNDARY_LAYER = { z0M: 0.03, referenceHeightM: 10 } as const;

type NumberFlag = { readonly flag: string; readonly field: string; readonly min: number; readonly max: number; readonly unit: string; readonly factor?: number; readonly whole?: boolean };

/** 🌤️ The flags that set single values of the environment on top of the resolved one, with their admitted range in the unit of the flag (`factor` turns it into the unit of the field). */
export const ENVIRONMENT_FLAGS = [
  { flag: "air-temp", field: "airTempC", min: -90, max: 120, unit: "°C" },
  { flag: "radiant-temp", field: "meanRadiantTempC", min: -90, max: 300, unit: "°C" },
  { flag: "sky-temp", field: "skyTempC", min: -120, max: 60, unit: "°C" },
  { flag: "ground-temp", field: "groundTempC", min: -90, max: 120, unit: "°C" },
  { flag: "humidity", field: "relativeHumidity", min: 0, max: 100, unit: "%", factor: 0.01 },
  { flag: "wind", field: "windMS", min: 0, max: 60, unit: "m/s" },
  { flag: "wind-direction", field: "windDirectionDeg", min: -360, max: 360, unit: "°" },
  { flag: "sun", field: "solarWM2", min: 0, max: 1400, unit: "W/m²" },
  { flag: "diffuse", field: "diffuseFraction", min: 0, max: 1, unit: "" },
  { flag: "pressure", field: "pressurePa", min: 30000, max: 110000, unit: "Pa" },
] as const satisfies readonly (NumberFlag & { readonly field: keyof Environment })[];

const TURBULENCE_FLAGS = [
  { flag: "turbulence", field: "intensity", min: 0, max: 100, unit: "%", factor: 0.01 },
  { flag: "turbulence-floor", field: "floorMS", min: 0, max: 1, unit: "m/s" },
  { flag: "turbulence-time", field: "lagrangianTimeS", min: 0.1, max: 30, unit: "s" },
] as const satisfies readonly NumberFlag[];
const BOUNDARY_FLAGS = [
  { flag: "roughness", field: "z0M", min: 0.001, max: 1, unit: "m" },
  { flag: "reference-height", field: "referenceHeightM", min: 2, max: 100, unit: "m" },
] as const satisfies readonly NumberFlag[];
const SOLVER_FLAGS = [
  { flag: "flow-life", field: "maxAgeS", min: 2, max: 60, unit: "s" },
  { flag: "flow-seed", field: "seed", min: 1, max: 9999, unit: "", whole: true },
] as const satisfies readonly NumberFlag[];
const MARK_FLAGS = [
  { flag: "flow-spacing", field: "spacingMm", min: 0.5, max: 20, unit: "mm" },
  { flag: "flow-streak", field: "minStreakMm", min: 0, max: 10, unit: "mm" },
  { flag: "flow-period", field: "periodS", min: 0.2, max: 10, unit: "s" },
  { flag: "flow-exposure", field: "exposureS", min: 0.05, max: 5, unit: "s" },
  { flag: "flow-trail", field: "trailS", min: 0.1, max: 60, unit: "s" },
  { flag: "flow-stroke", field: "strokeMm", min: 0.05, max: 2, unit: "mm" },
] as const satisfies readonly (NumberFlag & { readonly field: keyof FlowMarkDetail })[];
const DEVELOP_FLAG = { flag: "flow-develop", field: "flowDevelopS", min: 0, max: 120, unit: "s" } as const satisfies NumberFlag;
const DURATION_FLAG = { flag: "duration", field: "durationS", min: 0.1, max: 120, unit: "s" } as const satisfies NumberFlag;

/** 🌊️ The flags that shape the air flow (conditions, marks, development): refused by name where no flow is drawn. */
export const FLOW_FLAGS: ReadonlySet<string> = new Set<string>([...[...TURBULENCE_FLAGS, ...BOUNDARY_FLAGS, ...SOLVER_FLAGS, ...MARK_FLAGS, DEVELOP_FLAG].map((spec) => spec.flag), "wind-profile"]);

/** 🖍️ Every flag that belongs to the thermal drawings alone: refused by name for the 3D model formats. */
export const DRAWING_FLAGS: ReadonlySet<string> = new Set([...FLOW_FLAGS, "flow", "duration", ...ENVIRONMENT_FLAGS.map((spec) => spec.flag)]);

function parseFlow(value: string): readonly FlowLayer[] {
  if (value === "all") return FLOW_LAYERS;
  if (value === "none") return [];
  const layers = value.split(",");
  const unknown = layers.find((layer) => !(FLOW_LAYERS as readonly string[]).includes(layer));
  if (unknown !== undefined || layers.length === 0) throw refuse(`--flow is all, none or a comma list of ${FLOW_LAYERS.join(", ")}, got "${value}"`, `--flow ist all, none oder eine Kommaliste aus ${FLOW_LAYERS.join(", ")}, nicht "${value}"`);
  return FLOW_LAYERS.filter((layer) => layers.includes(layer));
}

/** 🦄 The camera of `--camera`: `isometric`, `dimetric` or `<azimuth>,<elevation>` in degrees (azimuth −180…180 from ahead towards the asset's right, elevation 0…75). */
export function parseCamera(text: string): AxonometricSpec {
  if (text === "isometric" || text === "dimetric") return { kind: text };
  const [azimuth, elevation, ...rest] = text.split(",");
  const azimuthDeg = Number(azimuth);
  const elevationDeg = Number(elevation);
  if (azimuth === undefined || elevation === undefined || rest.length > 0 || azimuth.trim() === "" || elevation.trim() === "" || !Number.isFinite(azimuthDeg) || !Number.isFinite(elevationDeg)) throw refuse(`--camera must be isometric, dimetric or <azimuth>,<elevation> in degrees, got ${text}`, `--camera muss isometric, dimetric oder <Azimut>,<Elevation> in Grad sein, erhalten ${text}`);
  axonometricCamera({ kind: "free", azimuthDeg, elevationDeg });
  return { kind: "free", azimuthDeg, elevationDeg };
}

/** 🏛️ The formats an architectural drawing is written in: one file per drawing, or the whole set on one sheet. */
export const DRAWING_FORMATS = ["svg", "pdf", "dxf", "dwg", "sheet-svg", "sheet-pdf", "sheet-dxf", "sheet-dwg"] as const;

function parseDrawings(values: ReadonlyMap<string, string>, need: (key: string) => string, oneOf: <T extends string>(key: string, allowed: readonly T[]) => T, positive: (key: string, fallback?: number) => number): CliOptions {
  const drawing = values.get("drawing");
  const drawings = values.get("drawings");
  if (drawing !== undefined && drawings !== undefined) throw refuse("give --drawing <id> or --drawings all, not both", "--drawing <id> oder --drawings all angeben, nicht beides");
  if (drawings !== undefined && drawings !== "all") throw refuse(`--drawings must be all, got ${drawings}`, `--drawings muss all sein, erhalten ${drawings}`);
  for (const stray of ["viewpoint", "projection", "views", "camera", "clip", "time", "fps", "duration", "flow", "environment"]) if (values.has(stray)) throw refuse(`--${stray} does not apply to the architectural drawings: they are views of a pose at rest`, `--${stray} gilt nicht für die Architekturzeichnungen: sie zeigen eine Pose in Ruhe`);
  if (!values.has("pose")) throw refuse("the architectural drawings need --pose", "die Architekturzeichnungen brauchen --pose");
  const format = oneOf("format", DRAWING_FORMATS);
  const view = oneOf("view", VIEWS);
  if (view === "thermal" || view === "forces" || view === "moments") throw refuse(`the architectural drawings are drawn in the line and solid views, not in ${view}`, `die Architekturzeichnungen werden in den Strich- und Vollton-Ansichten gezeichnet, nicht in ${view}`);
  const style = oneOf("style", STYLE_IDS);
  if (style !== "realistic") throw refuse("the architectural drawings are realistic only", "die Architekturzeichnungen gibt es nur realistisch");
  return { asset: need("asset"), style, pose: need("pose"), view, ...(drawing === undefined ? { drawings: "all" as const } : { drawing }), scale: positive("scale"), format, out: resolve(need("out")), catalog: resolve(values.get("catalog") ?? DEFAULT_CATALOG_ROOT), language: oneOf("language", LANGUAGES), pxPerMm: positive("px-per-mm", 8), background: values.get("background") ?? "#ffffff" };
}

/** 🏷️ The file-name part of a camera, so two cameras never write the same file: empty for the default isometric one, `-dimetric`, or `-az<azimuth>-el<elevation>`. */
export function cameraTag(spec: AxonometricSpec | undefined): string {
  if (spec === undefined || spec.kind === "isometric") return "";
  return spec.kind === "dimetric" ? "-dimetric" : `-az${spec.azimuthDeg}-el${spec.elevationDeg}`;
}

/** 📑️ The cells of `--views`: the three planar views with or without the axonometric one (in any order, each once); returns whether the axonometric cell is asked for. */
export function parseSheetViews(text: string): boolean {
  const names = text.split(",");
  const allowed: readonly string[] = VIEWPOINTS;
  if (names.some((name) => !allowed.includes(name)) || new Set(names).size !== names.length || !PLANAR_VIEWPOINTS.every((viewpoint) => names.includes(viewpoint))) throw refuse(`--views must name elevation, front and plan, and may add axonometric, got ${text}`, `--views muss elevation, front und plan nennen und darf axonometric ergänzen, erhalten ${text}`);
  return names.includes("axonometric");
}
//#endregion 🔖️Options

//#region 🔖️Pipeline
const KEPT_ASSETS = 2;
const kept = new Map<string, Promise<LoadedAsset | undefined>>();

/** 🧪️ One asset of a catalog folder, read alone (the other documents of the folder, up to 23 MB each, are never parsed) and kept for the next few commands of the process, so a run of many commands on one figure reads it once and the process holds at most {@link KEPT_ASSETS} figures; a failed or cancelled read is forgotten. */
function assetOf(root: string, id: string, signal: AbortSignal | undefined): Promise<LoadedAsset | undefined> {
  const key = `${root}\0${id}`;
  let known = kept.get(key);
  if (known === undefined) {
    known = loadCatalogFromFiles(root, signal, new Set([id])).then((catalog) => catalog.loaded.find((candidate) => candidate.asset.id === id));
    known.catch(() => kept.delete(key));
  } else kept.delete(key);
  kept.set(key, known);
  for (const [oldest] of kept) {
    if (kept.size <= KEPT_ASSETS) break;
    kept.delete(oldest);
  }
  return known;
}

const PROGRESS = { en: "Exporting", de: "Exportiere" } as const;
const even = (value: number): number => Math.ceil(value / 2) * 2;

/** 🗓️ The queries of the command: one per scheduled time (a pose is one frame at t = 0; a pose that plays its air flow, `durationS`, is its schedule of flow times on one standing figure), with the schedule that times them. */
export function frameQueries(asset: Asset, options: CliOptions): { readonly schedule: FrameSchedule; readonly queries: readonly EvaluationQuery[] } {
  if (options.pose !== undefined && options.durationS !== undefined) {
    const schedule = frameSchedule({ durationS: options.durationS, loop: false }, options.fps ?? CLI_POSE_PLAY_FPS);
    return { schedule, queries: schedule.times.map((timeS) => ({ kind: "pose", pose: options.pose!, timeS }) as const) };
  }
  if (options.pose !== undefined) {
    const schedule: FrameSchedule = { fps: options.fps ?? 1, durationS: 0, loop: false, count: 1, times: [0] };
    return { schedule, queries: [{ kind: "pose", pose: options.pose }] };
  }
  const clip = asset.clips.find((candidate) => candidate.id === options.clip);
  if (!clip) throw new Error(`asset ${asset.id} has no clip ${options.clip}; clips: ${asset.clips.map((candidate) => candidate.id).join(", ")}`);
  const schedule = options.time === undefined ? frameSchedule(clip, options.fps ?? clip.fps) : ({ fps: 1, durationS: clip.durationS, loop: clip.loop, count: 1, times: [options.time] } satisfies FrameSchedule);
  return { schedule, queries: schedule.times.map((timeS) => ({ kind: "clip", clip: clip.id, timeS }) as const) };
}

/** 🎯️ What the command draws: one viewpoint, or the sheet of all three in a projection (with the axonometric cell when asked); exactly one is set by {@link parseArguments}. */
export function targetOf(options: CliOptions): { readonly kind: "view"; readonly viewpoint: Viewpoint } | { readonly kind: "sheet"; readonly projection: Projection; readonly axonometric: boolean } {
  if (options.projection !== undefined) return { kind: "sheet", projection: options.projection, axonometric: options.sheetAxonometric === true };
  if (options.viewpoint !== undefined) return { kind: "view", viewpoint: options.viewpoint };
  throw new Error("name --viewpoint or --projection");
}

type Canvas = { readonly widthPx: number; readonly heightPx: number; readonly offsets: readonly { readonly left: number; readonly top: number }[] };

/** 🧱️ One fixed pixel canvas for all scenes, aligned on the world origin of each scene. */
export function fixedCanvas(scenes: readonly DrawingScene[], pxPerMm: number): Canvas {
  const left = Math.max(...scenes.map((scene) => scene.metadata.origin.xMm));
  const top = Math.max(...scenes.map((scene) => scene.metadata.origin.yMm));
  const right = Math.max(...scenes.map((scene) => scene.widthMm - scene.metadata.origin.xMm));
  const bottom = Math.max(...scenes.map((scene) => scene.heightMm - scene.metadata.origin.yMm));
  return { widthPx: even((left + right) * pxPerMm), heightPx: even((top + bottom) * pxPerMm), offsets: scenes.map((scene) => ({ left: Math.round((left - scene.metadata.origin.xMm) * pxPerMm), top: Math.round((top - scene.metadata.origin.yMm) * pxPerMm) })) };
}

async function rasterise(tools: ToolPort, scenes: readonly DrawingScene[], directory: string, options: CliOptions, opaque: boolean, control: JobControl): Promise<Canvas> {
  const canvas = fixedCanvas(scenes, options.pxPerMm);
  await mkdir(directory, { recursive: true });
  for (const [index, scene] of scenes.entries()) {
    control.signal?.throwIfAborted();
    const svg = join(directory, frameName(index).replace(".png", ".svg"));
    await writeFile(svg, writeSvg(scene));
    const offset = canvas.offsets[index]!;
    await tools.run("rsvg-convert", ["-d", String(25.4 * options.pxPerMm), "-p", String(25.4 * options.pxPerMm), "--page-width", String(canvas.widthPx), "--page-height", String(canvas.heightPx), "--left", String(offset.left), "--top", String(offset.top), ...(opaque ? ["-b", options.background] : []), "-o", join(directory, frameName(index)), svg], control.signal);
    await rm(svg);
    control.progress?.(index + 1, scenes.length, { en: "Rasterising frames", de: "Bilder werden gerastert" });
  }
  return canvas;
}

/** 🌟️ Runs one 3D model command: a GLB of a static pose, an FBX of a clip at one scale, the neutral multi-scene JSON of a pose or clip, or the ZIP of all of them (`scale` 0: every authored scale); the thermal variant solves under `--environment`, else the asset's reference environment, else its own, with `--span-k` as the thermal span. Returns the files written. */
export async function runModelExport(options: CliOptions, format: ModelFormat, asset: Asset, styling: Styling | undefined, control: JobControl = {}, seasonTag = ""): Promise<readonly string[]> {
  const presets = new Map(((await loadEnvironments(options.catalog, control.signal))?.presets ?? []).map((preset) => [preset.id, preset]));
  const environment = resolveThermalEnvironment(asset, presets, options.environment);
  const shared = { style: options.style, ...(styling === undefined ? {} : { styling }), ...(environment === undefined ? {} : { environment }), ...(options.spanK === undefined ? {} : { thermalSpanK: options.spanK }) };
  await mkdir(options.out, { recursive: true });
  const scales = options.scale > 0 ? { scales: [options.scale] } : {};
  const [name, bytes] = await (async (): Promise<readonly [string, string | Uint8Array]> => {
    switch (format) {
      case "glb":
        return [glbName(options.asset, options.pose!, options.style), await writeGlb(asset, { ...shared, ...scales, pose: options.pose! }, control)];
      case "fbx":
        return [fbxName(options.asset, options.clip!, options.scale, options.view, options.style), await writeFbx(asset, { ...shared, scale: options.scale, clip: options.clip!, view: options.view }, control)];
      case "model":
        return [modelName(options.asset, options.clip === undefined ? "pose" : "clip", options.clip ?? options.pose!, options.style), await writeModel(asset, { ...shared, ...scales, ...(options.clip === undefined ? { pose: options.pose! } : { clip: options.clip }) }, control)];
      case "model-zip":
        return [zipName(options.asset, options.style), await writeModelBundle(asset, { ...shared, ...scales }, control)];
    }
  })();
  const path = join(options.out, seasonTag === "" ? name : name.replace(/(?:\.(?:pose|clip))?\.[a-z0-9]+$/u, (extension) => `${seasonTag}${extension}`));
  await writeFile(path, bytes);
  control.progress?.(1, 1, PROGRESS);
  return [path];
}

/** 🧍️ The figure of one query: its evaluated state and the analysis its view reads (thermal under the environment of the drawing, structure for forces and moments). A pose that plays its flow keeps this one figure for every frame. */
function figureOf(asset: Asset, query: EvaluationQuery, selector: DepictionOptions["representation"], view: View, drawing: Pick<DepictionOptions, "environment" | "environmentTimeline">, styling: Styling | undefined): { readonly state: ReturnType<typeof evaluate>; readonly analysis: Analysis } {
  const state = evaluate(asset, query, selector, styling);
  return { state, analysis: view === "thermal" ? { thermal: solveThermalAt(state.asset, state.query, drawing.environmentTimeline ?? drawing.environment) } : view === "forces" || view === "moments" ? { structure: solveStructure(state) } : {} };
}

/** 🎭️ The style registry entry and the rendition of the asset for a non-realistic `--style`; throws {@link StyleError} `style-unavailable` where the catalog has no such rendition. */
export async function stylingOf(options: Pick<CliOptions, "catalog" | "style">, loaded: LoadedAsset, signal?: AbortSignal): Promise<Styling> {
  const entry = (await loadStyles(options.catalog, signal)).find((candidate) => candidate.style.id === options.style)?.style;
  const document = await readRendition(loaded.categoryFolder, loaded.folder, options.style, options.catalog, signal);
  if (entry === undefined || entry.rendition !== "file" || document === null) throw new StyleError("style-unavailable", options.style, `"${loaded.asset.id}"`);
  return { style: entry, rendition: document.rendition };
}

/** 🎛️ What a command solves and draws with: its asset (with its {@link Styling} unless realistic) and the depiction options every frame shares — the defaults of the view at the scale, the environment (`--environment`, else the asset's reference environment, else its own, with the single values of the environment flags laid over it) and, for a thermal drawing with flow layers, those layers with their development time, conditions and mark detail. */
export async function drawingOf(options: CliOptions, signal?: AbortSignal) {
  const loaded = await assetOf(options.catalog, options.asset, signal);
  if (!loaded) throw new Error(`asset ${options.asset} is not in the catalog ${options.catalog}`);
  const authored = options.style === "realistic" ? undefined : await stylingOf(options, loaded, signal);
  const seasoned = options.season === undefined ? undefined : await seasonOf(options.catalog, loaded, options.season, authored?.rendition);
  const asset = seasoned?.asset ?? loaded.asset;
  const styling = authored === undefined ? undefined : withHouseStyle(asset, { style: authored.style, rendition: seasoned?.rendition ?? authored.rendition! });
  const presets = new Map(((options.view === "thermal" ? await loadEnvironments(options.catalog, signal) : null)?.presets ?? []).map((preset) => [preset.id, preset]));
  const resolved = options.view !== "thermal" ? undefined : options.environment === undefined && seasoned !== undefined ? seasoned.environment : resolveThermalEnvironment(asset, presets, options.environment);
  const environment = options.environmentOverrides === undefined ? resolved : { ...(resolved ?? asset.thermal.environment), ...options.environmentOverrides };
  const { view: _view, viewpoint: _viewpoint, scale: _scale, representation: _representation, ...common } = defaultDepictionOptions(options.style, options.view, options.language, options.scale, "elevation");
  const flowing = options.flow !== undefined && options.flow.length > 0;

  const drawing = { ...common, ...(environment === undefined ? {} : { environment }), ...(flowing ? { flow: options.flow!, flowDevelopS: options.flowDevelopS ?? CLI_FLOW_DEVELOP_S, ...(options.flowConditions === undefined ? {} : { flowConditions: options.flowConditions }), ...(options.flowDetail === undefined ? {} : { flowDetail: options.flowDetail }) } : {}) };
  return { asset, drawing, styling, seasonTag: seasoned === undefined ? "" : `-${seasoned.tag}` };
}

/** 🏛️ Runs one architectural drawing command (`--drawing <id>` or `--drawings all`): one SVG, DXF or DWG per drawing, one PDF with a page per drawing, or with a sheet format the drawing set on one sheet; returns the files written. */
export async function runDrawingExport(options: CliOptions, asset: Asset, common: Omit<DrawingOptions, "view" | "query">, control: JobControl = {}, tools: ToolPort = repoToolPort, seasonTag = ""): Promise<readonly string[]> {
  const pose = options.pose!;
  const query = { kind: "pose", pose } as const;
  const ids = drawingIdsOf(asset, options.scale, options.drawing === undefined ? "all" : [options.drawing]);
  const depiction = { ...common, view: options.view, query } as DrawingOptions;
  const sheet = options.format.startsWith("sheet-");
  const kind = options.format.replace("sheet-", "");
  await mkdir(options.out, { recursive: true });
  const written: string[] = [];
  const emit = async (name: string, data: string | Uint8Array): Promise<void> => { control.signal?.throwIfAborted(); const path = join(options.out, name); await writeFile(path, data); written.push(path); };
  const stem = (part: string): string => `${options.asset}${seasonTag}-${pose}-${options.view}-${options.style}-${part}-1to${options.scale}`;
  const note = (part: string, scene: DrawingScene): string => `staffage ${options.asset} ${pose} ${options.view} ${part} 1:${options.scale} ${scene.metadata.fidelity}`;
  const writeCad = async (name: string, model: ReturnType<typeof modelDrawing>, text: string): Promise<void> => {
    const noted = withNote(model, text, options.scale);
    if (kind === "dxf") return emit(`${name}.dxf`, writeDxf(noted, text));
    const cli = process.env.SEMIO_STAFFAGE_DWG_CLI;
    if (cli) configureDwg({ cli: async (json) => { const input = join(options.out, ".scene.json"); const output = join(options.out, ".scene.dwg"); await writeFile(input, json); await tools.run(cli, [input, output], control.signal); const bytes = new Uint8Array(await readFile(output)); await rm(input); await rm(output); return bytes; } });
    return emit(`${name}.dwg`, await writeDwg(noted, control));
  };
  if (sheet) {
    const part = options.drawing === undefined ? "drawing-set" : `drawing-${options.drawing}`;
    const set = resolveDrawingSheet(asset, options.scale, ids, options.language, depiction);
    if (kind === "svg") await emit(`${stem(part)}.svg`, writeSvg(set.scene));
    else if (kind === "pdf") await emit(`${stem(part)}.pdf`, writePdf([set.scene], control));
    else await writeCad(stem(part), modelDrawingSheet(asset, options.scale, ids, { language: options.language }), note(part, set.scene));
    control.progress?.(1, 1, PROGRESS);
    return written;
  }
  const scenes: DrawingScene[] = [];
  for (const [index, id] of ids.entries()) {
    control.signal?.throwIfAborted();
    control.progress?.(index + 1, ids.length, { en: "Drawing the architectural drawings", de: "Architekturzeichnungen werden gezeichnet" });
    const scene = depictDrawing(asset, options.scale, id, depiction, control);
    scenes.push(scene);
    if (kind === "svg") await emit(`${stem(`drawing-${id}`)}.svg`, writeSvg(scene));
    else if (kind !== "pdf") await writeCad(stem(`drawing-${id}`), modelDrawing(asset, options.scale, id, { language: options.language, query }), note(`drawing-${id}`, scene));
  }
  if (kind === "pdf") await emit(`${stem(options.drawing === undefined ? "drawings" : `drawing-${options.drawing}`)}.pdf`, writePdf(scenes, control));
  control.progress?.(1, 1, PROGRESS);
  return written;
}

/** 🚀️ Runs one export command; returns the files written. */
export async function runExport(options: CliOptions, tools: ToolPort = repoToolPort, control: JobControl = {}): Promise<readonly string[]> {
  const { asset, drawing, styling, seasonTag } = await drawingOf(options, control.signal);
  if (isModelFormat(options.format)) return runModelExport(options, options.format, asset, styling, control, seasonTag);
  if (options.drawing !== undefined || options.drawings !== undefined) return runDrawingExport(options, asset, { ...drawing, ...(styling === undefined ? {} : { styling }) }, control, tools, seasonTag);
  const target = targetOf(options);
  if ((target.kind === "view" && target.viewpoint === "axonometric") || (target.kind === "sheet" && target.axonometric)) await loadAxonometric();
  const { schedule, queries } = frameQueries(asset, options);
  const flowing = (drawing.flow?.length ?? 0) > 0;
  if (flowing && queries[0] !== undefined) await developFlow({ asset, query: queries[0] }, drawing, control);
  const source = { kind: "scale", denominator: options.scale } as const;
  const selector = { kind: "scale", scale: { denominator: options.scale } } as const;
  const transparentRaster = options.format === "png-sequence" || options.format === "webm";
  const still = options.durationS === undefined || queries[0] === undefined ? undefined : figureOf(asset, { kind: "pose", pose: options.pose! }, selector, options.view, drawing, styling);
  const frames = queries.map((query, index) => {
    control.signal?.throwIfAborted();
    control.progress?.(index + 1, queries.length, { en: "Evaluating frames", de: "Bilder werden ausgewertet" });
    if (target.kind === "sheet") {
      const sheet = resolveSheet(asset, query, source, options.view, { ...drawing, ...(styling === undefined ? {} : { styling }) }, target.projection, options.language, target.axonometric ? (options.axonometric ?? { kind: "isometric" }) : false);
      return { state: sheet.state, analysis: sheet.analysis, scene: sheet.sheet as DrawingScene };
    }
    const { state, analysis: solved } = still ?? figureOf(asset, query, selector, options.view, drawing, styling);
    const analysis: Analysis = flowing ? { ...solved, transport: transportOf({ asset, query }, drawing) } : solved;
    const depiction = { ...drawing, view: options.view, viewpoint: target.viewpoint, scale: { denominator: options.scale }, representation: selector, transparent: transparentRaster, ...(options.axonometric ? { axonometric: options.axonometric } : {}) } as DepictionOptions;
    return { state, analysis, scene: depict(state, depiction, analysis, control) };
  });
  const scenes = frames.map((frame) => frame.scene);
  await mkdir(options.out, { recursive: true });
  const where = target.kind === "sheet" ? `sheet-${target.projection}${target.axonometric ? `-axonometric${cameraTag(options.axonometric)}` : ""}` : `${target.viewpoint}${target.viewpoint === "axonometric" ? cameraTag(options.axonometric) : ""}`;
  const stem = `${options.asset}${seasonTag}-${options.clip ?? options.pose}${options.time === undefined ? "" : `-t${options.time}`}-${options.view}-${options.style}-${where}-1to${options.scale}`;
  const air = flowing ? ` flow=${options.flow!.join("+")}` : "";
  const diagrams = options.view === "forces" || options.view === "moments" ? (["axial", "shear", "moment"] as const).filter((kind) => drawing.diagrams[kind]) : [];
  const noteOf = (index: number): string => `staffage ${options.asset} ${options.clip ?? options.pose}${options.time === undefined ? "" : ` t=${options.time}`} ${options.view} ${where} 1:${options.scale} ${scenes[index]!.metadata.fidelity}${options.style === "realistic" ? "" : ` style=${options.style}`}${air}`;
  const modelOf = (index: number) => {
    const { state, analysis } = frames[index]!;
    const solved = flowing ? analysis.transport?.flow : undefined;
    const field = solved === undefined || solved === null ? solved : shownFlow(state, solved);
    const flow = field === undefined || field === null ? {} : { flow: { field, layers: options.flow!, denominator: options.scale, range: drawing.range, ...(options.flowDetail === undefined ? {} : { detail: options.flowDetail }) } };
    const model = target.kind === "sheet" ? modelSheet(state, { projection: target.projection, denominator: options.scale, language: options.language, analysis, diagrams, axonometric: target.axonometric ? (options.axonometric ?? { kind: "isometric" }) : false, ...flow }) : modelScene(state, { viewpoint: target.viewpoint, analysis, diagrams, ...(options.axonometric ? { axonometric: options.axonometric } : {}), ...flow });
    return withNote(model, noteOf(index), options.scale);
  };
  const written: string[] = [];
  const emit = async (name: string, data: string | Uint8Array): Promise<void> => { control.signal?.throwIfAborted(); const path = join(options.out, name); await writeFile(path, data); written.push(path); };
  switch (options.format) {
    case "svg":
    case "sheet-svg":
      for (const [index, scene] of scenes.entries()) { control.signal?.throwIfAborted(); await emit(`${stem}-${frameName(index).replace(".png", ".svg")}`, writeSvg(scene)); }
      break;
    case "pdf":
    case "sheet-pdf":
      await emit(`${stem}.pdf`, writePdf(scenes, control));
      break;
    case "dxf":
    case "sheet-dxf":
      for (const index of scenes.keys()) { control.signal?.throwIfAborted(); await emit(`${stem}-${frameName(index).replace(".png", ".dxf")}`, writeDxf(modelOf(index), noteOf(index))); }
      break;
    case "dwg":
    case "sheet-dwg": {
      const cli = process.env.SEMIO_STAFFAGE_DWG_CLI;
      if (cli) configureDwg({ cli: async (json) => { const input = join(options.out, ".scene.json"); const output = join(options.out, ".scene.dwg"); await writeFile(input, json); await tools.run(cli, [input, output], control.signal); const bytes = new Uint8Array(await readFile(output)); await rm(input); await rm(output); return bytes; } });
      for (const index of scenes.keys()) { control.signal?.throwIfAborted(); await emit(`${stem}-${frameName(index).replace(".png", ".dwg")}`, await writeDwg(modelOf(index), control)); }
      break;
    }
    default: {
      const work = join(options.out, `.${stem}-frames`);
      try {
        const canvas = await rasterise(tools, scenes, work, options, options.format === "mp4", control);
        if (options.format === "png-sequence") {
          const frames = async function* (): AsyncGenerator<Uint8Array> { for (let index = 0; index < scenes.length; index += 1) yield new Uint8Array(await readFile(join(work, frameName(index)))); };
          await emit(`${stem}.zip`, await writePngSequenceZip(schedule, { asset: options.asset, clip: options.clip ?? options.pose!, view: options.view, viewpoint: target.kind === "view" ? target.viewpoint : (() => { throw new Error("a PNG sequence draws one viewpoint"); })(), scaleDenominator: options.scale, widthPx: canvas.widthPx, heightPx: canvas.heightPx, transparent: true }, frames(), control));
        } else {
          const target = join(options.out, `${stem}.${options.format}`);
          const input = ["-y", "-framerate", String(schedule.fps), "-i", join(work, "frame-%06d.png")];
          const codec = options.format === "mp4" ? ["-c:v", "libx264", "-pix_fmt", "yuv420p", "-movflags", "+faststart"] : ["-c:v", "libvpx-vp9", "-pix_fmt", "yuva420p", "-auto-alt-ref", "0", "-b:v", "0", "-crf", "30"];
          const tags = ["-metadata", `title=${options.asset} ${options.clip ?? options.pose}`, "-metadata", `comment=${noteOf(0)}`];
          await tools.run("ffmpeg", [...input, ...codec, ...tags, "-r", String(schedule.fps), "-fps_mode", "cfr", target], control.signal);
          written.push(target);
        }
      } finally {
        await rm(work, { recursive: true, force: true });
      }
    }
  }
  control.progress?.(1, 1, PROGRESS);
  return written;
}
//#endregion 🔖️Pipeline

//#region 🔖️Main
async function main(): Promise<void> {
  const controller = new AbortController();
  process.on("SIGINT", () => controller.abort());
  try {
    const options = parseArguments(process.argv.slice(2));
    const files = await runExport(options, repoToolPort, { signal: controller.signal, progress: (done, total, label) => process.stderr.write(`[${done}/${total}] ${label[options.language]}\n`) });
    for (const file of files) process.stdout.write(`${file}\n`);
  } catch (error) {
    process.stderr.write(`${(error as Error).message}\n`);
    process.exitCode = error instanceof DwgUnavailableError ? 3 : 1;
  }
}

if (process.argv[1] !== undefined && fileURLToPath(import.meta.url) === resolve(process.argv[1])) await main();
//#endregion 🔖️Main
