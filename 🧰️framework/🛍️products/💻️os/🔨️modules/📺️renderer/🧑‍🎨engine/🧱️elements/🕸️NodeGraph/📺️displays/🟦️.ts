/** 📺️ What a node output shows on the canvas: the display its extension declares for the channel or value type, bounded in size and rows.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | NodeGraph}. Declarations ride the app catalogue, values the scene's `evalJson`.
 */

import { type AppCatalogue, type AppCatalogueDisplay } from "@semio-tech/framework";
import { boxIndex, overlaps, screenRect, viewRect, type Box, type Camera, type Rect, type Size } from "../🗒️annotations/🟦️.ts";

export const DISPLAY_ROWS = 8;
export const DISPLAY_COLUMNS = 4;
export const DISPLAY_POINTS = 64;
export const DISPLAY_CHARS = 40;
export const DISPLAY_LIMIT = 24;
export const DISPLAY_IMAGE_CHARS = 2_000_000;
const TREE_DEPTH = 3;
const PANEL_MINIMUM = 140;
const PANEL_MAXIMUM = 240;
const PANEL_HEIGHT = 140;
const CHIP_HEIGHT = 18;
const GAP = 4;

export type DisplayContent =
  | { readonly kind: "text"; readonly text: string }
  | { readonly kind: "color"; readonly color: string }
  | { readonly kind: "image"; readonly src: string }
  | { readonly kind: "table"; readonly keyed: boolean; readonly rows: readonly (readonly [string, readonly string[]])[]; readonly total: number }
  | { readonly kind: "chart"; readonly points: readonly number[]; readonly total: number; readonly low: number; readonly high: number }
  | { readonly kind: "tree"; readonly lines: readonly { readonly depth: number; readonly text: string }[]; readonly total: number };

type Fields = Readonly<Record<string, unknown>>;

const fields = (value: unknown): Fields | null => (value && typeof value === "object" && !Array.isArray(value) ? (value as Fields) : null);
const clipped = (text: string): string => (text.length > DISPLAY_CHARS ? `${text.slice(0, DISPLAY_CHARS)}…` : text);
const names = (record: Fields): readonly string[] => Object.keys(record).filter((key) => key !== "$schema");

/** 🔤️ The type name of a produced value. */
export function displayValueType(value: unknown): string {
  const schema = fields(value)?.$schema;
  return typeof schema === "string" ? schema : typeof value === "string" ? "text" : typeof value;
}

/** 🎯️ The declaration for `channel` of `operator`, else for the value's type. */
export function displayFor(displays: readonly AppCatalogueDisplay[], operator: string, channel: string, value: unknown): AppCatalogueDisplay | null {
  const type = displayValueType(value);
  return displays.find((display) => display.operator === operator && display.channel === channel) ?? displays.find((display) => display.valueType === type) ?? null;
}

export function catalogueDisplays(catalogue: AppCatalogue | undefined): readonly AppCatalogueDisplay[] {
  return (catalogue?.extensions ?? []).flatMap((extension) => extension.displays ?? []);
}

function scalar(value: unknown): string {
  if (typeof value === "string" || typeof value === "number" || typeof value === "boolean") return clipped(String(value));
  const record = fields(value);
  if (!record) return "";
  if ("value" in record && typeof record.value !== "object") return clipped(typeof record.unit === "string" ? `${String(record.value)} ${record.unit}` : String(record.value));
  return typeof record.$schema === "string" ? `${record.$schema} (${names(record).length})` : `(${names(record).length})`;
}

function numeric(value: unknown): number | null {
  const inner = fields(value)?.value ?? value;
  return typeof inner === "number" && Number.isFinite(inner) ? inner : null;
}

function treeLines(value: unknown, depth: number, lines: { depth: number; text: string }[]): number {
  const record = fields(value);
  if (!record) return 0;
  const keys = names(record);
  for (const key of keys) {
    if (lines.length >= DISPLAY_ROWS) break;
    const child = fields(record[key]);
    const branch = child !== null && !("value" in child) && depth + 1 < TREE_DEPTH;
    lines.push({ depth, text: branch ? clipped(key) : clipped(`${key}: ${scalar(record[key])}`) });
    if (branch) treeLines(child, depth + 1, lines);
  }
  return keys.length;
}

/** 🧾️ The bounded content of a value in the declared kind; a value the kind cannot show is written as text. */
export function displayContent(kind: AppCatalogueDisplay["kind"], value: unknown): DisplayContent {
  const record = fields(value);
  const text: DisplayContent = { kind: "text", text: scalar(value) };
  if (kind === "image") {
    const src = typeof value === "string" ? value : typeof record?.src === "string" ? record.src : typeof record?.value === "string" ? record.value : "";
    if (src.length > DISPLAY_IMAGE_CHARS) return { kind: "text", text: clipped(src) };
    if (/^\s*(<\?xml[^>]*>\s*)?<svg[\s>]/.test(src)) return { kind: "image", src: `data:image/svg+xml;charset=utf-8,${encodeURIComponent(src.replace(/\p{Surrogate}/gu, "\uFFFD"))}` };
    return src.startsWith("data:image/") ? { kind: "image", src } : text;
  }
  if (kind === "color") {
    const color = typeof value === "string" ? value : typeof record?.value === "string" ? record.value : "";
    return /^#[0-9a-fA-F]{3,8}$/.test(color) ? { kind: "color", color } : text;
  }
  if (!record) return text;
  const keys = names(record);
  if (kind === "table") {
    const rows = keys.slice(0, DISPLAY_ROWS).map((key) => {
      const row = fields(record[key]);
      return [key, row?.$schema === "list" ? names(row).slice(0, DISPLAY_COLUMNS).map((column) => scalar(row[column])) : [scalar(record[key])]] as const;
    });
    return { kind: "table", keyed: record.$schema !== "list", rows, total: keys.length };
  }
  if (kind === "chart") {
    const step = Math.max(1, Math.ceil(keys.length / DISPLAY_POINTS));
    const points: number[] = [];
    for (let at = 0; at < keys.length; at += step) {
      const point = numeric(record[keys[at]!]);
      if (point === null) return displayContent("table", value);
      points.push(point);
    }
    return points.length === 0 ? text : { kind: "chart", points, total: keys.length, low: Math.min(...points), high: Math.max(...points) };
  }
  if (kind === "tree") {
    const lines: { depth: number; text: string }[] = [];
    const total = treeLines(value, 0, lines);
    return { kind: "tree", lines, total };
  }
  return text;
}

export type DisplayPlace = { readonly nodeId: string; readonly port: string; readonly level: "chip" | "panel"; readonly rect: Rect };

/** 🔭️ Where the displays of the visible nodes sit: under the node, a chip between zoom 0.6 and 0.8, a panel from there, and never over another node or another display. */
export function displayPlaces(wanted: ReadonlyMap<string, string>, boxes: readonly Box[], near: ReturnType<typeof boxIndex>, camera: Camera, size: Size): readonly DisplayPlace[] {
  if (camera.zoom < 0.6 || wanted.size === 0) return [];
  const placed: DisplayPlace[] = [];
  for (const box of near(viewRect(camera, size))) {
    if (placed.length >= DISPLAY_LIMIT) break;
    const port = wanted.get(box.id);
    if (port === undefined) continue;
    const node = screenRect(box, camera, size);
    const width = Math.min(PANEL_MAXIMUM, Math.max(PANEL_MINIMUM, node.width));
    const at = (height: number): Rect => ({ left: node.left + node.width / 2 - width / 2, top: node.top + node.height + GAP, width, height });
    const clear = (rect: Rect) =>
      !near({ left: (rect.left - size.w / 2) / camera.zoom + camera.x, top: (rect.top - size.h / 2) / camera.zoom + camera.y, width: rect.width / camera.zoom, height: rect.height / camera.zoom }).some((other) => other.id !== box.id && overlaps(screenRect(other, camera, size), rect)) &&
      !placed.some((other) => overlaps(other.rect, rect));
    const level = camera.zoom >= 0.8 && clear(at(PANEL_HEIGHT)) ? "panel" : "chip";
    const rect = at(level === "panel" ? PANEL_HEIGHT : CHIP_HEIGHT);
    if (level === "panel" || clear(rect)) placed.push({ nodeId: box.id, port, level, rect });
  }
  return placed;
}

/** 📮️ Each node's first output that has a declared display, with the value and the declaration. */
export function displayValues(displays: readonly AppCatalogueDisplay[], hostSnapshotJson: string | null | undefined, evalJson: string | null | undefined): ReadonlyMap<string, { readonly port: string; readonly value: unknown; readonly display: AppCatalogueDisplay }> {
  const found = new Map<string, { port: string; value: unknown; display: AppCatalogueDisplay }>();
  if (displays.length === 0) return found;
  try {
    const widgets = (JSON.parse(hostSnapshotJson ?? "{}") as { widgets?: readonly { id: string; neuronKind?: string }[] }).widgets ?? [];
    const evaluated = JSON.parse(evalJson ?? "{}") as Record<string, unknown>;
    const channels = ("version" in evaluated ? (evaluated.channels ?? {}) : evaluated) as Record<string, { out?: Record<string, unknown> } | undefined>;
    for (const widget of widgets) {
      for (const [port, value] of Object.entries(channels[widget.id]?.out ?? {})) {
        const display = displayFor(displays, widget.neuronKind ?? "", port, value);
        if (!display) continue;
        found.set(widget.id, { port, value, display });
        break;
      }
    }
  } catch {
    found.clear();
  }
  return found;
}
