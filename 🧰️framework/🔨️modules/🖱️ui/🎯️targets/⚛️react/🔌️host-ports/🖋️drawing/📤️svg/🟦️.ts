/** 📤️ Writes a finished drawing as layered SVG text, see https://www.w3.org/TR/SVG11/paths.html. */
import type { TargetLayer } from "../🗂️layers/🟦️.ts";
import type { Paint } from "../🎨️paint/🟦️.ts";
import type { Slices } from "../⏱️slices/🟦️.ts";

export type Point2 = readonly [number, number];

/** 🗃️ The sections of a drawing, in document order. */
export const ICON_DRAWING_SECTIONS = ["background", "fills", "section-fills", "section-hatch", "hidden-lines", "visible-lines", "outline-lines", "section-lines"] as const;
export type IconDrawingSection = (typeof ICON_DRAWING_SECTIONS)[number];
export type LineSection = Extract<IconDrawingSection, `${string}-lines`>;

/** 🟩️ The loops of one paint of one target layer; `depth` -1 is a seam backing, 0 is opaque, higher values are transparent sheets from far to near. */
export interface FillPath {
  readonly target: number;
  readonly paint: Paint;
  readonly depth: number;
  readonly loops: Point2[][];
}

/** 🧱️ The cut face of one body, or with `hatch` the hatch segments of one colour. */
export interface SectionPath {
  readonly target: number;
  readonly paint: Paint;
  readonly loops: Point2[][];
}

/** 〰️ One cleaned chain. */
export interface Chain {
  readonly points: Point2[];
  readonly closed: boolean;
}

/** 🖊️ Stroke of one line section. */
export interface LineStyle {
  readonly color: string;
  readonly width: number;
  readonly dashed: boolean;
}

export interface Picture {
  readonly width: number;
  readonly height: number;
  /** 📐️ The sheet size the pixel `viewBox` is printed at. */
  readonly millimetres: readonly [number, number];
  readonly targets: readonly TargetLayer[];
  readonly grouped: boolean;
  readonly background?: Paint;
  readonly fills: readonly FillPath[];
  readonly fillOpacity?: number;
  readonly caps: readonly SectionPath[];
  readonly hatches: readonly SectionPath[];
  readonly hatchWidth: number;
  readonly lines: readonly { readonly section: LineSection; readonly style: LineStyle; readonly chains: readonly (readonly Chain[])[] }[];
  readonly easing: number;
}

const XML_ATTRIBUTE_ENTITIES: Readonly<Record<string, string>> = {
  "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "\t": "&#x9;", "\n": "&#xA;", "\r": "&#xD;",
};
const escape = (value: string) => value.replace(/[&<>"\t\n\r\u0000-\u0008\u000b\u000c\u000e-\u001f\ud800-\udfff\ufffe\uffff]/gu,
  character => XML_ATTRIBUTE_ENTITIES[character] ?? "\uFFFD");
const attributes = (values: Record<string, string | number | undefined>) =>
  Object.entries(values).map(([name, value]) => (value === undefined ? "" : ` ${name}="${typeof value === "string" ? escape(value) : value}"`)).join("");
const element = (name: string, values: Record<string, string | number | undefined>, body = "") =>
  `<${name}${attributes(values)}${body ? `>${body}</${name}>` : "/>"}`;

const FRACTIONS = Array.from({ length: 1000 }, (_, thousandths) => (thousandths ? `.${String(thousandths).padStart(3, "0").replace(/0+$/, "")}` : ""));

/** 🔢️ At most three decimals, without a negative zero; put together from integers, which is twice as fast as printing the quotient. */
export function coordinate(value: number): string {
  const thousandths = Math.round(value * 1000), size = Math.abs(thousandths);
  if (!(size < 1e15)) return String(thousandths / 1000 || 0);
  const rest = size % 1000;
  return (thousandths < 0 ? "-" : "") + (size - rest) / 1000 + FRACTIONS[rest];
}

const at = (point: Point2) => `${coordinate(point[0])},${coordinate(point[1])}`;

function loopData(loop: readonly Point2[]): string {
  let data = `M${at(loop[0]!)}`;
  for (let index = 1; index < loop.length; index++) data += `L${at(loop[index]!)}`;
  return `${data}Z`;
}

/** 🧶️ The markup of many items, written in slices. */
async function joined<T>(items: Iterable<T>, write: (item: T) => string, slices: Slices): Promise<string> {
  let text = "";
  for (const item of items) {
    if (slices.due()) await slices.pause();
    text += write(item);
  }
  return text;
}

/** 🪢️ Path data of one chain, with corners rounded by `radius` pixels. */
export function chainData({ points, closed }: Chain, radius: number): string {
  const count = points.length;
  const corner = (index: number) => {
    const vertex = points[index]!;
    if (radius <= 0 || (!closed && (index === 0 || index === count - 1))) return { entry: vertex, vertex, exit: vertex, round: false };
    const before = points[(index + count - 1) % count]!, after = points[(index + 1) % count]!;
    const ax = before[0] - vertex[0], ay = before[1] - vertex[1], bx = after[0] - vertex[0], by = after[1] - vertex[1];
    const a = Math.hypot(ax, ay), b = Math.hypot(bx, by);
    if (Math.abs(ax * by - ay * bx) <= 1e-5 * a * b) return { entry: vertex, vertex, exit: vertex, round: false };
    const trim = Math.min(radius, a / 2, b / 2);
    const entry: Point2 = [vertex[0] + (ax * trim) / a, vertex[1] + (ay * trim) / a];
    const exit: Point2 = [vertex[0] + (bx * trim) / b, vertex[1] + (by * trim) / b];
    return { entry, vertex, exit, round: true };
  };
  const through = ({ entry, vertex, exit, round }: ReturnType<typeof corner>) => (round ? `L${at(entry)}Q${at(vertex)} ${at(exit)}` : `L${at(vertex)}`);
  const first = corner(0);
  let data = `M${at(first.exit)}`;
  for (let index = 1; index < count; index++) data += through(corner(index));
  if (!closed) return data;
  return `${data}${first.round ? through(first) : ""}Z`;
}

function layerGroup(picture: Picture, section: IconDrawingSection, target: number, body: string, style: Record<string, string | number | undefined> = {}): string {
  const { name } = picture.targets[target]!;
  return element("g", { id: `${section}-layer-${target}`, "inkscape:groupmode": "layer", "inkscape:label": name, "data-layer": name, ...style }, body);
}

async function fillSection(picture: Picture, slices: Slices): Promise<string> {
  const bodies = picture.targets.map(() => "");
  const ordered = [...picture.fills].sort((a, b) => a.depth - b.depth || (a.depth < 0 ? 0 : a.paint.color < b.paint.color ? -1 : a.paint.color > b.paint.color ? 1 : a.paint.opacity - b.paint.opacity));
  for (const { target, paint, loops, depth } of ordered) {
    bodies[target] += element("path", { d: await joined(loops, loopData, slices), fill: paint.color, "fill-opacity": paint.opacity < 1 ? Number(paint.opacity.toFixed(6)) : undefined, "fill-rule": "evenodd", "data-role": depth < 0 ? "backing" : undefined });
  }
  const content = bodies.map((body, target) => (!body || !picture.grouped ? body : layerGroup(picture, "fills", target, body))).join("");
  return content && element("g", { id: "fills", opacity: picture.fillOpacity }, content);
}

async function capSection(picture: Picture, section: "section-fills" | "section-hatch", paths: readonly SectionPath[], path: (entry: SectionPath) => Promise<string>, style: Record<string, string | number | undefined>): Promise<string> {
  const bodies = picture.targets.map(() => "");
  for (const entry of paths) {
    const markup = await path(entry);
    bodies[entry.target] += markup;
  }
  const content = bodies.map((body, target) => (!body || !picture.grouped ? body : layerGroup(picture, section, target, body))).join("");
  return content && element("g", { id: section, ...style }, content);
}

async function caps(picture: Picture, slices: Slices): Promise<string> {
  const fills = await capSection(picture, "section-fills", picture.caps, async ({ paint, loops }) => element("path", { d: await joined(loops, loopData, slices), fill: paint.color, "fill-opacity": paint.opacity < 1 ? Number(paint.opacity.toFixed(6)) : undefined, "fill-rule": "evenodd" }), {});
  const hatch = await capSection(picture, "section-hatch", picture.hatches, async ({ paint, loops }) => element("path", { d: await joined(loops, ([from, to]) => `M${at(from!)}L${at(to!)}`, slices), stroke: paint.color, "stroke-opacity": paint.opacity < 1 ? Number(paint.opacity.toFixed(6)) : undefined }), { fill: "none", "stroke-width": picture.hatchWidth });
  return fills + hatch;
}

async function lineSection(picture: Picture, { section, style, chains }: Picture["lines"][number], slices: Slices): Promise<string> {
  const dash = (width: number) => (style.dashed ? `${width * 4} ${width * 3}` : undefined);
  let content = "";
  for (const [target, list] of chains.entries()) {
    if (!list.length) continue;
    const path = element("path", { d: await joined(list, (chain) => chainData(chain, picture.easing), slices) });
    const { color, width } = picture.targets[target]!;
    const own = style.dashed || section === "section-lines" ? {} : { stroke: color, "stroke-width": width };
    content += picture.grouped ? layerGroup(picture, section, target, path, own) : path;
  }
  if (!content) return "";
  const single = !picture.grouped && !style.dashed && section !== "section-lines" ? picture.targets[0] : undefined;
  const width = single?.width ?? style.width;
  return element("g", { id: section, fill: "none", stroke: single?.color ?? style.color, "stroke-width": width, "stroke-linecap": "round", "stroke-linejoin": "round", "stroke-dasharray": dash(width) }, content);
}

/** 🖼️ The SVG document: background, fills, cut faces and their hatch, then hidden, visible, outline and section lines. */
export async function writeSvg(picture: Picture, slices: Slices): Promise<string> {
  const { width, height, background } = picture;
  let body = "";
  if (background) {
    body += element("g", { id: "background" }, element("rect", { x: -width / 2, y: -height / 2, width, height, fill: background.color, "fill-opacity": background.opacity < 1 ? Number(background.opacity.toFixed(6)) : undefined }));
  }
  body += await fillSection(picture, slices);
  body += await caps(picture, slices);
  for (const lines of picture.lines) body += await lineSection(picture, lines, slices);
  return element("svg", { xmlns: "http://www.w3.org/2000/svg", "xmlns:inkscape": "http://www.inkscape.org/namespaces/inkscape", version: "1.1", width: `${coordinate(picture.millimetres[0])}mm`, height: `${coordinate(picture.millimetres[1])}mm`, viewBox: `${-width / 2} ${-height / 2} ${width} ${height}` }, body);
}
