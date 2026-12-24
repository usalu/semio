/** 🖼️ The display model an interaction state resolves to: display items, their typed live values and the formatting of those values by quantity and language. */
import type { Vec3 } from "@semio-tech/framework/3d";
import { finiteOrNull, vec3OrNull } from "@semio-tech/s-spatial-kernel-ts/geometry/expressions";
import type { DisplayQuantity, DisplayTone } from "@semio-tech/s-spatial-kernel-ts/geometry/interaction-spec";
import { type LabelLocale, type LabelTerminology, type LocalizedLabel, localizedLabel, resolveLocalizedLabel } from "@semio-tech/s-spatial-kernel-ts/geometry/localized-label";

/** 🖼️ Resolved display primitive for renderer adapters. */
export interface DisplayItem {
  readonly kind: string;
  readonly id: string;
  readonly role?: string;
  readonly params?: Record<string, unknown>;
}

/** 🖼️ Renderer-neutral snapshot slice consumed by `@semio-tech/cad-js/renderer`. */
export interface DisplayModel {
  readonly prompt?: string;
  readonly items: readonly DisplayItem[];
}

/** 🗣️ A `plain` value written in every language. */
export interface PlainText {
  readonly en: string;
  readonly de: string;
}

/** 🗣️ A `plain` value in words, the same in every language or one text for each, or `null`. */
export function plainTextOrNull(raw: unknown): string | PlainText | null {
  if (typeof raw === "string") return raw;
  const { en, de } = (raw ?? {}) as { en?: unknown; de?: unknown };
  return typeof en === "string" && typeof de === "string" ? { en, de } : null;
}

/** 🔮️ What a session is told about the result of its commit, by whoever has an exact kernel: the members of the path root `result`, and the edges of the last result that was built. */
export interface LiveResult {
  readonly value: Readonly<Record<string, unknown>>;
  readonly lines?: readonly (readonly [Vec3, Vec3])[];
}

/** ⏳️ The result of a session nobody has told anything yet. */
export const COMPUTING_RESULT: LiveResult = { value: { status: "computing", progress: 0 } };

/** 🔢️ One resolved live value. */
export interface DisplayValue {
  readonly value: number | boolean | string | PlainText;
  readonly quantity: DisplayQuantity;
  readonly precision?: number;
}

/** 🧾️ One resolved row of the live information panel. */
export interface DisplayReadoutRow extends DisplayValue {
  readonly id: string;
  readonly label: LocalizedLabel;
  readonly tone?: DisplayTone;
}

/** 📦️ One box or round part of a `parts` preview or construct commit: minimum corner before the yaw about it. */
export interface BoxPart {
  readonly origin: Vec3;
  readonly extent: Vec3;
  readonly yaw: number;
  /** ⭕️ An upright cylinder of diameter `extent[0]` through the middle of the footprint; absent is a box. */
  readonly shape?: "cylinder";
  /** 📈️ Height the far edge along the local depth is lifted by, metres. */
  readonly rise?: number;
  /** ✂️ Shifts of the far edge's two ends along the width, metres: a vertical trapezoid prism. */
  readonly mitre?: readonly [number, number];
  readonly typology?: string;
  readonly label?: unknown;
}

function mitreOrNull(raw: unknown): readonly [number, number] | null {
  if (raw === undefined || raw === null) return [0, 0];
  if (!Array.isArray(raw) || raw.length !== 2) return null;
  const [start, end] = [finiteOrNull(raw[0]), finiteOrNull(raw[1])];
  return start === null || end === null ? null : [start, end];
}

/** 📏️ A part with a side up to this long, in metres, encloses nothing. */
/** 🔺️ Ear clipping of a simple planar polygon in any plane: index triples into the outline, covering its area once. */
export function triangulateOutline(outline: readonly Vec3[]): number[] {
  const normal = [0, 0, 0];
  outline.forEach((a, i) => {
    const b = outline[(i + 1) % outline.length]!;
    for (let axis = 0; axis < 3; axis++) normal[axis]! += (a[(axis + 1) % 3]! - b[(axis + 1) % 3]!) * (a[(axis + 2) % 3]! + b[(axis + 2) % 3]!);
  });
  const drop = normal.map(Math.abs).indexOf(Math.max(...normal.map(Math.abs)));
  const flat = outline.map((p) => [p[(drop + 1) % 3]!, p[(drop + 2) % 3]!] as const);
  const turn = (a: number, b: number, c: number) => ((flat[b]![0] - flat[a]![0]) * (flat[c]![1] - flat[a]![1]) - (flat[b]![1] - flat[a]![1]) * (flat[c]![0] - flat[a]![0])) * Math.sign(normal[drop]!);
  const left = outline.map((_, i) => i);
  const triangles: number[] = [];
  while (left.length >= 3) {
    const ear = left.findIndex((b, at) => {
      const a = left[(at + left.length - 1) % left.length]!;
      const c = left[(at + 1) % left.length]!;
      return turn(a, b, c) > 0 && left.every((p) => p === a || p === b || p === c || turn(a, b, p) < 0 || turn(b, c, p) < 0 || turn(c, a, p) < 0);
    });
    if (ear < 0) break;
    triangles.push(left[(ear + left.length - 1) % left.length]!, left[ear]!, left[(ear + 1) % left.length]!);
    left.splice(ear, 1);
  }
  return triangles;
}

const PART_SIDE_LIMIT = 1e-6;

/** ⭕️ Whether the operands of a part describe what its `shape` names; a cylinder is upright and as wide as it is deep. */
function shapeAdmits(shape: unknown, extent: Vec3, rise: number, mitre: readonly [number, number]): boolean {
  if (shape === "box") return true;
  return shape === "cylinder" && Math.abs(extent[0] - extent[1]) <= PART_SIDE_LIMIT && rise === 0 && mitre[0] === 0 && mitre[1] === 0;
}

/** 📦️ Admits a non-empty list of boxes with positive extents, or `null`; a common `height` replaces every part's own. */
export function parseBoxParts(raw: unknown, height?: number): readonly BoxPart[] | null {
  if (!Array.isArray(raw) || raw.length === 0) return null;
  const out: BoxPart[] = [];
  for (const entry of raw) {
    if (!entry || typeof entry !== "object") return null;
    const row = entry as Record<string, unknown>;
    const origin = vec3OrNull(row.origin);
    const own = vec3OrNull(row.extent);
    const extent: Vec3 | null = own && height !== undefined ? [own[0], own[1], height] : own;
    const yaw = row.yaw === undefined ? 0 : finiteOrNull(row.yaw);
    const rise = row.rise === undefined || row.rise === null ? 0 : finiteOrNull(row.rise);
    const mitre = mitreOrNull(row.mitre);
    const shape = row.shape ?? "box";
    if (!origin || !extent || yaw === null || rise === null || !mitre || extent.some((side) => side <= PART_SIDE_LIMIT) || extent[0] + mitre[1] - mitre[0] <= PART_SIDE_LIMIT || !shapeAdmits(shape, extent, rise, mitre)) return null;
    out.push({
      origin,
      extent,
      yaw,
      ...(shape === "cylinder" ? { shape } : {}),
      ...(rise === 0 ? {} : { rise }),
      ...(mitre[0] === 0 && mitre[1] === 0 ? {} : { mitre }),
      ...(typeof row.typology === "string" && row.typology.length > 0 ? { typology: row.typology } : {}),
      ...(row.label === undefined || row.label === null ? {} : { label: row.label }),
    });
  }
  return out;
}

const DEFAULT_PRECISION: Readonly<Record<DisplayQuantity, number>> = { length: 2, angle: 1, area: 2, volume: 2, count: 0, slope: 1, ratio: 2, energy: 0, plain: 2 };
const UNIT: Readonly<Record<DisplayQuantity, string>> = { length: " m", angle: "°", area: " m²", volume: " m³", count: "", slope: " %", ratio: "", energy: " kWh", plain: "" };
const SCALE: Partial<Readonly<Record<DisplayQuantity, number>>> = { angle: 180 / Math.PI, slope: 100 };

function roundHalfEven(value: number, digits: number): string {
  const [whole, fraction = ""] = Math.abs(value).toFixed(100).split(".") as [string, string?];
  const kept = BigInt(whole + fraction.slice(0, digits));
  const rest = fraction.slice(digits);
  const half = "5".padEnd(rest.length, "0");
  const units = String(kept + (rest > half || (rest === half && kept % 2n === 1n) ? 1n : 0n)).padStart(digits + 1, "0");
  const text = digits === 0 ? units : `${units.slice(0, -digits)}.${units.slice(-digits)}`;
  return value < 0 && /[1-9]/.test(text) ? `-${text}` : text;
}

/** 🔢️ A value in SI base units (radians, rise over run) as the text of its quantity in one language; a rule check reads as a mark and a text is taken in that language. */
export function formatQuantity(value: DisplayValue["value"], quantity: DisplayQuantity, locale: LabelLocale, precision?: number): string {
  if (typeof value === "object") return value[locale];
  if (typeof value === "string") return value;
  if (typeof value === "boolean") return value ? "✓" : "✗";
  const text = roundHalfEven(value * (SCALE[quantity] ?? 1), precision ?? DEFAULT_PRECISION[quantity]);
  return `${locale === "de" ? text.replace(".", ",") : text}${UNIT[quantity]}`;
}

/** 🔖️ The text of one numbered tag: a whole number without decimals, another with two. */
export function formatMarker(value: number, locale: LabelLocale): string {
  return formatQuantity(value, Number.isInteger(value) ? "count" : "plain", locale);
}

/** 🧊️ The eight corners of a part: footprint order (0,0) (w,0) (w,d) (0,d), bottom then top; the far edge is lifted by `rise` and its ends shifted along the width by `mitre`. */
export function boxPartCorners(part: BoxPart): readonly Vec3[] {
  const [cos, sin] = [Math.cos(part.yaw), Math.sin(part.yaw)];
  const [width, depth, height] = part.extent;
  const [start, end] = part.mitre ?? [0, 0];
  return [0, height].flatMap((w) =>
    ([[0, 0], [width, 0], [width + end, depth], [start, depth]] as const).map(([u, v]): Vec3 => [part.origin[0] + u * cos - v * sin, part.origin[1] + u * sin + v * cos, part.origin[2] + w + ((part.rise ?? 0) * v) / depth]),
  );
}

/** ⭕️ The upright axis of a round part: centre of its base, radius and height. */
export function roundPartAxis(part: BoxPart): { readonly base: Vec3; readonly radius: number; readonly height: number } {
  const radius = part.extent[0] / 2;
  const [cos, sin] = [Math.cos(part.yaw), Math.sin(part.yaw)];
  return { base: [part.origin[0] + radius * (cos - sin), part.origin[1] + radius * (sin + cos), part.origin[2]], radius, height: part.extent[2] };
}

/** 📦️ The exact volume of a part: its cylinder, or the trapezoid footprint times its height; `rise` shears without changing it. */
export function boxPartVolume(part: BoxPart): number {
  if (part.shape === "cylinder") return Math.PI * (part.extent[0] / 2) ** 2 * part.extent[2];
  const [start, end] = part.mitre ?? [0, 0];
  return (part.extent[0] + (end - start) / 2) * part.extent[1] * part.extent[2];
}

/** 📏️ The vector a dimension line is shifted by: given directly, or as metres to the left of `from`→`to` in plan. */
export function dimensionOffset(offset: number | Vec3, from: Vec3, to: Vec3): Vec3 {
  if (typeof offset !== "number") return offset;
  const [dx, dy] = [to[0] - from[0], to[1] - from[1]];
  const length = Math.hypot(dx, dy);
  return length === 0 ? [offset, 0, 0] : [(-dy / length) * offset, (dx / length) * offset, 0];
}

/** 🔤️ The text of a label with every `{name}` replaced by its formatted live value. */
export function formatDisplayText(label: LocalizedLabel, values: Readonly<Record<string, DisplayValue>> | undefined, terminology: LabelTerminology, locale: LabelLocale): string {
  return resolveLocalizedLabel(label, terminology, locale).replace(/\{([A-Za-z0-9_]+)\}/g, (placeholder, name: string) => {
    const entry = values?.[name];
    return entry ? formatQuantity(entry.value, entry.quantity, locale, entry.precision) : placeholder;
  });
}

/** 🚦️ The words and sign that state a tone, so colour is never its only carrier; neutral has none. */
export const DISPLAY_TONE_NOTES: Readonly<Record<Exclude<DisplayTone, "neutral">, { readonly sign: string; readonly label: LocalizedLabel }>> = {
  good: { sign: "✓", label: localizedLabel("OK", "In Ordnung") },
  warning: { sign: "⚠", label: localizedLabel("Warning", "Warnung") },
  error: { sign: "✕", label: localizedLabel("Error", "Fehler") },
};

/** 🗣️ `text` prefixed by the sign and word of its tone. */
export function formatToned(text: string, tone: DisplayTone | undefined, terminology: LabelTerminology, locale: LabelLocale): string {
  if (!tone || tone === "neutral") return text;
  const note = DISPLAY_TONE_NOTES[tone];
  return `${note.sign} ${resolveLocalizedLabel(note.label, terminology, locale)}: ${text}`;
}
