/** 🔤️ The browser side of the engine's label rows: it draws each published text with the shared face and measures with the shared glyph advances. It never shortens, wraps, scales or re-chooses a text.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | NodeGraph}. Contract: the row frame of the DAG engine.
 */

import { currentStylingAppearanceName, resolveColorHexes } from "@semio-tech/ui-styling";
import glyphTable from "../../../../../../../../🔨️modules/🖼️canvas/🎬️scene/🏷️text/🔤️glyph-advances/🔣️.json";

export type CanvasLabelRole = "icon" | "title" | "port" | "value" | "type" | "summary" | "error" | "control" | "badge" | "action" | "picture";
export type CanvasLabelRow = {
  readonly key: string;
  readonly id: string;
  readonly role: CanvasLabelRole;
  readonly text: string;
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
  readonly px: number;
  readonly align: "left" | "center" | "right";
  readonly tone: "primary" | "secondary" | "error";
  readonly opacity: number;
  readonly level: string;
  readonly ghost: boolean;
  readonly port?: string;
  readonly side?: string;
  readonly control?: string;
  readonly value?: string;
  readonly detail?: string;
};
export type CanvasLabelFrame = {
  readonly camera: { readonly x: number; readonly y: number; readonly zoom: number };
  readonly labels: readonly CanvasLabelRow[];
};

export const CANVAS_LABEL_FONT = "MapLabelSans";
/** 🖍️ The roles the browser writes; the engine paints the rest itself. */
const TEXT_ROLES: ReadonlySet<string> = new Set<CanvasLabelRole>(["title", "port", "value", "type", "summary", "error", "control"]);

const glyphs = glyphTable.glyphs as Readonly<Record<string, number>>;
const within = (ranges: readonly (readonly number[])[], code: number): boolean => ranges.some(([low, high]) => code >= low! && code <= high!);

/** 📏️ The width of a text in px by the shared advance table. */
export function canvasLabelWidth(text: string, px: number): number {
  let units = 0;
  let joined = false;
  for (const character of text) {
    const code = character.codePointAt(0)!;
    if (joined) {
      joined = false;
      continue;
    }
    if (code === glyphTable.joiner) {
      joined = true;
      continue;
    }
    if (within(glyphTable.zeroWidth, code)) continue;
    units += glyphs[String(code)] ?? (within(glyphTable.wide, code) ? glyphTable.wideAdvance : glyphTable.fallbackAdvance);
  }
  return (units * px) / glyphTable.unitsPerEm;
}

export function parseCanvasLabelFrame(json: string): CanvasLabelFrame {
  try {
    const parsed = JSON.parse(json) as Partial<CanvasLabelFrame>;
    return {
      camera: { x: Number(parsed.camera?.x) || 0, y: Number(parsed.camera?.y) || 0, zoom: Number(parsed.camera?.zoom) || 1 },
      labels: Array.isArray(parsed.labels) ? parsed.labels.filter((row) => typeof row.text === "string" && Number.isFinite(row.x) && Number.isFinite(row.y)) : [],
    };
  } catch {
    return { camera: { x: 0, y: 0, zoom: 1 }, labels: [] };
  }
}

export type CanvasLabelPalette = Readonly<Record<CanvasLabelRow["tone"], string>>;

/** 🏷️ Measures label paints once per appearance change for the window's shell. */
export function resolveCanvasLabelPalette(root?: HTMLElement): CanvasLabelPalette {
  const dark = currentStylingAppearanceName(root) === "dark";
  const [primary, secondary, error] = resolveColorHexes(["var(--foreground)", "var(--muted-foreground)", dark ? "var(--color-danger-bright)" : "var(--color-danger)"], "gray", root);
  return { primary: primary!, secondary: secondary!, error: error! };
}

let fontLoad: Promise<void> | null = null;
let fontLoaded = false;
const waiting = new Map<HTMLCanvasElement, () => void>();

/** ⏬️ Loads the shared face once; canvases painted before it arrived are painted again. */
function ensureCanvasLabelFont(): void {
  if (fontLoad || typeof FontFace === "undefined" || typeof document === "undefined") return;
  const face = new FontFace(CANVAS_LABEL_FONT, `url(${JSON.stringify(new URL("../../../../../../../../🔨️modules/🖼️canvas/🖼️assets/🔤️MapLabelSans.ttf", import.meta.url).href)})`);
  fontLoad = face.load().then(
    () => {
      document.fonts.add(face);
      fontLoaded = true;
      for (const repaint of waiting.values()) repaint();
      waiting.clear();
    },
    () => {
      fontLoad = null;
    },
  );
}

/** 🖌️ Writes the rows of one frame onto a cleared, device-scaled context. Rows outside the view or under `occluder` (the minimap) are skipped. */
export function paintCanvasLabels(context: CanvasRenderingContext2D, frame: CanvasLabelFrame, width: number, height: number, occluder: { readonly x: number; readonly y: number; readonly width: number; readonly height: number } | null = null, palette = resolveCanvasLabelPalette()): void {
  ensureCanvasLabelFont();
  if (!fontLoaded && fontLoad) {
    const canvas = context.canvas;
    const transform = context.getTransform();
    waiting.set(canvas, () => {
      context.setTransform(transform);
      paintCanvasLabels(context, frame, width, height, occluder, palette);
    });
  }
  const { camera, labels } = frame;
  let font = "";
  context.fontKerning = "none";
  context.textBaseline = "middle";
  for (const row of labels) {
    if (!TEXT_ROLES.has(row.role) || !row.text) continue;
    const x = (row.x - camera.x) * camera.zoom + width / 2;
    const y = (row.y - camera.y) * camera.zoom + height / 2;
    if (x < -row.w || x > width + row.w || y < -row.h || y > height + row.h) continue;
    if (occluder && x >= occluder.x && x <= occluder.x + occluder.width && y >= occluder.y && y <= occluder.y + occluder.height) continue;
    const wanted = `${row.px}px ${CANVAS_LABEL_FONT}, ui-sans-serif, system-ui, sans-serif`;
    if (wanted !== font) context.font = font = wanted;
    context.fillStyle = palette[row.tone] ?? palette.primary;
    context.globalAlpha = row.opacity * (row.ghost ? 0.85 : 1);
    context.textAlign = row.align;
    context.fillText(row.text, x, y);
  }
  context.globalAlpha = 1;
}
