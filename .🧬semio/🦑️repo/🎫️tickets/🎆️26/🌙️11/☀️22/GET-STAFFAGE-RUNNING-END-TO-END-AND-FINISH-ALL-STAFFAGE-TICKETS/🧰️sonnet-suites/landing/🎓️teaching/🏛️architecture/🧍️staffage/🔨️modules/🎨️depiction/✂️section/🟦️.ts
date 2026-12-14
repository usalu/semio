/** ✂️ Section views: the caption of a view ("Section A-A" / "Schnitt A-A" instead of "Front view" / "Vorderansicht") and the cut-line marker the side view shows at the plane of a sectioned front or plan view.
 *
 * The marker follows the drafting convention (ISO 128-40, DIN 6-1): a thin chain line across the object with thick ends, an arrow at each end pointing in the viewing direction, and the section letter beside each arrow.
 * It is drawn at 1:100 and larger only, where an arrow and a letter still fit beside the drawing. A front section is cut by a vertical plane across the forward axis and viewed from the front, so the line in the side elevation is vertical at `plane`
 * and the arrows point backwards (-x); a plan section is cut by a horizontal plane and viewed from above, so the line in the side elevation is horizontal at `plane` and the arrows point down. An elevation section is cut by a vertical plane along the forward axis and viewed from the right, so the line in the plan is horizontal at the lateral `plane`
 * and the arrows point to the far side (+z, up in the plan). A vertical section turned by `angleDeg` about the vertical axis ({@link ViewSection}) is marked in the plan by the same line turned with its plane: it runs along the cut across the extent of the plan, the arrows point in the turned viewing direction and the letters stand beyond its ends.
 *
 * @see ../../../🧬️schema/🟦️.ts — {@link ViewSection}
 * @see https://www.iso.org/standard/3925.html — ISO 128-40 sections and cut lines
 */
import type { AuthoredRepresentation, Language, Text, ViewSection, Viewpoint } from "../../../🧬️schema/🟦️.ts";
import { ANNOTATION_TEXT_MM } from "../../📐️units/🟦️.ts";
import type { Canvas, Ctx } from "../🧱️canvas/🟦️.ts";
import { arrowOutline, commandsOf, sub, unit, type Vec } from "../📐️geometry/🟦️.ts";
import { sinCosDeg } from "../../🦴️rig/🟦️.ts";
import { tx } from "../🖍️palette/🟦️.ts";

/** 📏️ The largest scale denominator at which the side view shows the cut-line marker (1:100 and 1:50). */
export const SECTION_MARKER_MAX_DENOMINATOR = 100;
/** 🔭️ How far the cut line reaches beyond the object, in paper millimetres. */
export const SECTION_EXTENSION_MM = 6;
/** 🪜️ The length of the thick end segments of the cut line, in paper millimetres. */
export const SECTION_END_MM = 4;
/** 👁️ The length of the viewing arrows, in paper millimetres. */
export const SECTION_ARROW_MM = 5;
const SECTION_ARROW_HEAD = { length: 2, width: 1.4 } as const;
const THIN_MM = 0.18;
const THICK_MM = 0.5;

/** 🏷️ The one name of each viewpoint in captions, sheets, viewer and validator messages (terminology R1): Side elevation / Seitenansicht, Front elevation / Vorderansicht, Plan (top view) / Draufsicht. */
export const VIEWPOINT_CAPTIONS: Readonly<Record<Viewpoint, Text>> = { elevation: tx("Side elevation", "Seitenansicht"), front: tx("Front elevation", "Vorderansicht"), plan: tx("Plan (top view)", "Draufsicht"), axonometric: tx("Axonometric view", "Axonometrie") };

/** 🗂️ The one name of a cut: Section / Schnitt for the side and the front elevation, Plan section / Grundriss-Schnitt for the plan. */
export const SECTION_CAPTIONS: Readonly<Record<"elevation" | "front" | "plan", Text>> = { elevation: tx("Section", "Schnitt"), front: tx("Section", "Schnitt"), plan: tx("Plan section", "Grundriss-Schnitt") };

/** 📷️ The caption of a viewpoint: "Section A-A" / "Schnitt A-A" for a side or front cut and "Plan section B-B" / "Grundriss-Schnitt B-B" for a plan cut, else "Side elevation", "Front elevation" or "Plan (top view)" (Seitenansicht, Vorderansicht, Draufsicht). */
export function viewpointCaption(viewpoint: Viewpoint, section: ViewSection | undefined, language: Language): string {
  if (section === undefined) return VIEWPOINT_CAPTIONS[viewpoint][language];
  return `${SECTION_CAPTIONS[viewpoint === "axonometric" ? "front" : viewpoint][language]} ${section.label[language]}`;
}

/** 🎥️ The section a representation declares for a viewpoint (`undefined` for the axonometric view, which is derived from the volume and never cut, and for plain views). */
export function sectionOf(representation: AuthoredRepresentation | undefined, viewpoint: Viewpoint): ViewSection | undefined {
  return viewpoint === "axonometric" ? undefined : representation?.sections?.[viewpoint];
}

/** 🔠️ The letters at the two ends of a section label: "A-A" gives A and A, a single "B" gives B at both ends. */
export function sectionLetters(label: string): readonly [string, string] {
  const parts = label.split(/[-–]/u).filter((part) => part !== "");
  return [parts[0] ?? label, parts[1] ?? parts[0] ?? label];
}

/** 📐️ The cut-line marker in paper millimetres relative to the model origin, y down: the thin line, the thick end segments, the arrow polygons and the letter positions. */
export type SectionMarker = { readonly line: readonly [Vec, Vec]; readonly ends: readonly [readonly [Vec, Vec], readonly [Vec, Vec]]; readonly arrows: readonly [readonly [Vec, Vec], readonly [Vec, Vec]]; readonly letters: readonly [{ readonly at: Vec; readonly anchor: "start" | "middle" | "end" }, { readonly at: Vec; readonly anchor: "start" | "middle" | "end" }] };

type Bounds = { readonly minX: number; readonly maxX: number; readonly minY: number; readonly maxY: number };

/** 🧲️ The stretch `[from, to]` of the line `origin + s · direction` (metres, paper up) inside `bounds`; for a line that misses them, the stretch their corners project to. */
export function chordIn(origin: Vec, direction: Vec, bounds: Bounds): readonly [number, number] {
  let from = -Infinity;
  let to = Infinity;
  for (const [o, d, low, high] of [[origin.x, direction.x, bounds.minX, bounds.maxX], [origin.y, direction.y, bounds.minY, bounds.maxY]] as const) {
    if (d === 0) {
      if (o < low || o > high) from = Infinity;
      continue;
    }
    from = Math.max(from, Math.min((low - o) / d, (high - o) / d));
    to = Math.min(to, Math.max((low - o) / d, (high - o) / d));
  }
  if (from <= to) return [from, to];
  const along = [bounds.minX, bounds.maxX].flatMap((x) => [bounds.minY, bounds.maxY].map((y) => (x - origin.x) * direction.x + (y - origin.y) * direction.y));
  return [Math.min(...along), Math.max(...along)];
}

function turnedMarker(viewpoint: "elevation" | "front", plane: number, angleDeg: number, k: number, bounds: Bounds): SectionMarker {
  const { sin, cos } = sinCosDeg(angleDeg);
  const [origin, direction, viewing] = viewpoint === "elevation" ? [{ x: -sin * plane, y: cos * plane }, { x: cos, y: sin }, { x: -sin, y: cos }] : [{ x: cos * plane, y: sin * plane }, { x: sin, y: -cos }, { x: -cos, y: -sin }];
  const [from, to] = chordIn(origin, direction, bounds);
  const along = { x: direction.x, y: -direction.y };
  const at = (s: number, mm: number): Vec => ({ x: (origin.x + s * direction.x) * k + mm * along.x, y: -(origin.y + s * direction.y) * k + mm * along.y });
  const [a, b] = [at(from, -SECTION_EXTENSION_MM), at(to, SECTION_EXTENSION_MM)];
  const tip = (tail: Vec): Vec => ({ x: tail.x + viewing.x * SECTION_ARROW_MM, y: tail.y - viewing.y * SECTION_ARROW_MM });
  const letter = (s: number, mm: number): { readonly at: Vec; readonly anchor: "middle" } => ({ at: { x: at(s, mm).x, y: at(s, mm).y + ANNOTATION_TEXT_MM * 0.35 }, anchor: "middle" });
  const beyond = SECTION_EXTENSION_MM + 1.5 + ANNOTATION_TEXT_MM * 0.5;
  return { line: [a, b], ends: [[a, at(from, SECTION_END_MM - SECTION_EXTENSION_MM)], [at(to, SECTION_EXTENSION_MM - SECTION_END_MM), b]], arrows: [[a, tip(a)], [b, tip(b)]], letters: [letter(from, -beyond), letter(to, beyond)] };
}

/** 🌟️ Places the cut-line marker of a section of `viewpoint` ("elevation", "front" or "plan") for the extent `bounds` (metres) of the view that carries it (the side elevation for a front or plan section, the plan for an elevation section) at `k` paper millimetres per metre. A side or front section turned by `angleDeg` (not 0) is placed in the plan that carries it: the line runs along the turned cut across `bounds`, a side section from its low to its high forward end, a front section from its left to its right end as the plan shows them at 0°. */
export function sectionMarker(viewpoint: "elevation" | "front" | "plan", plane: number, k: number, bounds: Bounds, angleDeg = 0): SectionMarker {
  if (angleDeg !== 0 && viewpoint !== "plan") return turnedMarker(viewpoint, plane, angleDeg, k, bounds);
  if (viewpoint === "front") {
    const x = plane * k;
    const top = -bounds.maxY * k - SECTION_EXTENSION_MM;
    const bottom = -bounds.minY * k + SECTION_EXTENSION_MM;
    return {
      line: [{ x, y: top }, { x, y: bottom }],
      ends: [[{ x, y: top }, { x, y: top + SECTION_END_MM }], [{ x, y: bottom - SECTION_END_MM }, { x, y: bottom }]],
      arrows: [[{ x, y: top }, { x: x - SECTION_ARROW_MM, y: top }], [{ x, y: bottom }, { x: x - SECTION_ARROW_MM, y: bottom }]],
      letters: [{ at: { x, y: top - 1.2 }, anchor: "middle" }, { at: { x, y: bottom + ANNOTATION_TEXT_MM + 0.7 }, anchor: "middle" }],
    };
  }
  const y = -plane * k;
  const sign = viewpoint === "elevation" ? -1 : 1;
  const left = bounds.minX * k - SECTION_EXTENSION_MM;
  const right = bounds.maxX * k + SECTION_EXTENSION_MM;
  return {
    line: [{ x: left, y }, { x: right, y }],
    ends: [[{ x: left, y }, { x: left + SECTION_END_MM, y }], [{ x: right - SECTION_END_MM, y }, { x: right, y }]],
    arrows: [[{ x: left, y }, { x: left, y: y + sign * SECTION_ARROW_MM }], [{ x: right, y }, { x: right, y: y + sign * SECTION_ARROW_MM }]],
    letters: [{ at: { x: left - 1.5, y: y + ANNOTATION_TEXT_MM * 0.35 }, anchor: "end" }, { at: { x: right + 1.5, y: y + ANNOTATION_TEXT_MM * 0.35 }, anchor: "start" }],
  };
}

/** 🔄️ The marker with its viewing arrows turned round, for a section that retains the near half (`retained: "near"`). */
export function nearMarker(marker: SectionMarker): SectionMarker {
  const turned = (tail: Vec, head: Vec): readonly [Vec, Vec] => [tail, { x: 2 * tail.x - head.x, y: 2 * tail.y - head.y }];
  return { ...marker, arrows: [turned(...marker.arrows[0]), turned(...marker.arrows[1])] };
}

/** ✏️ Draws one cut-line marker into the annotations layer under the item ids `<id>:line`, `:end-n`, `:arrow-n` and `:letter-n`; the letters are those of `section.label` in the language of the drawing; `near` turns the viewing arrows round (the section retains the near half). */
export function drawSectionMarker(canvas: Canvas, ctx: Ctx, id: string, viewpoint: "elevation" | "front" | "plan", section: ViewSection, bounds: Parameters<typeof sectionMarker>[3], near = false): void {
  const ink = ctx.colours.ink;
  const placed = sectionMarker(viewpoint, section.plane, ctx.k, bounds, section.angleDeg);
  const marker = near ? nearMarker(placed) : placed;
  canvas.path("annotations", `${id}:line`, commandsOf([...marker.line], false), { stroke: { color: ink, widthMm: THIN_MM, cap: "butt" } });
  marker.ends.forEach((end, i) => canvas.path("annotations", `${id}:end-${i}`, commandsOf([...end], false), { stroke: { color: ink, widthMm: THICK_MM, cap: "butt" } }));
  marker.arrows.forEach(([tail, head], i) => canvas.path("annotations", `${id}:arrow-${i}`, commandsOf(arrowOutline(head, unit(sub(head, tail)), SECTION_ARROW_MM, 0.3, SECTION_ARROW_HEAD.length, SECTION_ARROW_HEAD.width), true), { stroke: { color: ink, widthMm: 0.05, join: "miter" }, fill: { color: ink } }));
  const letters = sectionLetters(section.label[ctx.language]);
  marker.letters.forEach((letter, i) => canvas.text("annotations", `${id}:letter-${i}`, letter.at, letters[i]!, ANNOTATION_TEXT_MM, ink, { anchor: letter.anchor, weight: "bold" }));
}

/** 📤️ Draws the cut-line markers of the sections a representation declares into the annotations layer of the view that carries them: the front and plan sections in the side elevation, the elevation section in the plan. */
export function drawSectionMarkers(canvas: Canvas, ctx: Ctx, sections: NonNullable<AuthoredRepresentation["sections"]>, bounds: Parameters<typeof sectionMarker>[3], host: "elevation" | "plan" = "elevation"): void {
  for (const viewpoint of host === "elevation" ? (["front", "plan"] as const) : (["elevation"] as const)) {
    const section = sections[viewpoint];
    if (section !== undefined) drawSectionMarker(canvas, ctx, `section:${viewpoint}`, viewpoint, section, bounds);
  }
}
