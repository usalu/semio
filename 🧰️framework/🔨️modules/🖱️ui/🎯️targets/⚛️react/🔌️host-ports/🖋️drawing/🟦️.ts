/** 🖋️ Draws a three.js shot as layered SVG: exact merged fills below cleaned hidden, visible and outline chains. */
import * as THREE from "three";
import type { IconRenderLights, IconRenderRequest } from "@semio-tech/ui-styling";
import { FacetPainter, sunPositionFromAzimuthElevation, type Paint } from "./🎨️paint/🟦️.ts";
import { LayerTable } from "./🗂️layers/🟦️.ts";
import { bakeModel, collectPrimitives, type DrawingModel } from "./🧊️model/🟦️.ts";
import { Slices } from "./⏱️slices/🟦️.ts";
import { ICON_DRAWING_SECTIONS, writeSvg, type IconDrawingSection, type Picture } from "./📤️svg/🟦️.ts";
import { viewFaces, viewFills, viewLines, type IconBrepLinework, type View } from "./🔭️view/🟦️.ts";

export { sunPositionFromAzimuthElevation } from "./🎨️paint/🟦️.ts";
export { ICON_SOURCE_LAYER, ICON_SOURCE_NODE } from "./🗂️layers/🟦️.ts";
export { ICON_DRAWING_SECTIONS, type IconDrawingSection } from "./📤️svg/🟦️.ts";
export type { IconBrepLinework } from "./🔭️view/🟦️.ts";

/** 🎛️ How one drawing is made; `stroke` is the colour of visible lines without one of their own, `null` for none. */
export interface IconDrawingOptions {
  readonly stroke: string | null;
  readonly signal?: AbortSignal;
  readonly brep?: IconBrepLinework;
  /** 🗝️ The loaded model and pose the scene shows; drawings with the same key reuse its baked geometry. */
  readonly cache?: { readonly model: object; readonly pose: string };
  /** 🗃️ The sections to draw, all by default. */
  readonly sections?: readonly IconDrawingSection[];
  readonly progress?: (stage: "model" | "lines") => void;
}

const MODELS = new WeakMap<object, { readonly pose: string; readonly model: DrawingModel }>();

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
  const { signal, brep, cache, progress } = options;
  const slices = new Slices(signal);
  const { width, height } = request;
  const drawing = request.drawing ?? {};
  const sections = new Set(options.sections ?? ICON_DRAWING_SECTIONS);
  const visibleColor = drawing.visibleColor ?? options.stroke;
  const styles = {
    hidden: drawing.hiddenLines && sections.has("hidden-lines") ? { color: drawing.hiddenColor ?? "#808080", width: drawing.hiddenWidth ?? 1, dashed: true } : undefined,
    visible: drawing.visibleLines !== false && visibleColor && sections.has("visible-lines") ? { color: visibleColor, width: drawing.visibleWidth ?? 1, dashed: false } : undefined,
    outline: drawing.outlineLines && sections.has("outline-lines") ? { color: drawing.outlineColor ?? "#000000", width: drawing.outlineWidth ?? 2, dashed: false } : undefined,
  };
  const shown = { hidden: styles.hidden !== undefined, visible: styles.visible !== undefined, outline: styles.outline !== undefined };
  const filled = sections.has("fills") && drawing.fill !== false && drawing.fillOpacity !== 0;
  const picture: { -readonly [Key in keyof Picture]: Picture[Key] } = {
    width, height, targets: [], grouped: false, fills: [], lines: [], easing: drawing.lineEasing ?? 0,
    background: drawing.background !== false && sections.has("background") ? background(request.background) : undefined,
    fillOpacity: drawing.fillOpacity !== undefined && drawing.fillOpacity < 1 ? drawing.fillOpacity : undefined,
  };
  if (filled || shown.hidden || shown.visible || shown.outline) {
    const primitives = collectPrimitives(scene, camera);
    const cached = cache && MODELS.get(cache.model);
    const model = cached && cached.pose === cache.pose ? cached.model : await bakeModel(primitives, slices);
    if (cache) MODELS.set(cache.model, { pose: cache.pose, model });
    progress?.("model");
    signal?.throwIfAborted();
    const layers = new LayerTable(primitives.map((primitive) => primitive.layer), drawing.layerMappings);
    for (const edge of brep?.payload.edges ?? []) layers.place(edge.layer ?? "");
    const view: View = { model, primitives, layers, camera, width, height, drawing, painter: new FacetPainter(request.lights, sunDirection(request.lights), drawing), brep, slices };
    const faces = await viewFaces(view);
    const outlined = drawing.outlineLines === true;
    const { chains, boundaries } = await viewLines(view, faces, shown, outlined, filled);
    progress?.("lines");
    signal?.throwIfAborted();
    if (filled) picture.fills = await viewFills(view, faces, boundaries);
    picture.targets = layers.targets;
    picture.grouped = !layers.unnamed();
    picture.lines = (["hidden", "visible", "outline"] as const).flatMap((lineClass) => {
      const style = styles[lineClass];
      return style ? [{ section: `${lineClass}-lines` as const, style, chains: chains[lineClass] }] : [];
    });
  } else {
    progress?.("model");
    progress?.("lines");
  }
  signal?.throwIfAborted();
  return writeSvg(picture);
}
