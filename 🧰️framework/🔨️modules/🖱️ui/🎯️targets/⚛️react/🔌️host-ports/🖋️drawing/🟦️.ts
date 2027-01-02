/** 🖋️ Draws a three.js shot, sectioned or whole, as layered SVG: merged fills and cut faces below cleaned line chains. */
import * as THREE from "three";
import type { IconRenderLights, IconRenderRequest } from "@semio-tech/ui-styling";
import { ICON_RENDER_DEFAULT_LIGHTS } from "@semio-tech/ui-styling";
import { FacetPainter, sunPositionFromAzimuthElevation, type Paint } from "./🎨️paint/🟦️.ts";
import { anchorLayer, LayerTable } from "./🗂️layers/🟦️.ts";
import { bakeModel, bodyIdentity, collectPrimitives, type DrawingModel, type Primitive } from "./🧊️model/🟦️.ts";
import { Slices } from "./⏱️slices/🟦️.ts";
import { analyticSectionBodies } from "./✂️section/📐️analytic/🟦️.ts";
import { HATCH_SPACING_MILLIMETRES, HATCH_WIDTH, cutFaces, sectionModel } from "./✂️section/🟦️.ts";
import { ICON_DRAWING_SECTIONS, writeSvg, type IconDrawingSection, type Picture } from "./📤️svg/🟦️.ts";
import { surfaceCoverage } from "./🧵️textures/surface-coverage.ts";
import { textureMeans } from "./🧵️textures/🟦️.ts";
import { viewCaps, viewFaces, viewFills, viewLines, type IconBrepLinework, type View } from "./🔭️view/🟦️.ts";

export { sunPositionFromAzimuthElevation } from "./🎨️paint/🟦️.ts";
export { ICON_SOURCE_LAYER, ICON_SOURCE_NODE, ICON_SOURCE_ROOT } from "./🗂️layers/🟦️.ts";
export { ICON_DRAWING_SECTIONS, type IconDrawingSection } from "./📤️svg/🟦️.ts";
export type { IconBrepLinework } from "./🔭️view/🟦️.ts";

/** 🎛️ How one drawing is made; `stroke` is the colour of visible lines without one of their own, `null` for none. */
export interface IconDrawingOptions {
  readonly stroke: string | null;
  readonly signal?: AbortSignal;
  readonly breps?: readonly IconBrepLinework[];
  /** 🗝️ The loaded model and pose the scene shows; drawings with the same key reuse its baked geometry. */
  readonly cache?: { readonly model: object; readonly pose: string };
  /** 🗃️ The sections to draw, all by default. */
  readonly sections?: readonly IconDrawingSection[];
  readonly progress?: (stage: "model" | "lines") => void;
  readonly onTextureMaskApproximation?: () => void;
}

const MODELS = new WeakMap<object, { readonly pose: string; readonly model: DrawingModel }>();
const GEOMETRIES = new WeakMap<THREE.BufferGeometry, number>();
let nextGeometry = 0;

async function modelSignature(pose: string, primitives: readonly Primitive[], slices: Slices): Promise<string> {
  const parts = [JSON.stringify(pose)];
  const bodies = new Map<string, number>();
  for (const { object, instance, layer } of primitives) {
    if (slices.due()) await slices.pause();
    let geometry = GEOMETRIES.get(object.geometry);
    if (geometry === undefined) GEOMETRIES.set(object.geometry, (geometry = nextGeometry++));
    const identity = bodyIdentity(object, instance);
    let body = bodies.get(identity);
    if (body === undefined) bodies.set(identity, (body = bodies.size));
    const array = Array.isArray(object.material);
    const materials = Array.isArray(object.material) ? object.material : [object.material];
    parts.push(JSON.stringify([geometry, object.type, instance, layer, body, array, materials.length]));
    for (const material of materials) {
      if (slices.due()) await slices.pause();
      parts.push(material?.visible === true ? "1" : "0");
    }
  }
  return parts.join("|");
}

function background(css: string | undefined): Paint | undefined {
  const value = css?.trim();
  if (!value || value.toLowerCase() === "transparent" || value.toLowerCase() === "none") return undefined;
  const rgba = value.match(/^#([a-f\d]{6})([a-f\d]{2})$/i);
  return { color: `#${new THREE.Color(rgba ? `#${rgba[1]}` : value).getHexString()}`, opacity: rgba ? Number.parseInt(rgba[2]!, 16) / 255 : 1 };
}

function sunDirection({ sunAzimuth, sunElevation }: IconRenderLights): [number, number, number] {
  return sunPositionFromAzimuthElevation(sunAzimuth, sunElevation, 1);
}

/** 🖼️ The SVG markup of one request for a prepared scene and camera. */
export async function drawIconSvg(scene: THREE.Scene, camera: THREE.Camera, request: IconRenderRequest, options: IconDrawingOptions): Promise<string> {
  const { signal, cache, progress } = options;
  const visibleBreps = options.breps?.filter(({ source }) => {
    for (let ancestor: THREE.Object3D | null = source; ancestor?.visible; ancestor = ancestor.parent) {
      if (ancestor === scene) return true;
    }
    return false;
  });
  const slices = new Slices(signal);
  const { width, height } = request;
  const drawing = request.drawing ?? {};
  const dpi = request.resolution ?? 96;
  const lineScale = dpi / 96;
  const scaled = (width: number) => Number((width * lineScale).toFixed(6));
  const sections = new Set(options.sections ?? ICON_DRAWING_SECTIONS);
  const visibleColor = drawing.visibleColor ?? options.stroke;
  const styles = {
    hidden: drawing.hiddenLines && sections.has("hidden-lines") ? { color: drawing.hiddenColor ?? "#808080", width: scaled(drawing.hiddenWidth ?? 1), dashed: true } : undefined,
    visible: drawing.visibleLines !== false && visibleColor && sections.has("visible-lines") ? { color: visibleColor, width: scaled(drawing.visibleWidth ?? 1), dashed: false } : undefined,
    outline: drawing.outlineLines && sections.has("outline-lines") ? { color: drawing.outlineColor ?? "#000000", width: scaled(drawing.outlineWidth ?? 2), dashed: false } : undefined,
  };
  const section = request.section;
  const cutLines = section && sections.has("section-lines") ? { color: drawing.outlineColor ?? "#000000", width: scaled(drawing.sectionWidth ?? 2 * (drawing.outlineWidth ?? 2)), dashed: false } : undefined;
  const shown = { section: cutLines !== undefined, hidden: styles.hidden !== undefined, visible: styles.visible !== undefined, outline: styles.outline !== undefined };
  const filled = sections.has("fills") && drawing.fill !== false && drawing.fillOpacity !== 0;
  const picture: { -readonly [Key in keyof Picture]: Picture[Key] } = {
    width, height, millimetres: [(width / dpi) * 25.4, (height / dpi) * 25.4], targets: [], grouped: false, fills: [], lines: [], easing: (drawing.lineEasing ?? 0) * lineScale,
    caps: [], hatches: [], hatchWidth: scaled(HATCH_WIDTH),
    background: drawing.background !== false && sections.has("background") ? background(request.background) : undefined,
    fillOpacity: drawing.fillOpacity !== undefined && drawing.fillOpacity < 1 ? drawing.fillOpacity : undefined,
  };
  if (filled || section || shown.hidden || shown.visible || shown.outline) {
    const sources = collectPrimitives(scene, camera);
    const layers = new LayerTable(sources.map((primitive) => primitive.layer), drawing.layerMappings, lineScale);
    const breps: IconBrepLinework[] = [];
    for (const brep of visibleBreps ?? []) {
      const layer = await anchorLayer(brep.source, slices, camera);
      if (layer === null || (layer !== undefined && !layers.place(layer))) continue;
      if (layer === undefined || !brep.assemblyPart) breps.push(brep);
      else breps.push({ ...brep, payload: { ...brep.payload, edges: brep.payload.edges.map((edge) => ({ ...edge, layer })) } });
    }
    const primitives = sources.filter(({ layer }) => {
      if (layers.place(layer)) return true;
      return false;
    });
    const pose = cache && await modelSignature(cache.pose, primitives, slices);
    const cached = cache && MODELS.get(cache.model);
    const whole = cached && cached.pose === pose ? cached.model : await bakeModel(primitives, slices);
    if (cache && pose !== undefined) MODELS.set(cache.model, { pose, model: whole });
    const sliced = section ? await sectionModel(whole, section, slices) : whole;
    const model = await surfaceCoverage(sliced, primitives, slices);
    if (model.textureMaskApproximation) options.onTextureMaskApproximation?.();
    progress?.("model");
    signal?.throwIfAborted();
    for (const { payload } of breps ?? []) for (const edge of payload.edges) layers.place(edge.layer ?? "");
    const textures = (filled || section) && !drawing.fillColor ? await textureMeans(primitives, slices) : [];
    const lights = request.lights ?? ICON_RENDER_DEFAULT_LIGHTS;
    const widths = [...Object.values(styles), ...layers.targets].flatMap((line) => (line?.width ? [line.width] : []));
    const view: View = { model, primitives, layers, textures, camera, width, height, drawing, painter: new FacetPainter(lights, sunDirection(lights), drawing), breps, section, fragmentExtent: Math.min(lineScale, ...widths), slices };
    const faces = await viewFaces(view);
    const outlined = drawing.outlineLines === true;
    const blank = drawing.background !== false ? (background(request.background)?.color ?? "#ffffff") : "#ffffff";
    const cuts = section ? await cutFaces(sliced, primitives, layers, textures, section, drawing.fillColor, slices, await analyticSectionBodies({ ...view, model: sliced }, whole)) : [];
    const spacing = (HATCH_SPACING_MILLIMETRES / 25.4) * dpi;
    const cut = await viewCaps(view, cuts, spacing, spacing + scaled(drawing.sectionWidth ?? 2 * (drawing.outlineWidth ?? 2)), blank);
    if (sections.has("section-fills")) picture.caps = cut.paths;
    if (sections.has("section-hatch")) picture.hatches = cut.hatches;
    const { chains, boundaries } = await viewLines(view, faces, cut.caps, cuts, shown, outlined, filled);
    progress?.("lines");
    signal?.throwIfAborted();
    if (filled) picture.fills = await viewFills(view, faces, boundaries, !shown.visible);
    picture.targets = layers.targets;
    picture.grouped = !layers.unnamed();
    picture.lines = (["hidden", "visible", "outline"] as const).flatMap((lineClass) => {
      const style = styles[lineClass];
      return style ? [{ section: `${lineClass}-lines` as const, style, chains: chains[lineClass] }] : [];
    });
    if (cutLines) picture.lines = [...picture.lines, { section: "section-lines", style: cutLines, chains: chains.section }];
  } else {
    progress?.("model");
    progress?.("lines");
  }
  signal?.throwIfAborted();
  return writeSvg(picture, slices);
}
