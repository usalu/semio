/** 🎨️ Material paint: the themed, cut, beyond and deepened colours, the outlines of joined surfaces, the fills of a section, the seam of the axonometric view and the material colour rules.
 *
 * THE REFERENCE is numpy and shapely (🐍️.py).
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🎨️material-paint/🔣️.json — the vectors
 */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, Shape } from "../../🧬️schema/🟦️.ts";
import type { DrawingItem, DrawingScene, PathCommand, View } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { defaultDepictionOptions, depict, depictDrawing, loadAxonometric, type DrawingOptions } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { beyondColour, cutColour, deepened, themedColour, type PaintMode } from "../../🔨️modules/🎨️depiction/🖌️paint/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { materialColourIssues } from "../../🔨️modules/🗂️catalog/🟦️.ts";
import { rolesAssetWith } from "../../🧫️fixtures/🧱️synthetic-figure/🟦️.ts";
import { fixture } from "../🧰️support/🧰️.ts";

type Box = { id: string; x: number; y: number; w: number; h: number; material: string; tone: number; cut?: boolean; role?: "glazing" };
type Vectors = {
  denominator: number;
  materials: { id: string; colour: string; opacity?: number }[];
  palette: { colours: string[]; tones: [number, number][] };
  surfaces: { id: string; boxes: Box[] }[];
  fills: { boxes: Box[] };
  widths: { penMm: number; boxes: Box[] };
  axonometric: { widthM: number; heightM: number; depthM: number };
  validation: { id: string; category: string; materials: unknown[] }[];
};
type PathItem = Extract<DrawingItem, { kind: "path" }>;

const vectors = fixture<Vectors>("🎨️material-paint");
const THEMES = ["light", "dark"] as const;
const r2 = (value: number): number => Math.round(value * 100) / 100 + 0;

const painted = (asset: Asset): Asset => ({ ...asset, materials: [...asset.materials, ...vectors.materials.map((m) => ({ ...asset.materials[0]!, ...m }))] });
const rect = (box: Box): Shape => ({ kind: "rect", id: box.id, bone: "ground", role: box.role ?? "body", z: 0, filled: true, tone: box.tone, material: box.material, x: box.x, y: box.y, w: box.w, h: box.h, ...(box.cut ? { cut: true } : {}) }) as Shape;
const house = (boxes: readonly Box[]): Asset =>
  painted(rolesAssetWith(undefined, (rep) => ({ ...rep, drawings: [{ id: "view", kind: "elevation", title: { en: "View", de: "Ansicht" }, viewpoint: "elevation", facing: "forward", geometry: boxes.map(rect) }] }) as never));

const paths = (scene: DrawingScene): PathItem[] => scene.layers.flatMap((layer) => layer.items).filter((item): item is PathItem => item.kind === "path");

function segments(commands: readonly PathCommand[]): [number, number, number, number][] {
  const out: [number, number, number, number][] = [];
  let at: [number, number] = [0, 0];
  let start: [number, number] = [0, 0];
  for (const c of commands) {
    const to: [number, number] = c.op === "Z" ? start : [c.x, c.y];
    if (c.op === "M") start = to;
    else out.push([at[0], at[1], to[0], to[1]]);
    at = to;
  }
  return out;
}

const lengthOf = (items: readonly PathItem[]): number => items.flatMap((item) => segments(item.commands)).reduce((sum, [a, b, c, d]) => sum + Math.hypot(c - a, d - b), 0);

function unionLength(items: readonly PathItem[]): number {
  const lines: { nx: number; ny: number; at: number; spans: [number, number][] }[] = [];
  for (const [x0, y0, x1, y1] of items.flatMap((item) => segments(item.commands))) {
    const length = Math.hypot(x1 - x0, y1 - y0);
    if (length < 1e-3) continue;
    let ux = (x1 - x0) / length, uy = (y1 - y0) / length;
    if (ux < -1e-6 || (Math.abs(ux) <= 1e-6 && uy < 0)) [ux, uy] = [-ux, -uy];
    const at = x0 * -uy + y0 * ux;
    let line = lines.find((l) => Math.abs(l.nx + uy) < 1e-3 && Math.abs(l.ny - ux) < 1e-3 && Math.abs(l.at - at) < 0.02);
    if (line === undefined) lines.push((line = { nx: -uy, ny: ux, at, spans: [] }));
    const a = x0 * ux + y0 * uy, b = x1 * ux + y1 * uy;
    line.spans.push([Math.min(a, b), Math.max(a, b)]);
  }
  let total = 0;
  for (const line of lines) {
    let end = -Infinity;
    for (const [a, b] of line.spans.sort((p, q) => p[0] - q[0])) {
      total += Math.max(0, b - Math.max(a, end));
      end = Math.max(end, b);
    }
  }
  return total;
}

const options = (view: View, paint?: PaintMode): DrawingOptions => {
  const { viewpoint: _viewpoint, scale: _scale, representation: _representation, ...rest } = defaultDepictionOptions("realistic", view, "en", vectors.denominator);
  return { ...rest, ...(paint === undefined ? {} : { paint }), annotations: { dimensions: false, scaleBar: false, legend: false, labels: false, ground: false } } as DrawingOptions;
};

const drawn = (asset: Asset, view: View, paint?: PaintMode): DrawingScene => depictDrawing(asset, vectors.denominator, "view", options(view, paint));

async function axonometricLength(materials: readonly [string, string]): Promise<number> {
  await loadAxonometric();
  const { widthM: w, heightM: h, depthM: d } = vectors.axonometric;
  const body = materials.map((material, i) => ({ id: `half-${i}`, kind: "box", bone: "ground", material, role: "body", tone: 0.5, size: [w / 2, h, d], transform: { translation: [(i === 0 ? -w : w) / 4, h / 2, 0] } }));
  const volume = { status: "authored", denominator: vectors.denominator, body, thermal: [], structure: [], decisions: [] };
  const asset = painted({ ...rolesAssetWith(undefined, (rep) => rep), volumes: { [`${vectors.denominator}`]: volume } as never });
  const selector = { kind: "scale", scale: { denominator: vectors.denominator } } as const;
  const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, selector);
  const scene = depict(state, { ...defaultDepictionOptions("realistic", "light-solid", "en", vectors.denominator, "axonometric"), representation: selector, annotations: { dimensions: false, scaleBar: false, legend: false, labels: false, ground: false } });
  return r2(unionLength(paths(scene).filter((item) => item.id.startsWith("edge:") || item.id.startsWith("join:"))));
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    palette: {
      subject: () => ({
        projection: {
          colours: vectors.palette.colours.map((colour) => THEMES.map((theme) => [themedColour(theme, colour), cutColour(theme, colour, false), cutColour(theme, colour, true), beyondColour(theme, themedColour(theme, colour))])),
          deepened: vectors.palette.tones.map(([tone, reference]) => deepened(vectors.palette.colours[0]!, tone, reference)),
        },
      }),
    },
    surfaces: {
      subject: () => ({
        projection: vectors.surfaces.map((surface) => {
          const asset = house(surface.boxes);
          return { id: surface.id, line: r2(lengthOf(paths(drawn(asset, "light-line")).filter((item) => item.id.startsWith("outline:")))), solid: r2(lengthOf(paths(drawn(asset, "light-solid")).filter((item) => item.id.startsWith("outline:")))) };
        }),
      }),
    },
    fills: {
      subject: () => {
        const asset = house(vectors.fills.boxes);
        return {
          projection: (["light-solid", "dark-solid"] as const).map((view) =>
            (["material", "tone"] as const).map((paint) => {
              const items = paths(drawn(asset, view, paint === "material" ? undefined : paint));
              return vectors.fills.boxes.map((box) => {
                const fill = items.find((item) => item.id === `shape:${box.id}`)!.fill!;
                return { id: box.id, colour: fill.color, opacity: fill.opacity ?? 1 };
              });
            }),
          ),
        };
      },
    },
    "width-tone": {
      subject: () => {
        const asset = house(vectors.widths.boxes);
        return {
          projection: (["light-solid", "dark-solid"] as const).map((view) => {
            const items = paths(drawn(asset, view));
            return vectors.widths.boxes.map((box) => {
              const stroke = items.find((item) => item.id.startsWith(`outline:${box.id}:`))!.stroke!;
              return { id: box.id, colour: stroke.color, widthMm: stroke.widthMm };
            });
          }),
        };
      },
    },
    "axonometric-seam": {
      subject: async () => ({ projection: { one: await axonometricLength(["render", "render"]), two: await axonometricLength(["render", "larch"]) } }),
    },
    validation: {
      subject: () => ({
        projection: vectors.validation.map((c) => ({ id: c.id, codes: materialColourIssues(c as unknown as Asset).map((i) => i.code) })),
      }),
    },
  },
});
