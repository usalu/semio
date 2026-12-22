/** 📤️ Writes a finished drawing as layered SVG text, see https://www.w3.org/TR/SVG11/paths.html. */
import type { TargetLayer } from "../🗂️layers/🟦️.ts";
import type { Paint } from "../🎨️paint/🟦️.ts";

export type Point2 = readonly [number, number];

/** 🗃️ The sections of a drawing, in document order. */
export const ICON_DRAWING_SECTIONS = ["background", "fills", "hidden-lines", "visible-lines", "outline-lines"] as const;
export type IconDrawingSection = (typeof ICON_DRAWING_SECTIONS)[number];
export type LineSection = Extract<IconDrawingSection, `${string}-lines`>;

/** 🟩️ The loops of one paint of one target layer; `depth` 0 is opaque, higher values are transparent sheets from far to near. */
export interface FillPath {
  readonly target: number;
  readonly paint: Paint;
  readonly depth: number;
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
  readonly targets: readonly TargetLayer[];
  readonly grouped: boolean;
  readonly background?: Paint;
  readonly fills: readonly FillPath[];
  readonly fillOpacity?: number;
  readonly lines: readonly { readonly section: LineSection; readonly style: LineStyle; readonly chains: readonly (readonly Chain[])[] }[];
  readonly easing: number;
}

const escape = (value: string) => value.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");
const attributes = (values: Record<string, string | number | undefined>) =>
  Object.entries(values).map(([name, value]) => (value === undefined ? "" : ` ${name}="${typeof value === "string" ? escape(value) : value}"`)).join("");
const element = (name: string, values: Record<string, string | number | undefined>, body = "") =>
  `<${name}${attributes(values)}${body ? `>${body}</${name}>` : "/>"}`;

/** 🔢️ At most three decimals, without a negative zero. */
export function coordinate(value: number): string {
  return String(Math.round(value * 1000) / 1000 || 0);
}

const at = (point: Point2) => `${coordinate(point[0])},${coordinate(point[1])}`;

function loopData(loop: readonly Point2[]): string {
  let data = `M${at(loop[0]!)}`;
  for (let index = 1; index < loop.length; index++) data += `L${at(loop[index]!)}`;
  return `${data}Z`;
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

function fillSection(picture: Picture): string {
  const bodies = picture.targets.map(() => "");
  const ordered = [...picture.fills].sort((a, b) => a.depth - b.depth || (a.paint.color < b.paint.color ? -1 : a.paint.color > b.paint.color ? 1 : a.paint.opacity - b.paint.opacity));
  for (const { target, paint, loops } of ordered) {
    bodies[target] += element("path", { d: loops.map(loopData).join(""), fill: paint.color, "fill-opacity": paint.opacity < 1 ? Number(paint.opacity.toFixed(6)) : undefined, "fill-rule": "evenodd" });
  }
  const content = bodies.map((body, target) => (!body || !picture.grouped ? body : layerGroup(picture, "fills", target, body))).join("");
  return content && element("g", { id: "fills", opacity: picture.fillOpacity }, content);
}

function lineSection(picture: Picture, { section, style, chains }: Picture["lines"][number]): string {
  const dash = (width: number) => (style.dashed ? `${width * 4} ${width * 3}` : undefined);
  const content = chains.map((list, target) => {
    if (!list.length) return "";
    const path = element("path", { d: list.map((chain) => chainData(chain, picture.easing)).join("") });
    if (!picture.grouped) return path;
    const { color, width } = picture.targets[target]!;
    const own = style.dashed ? {} : { stroke: color, "stroke-width": width };
    return layerGroup(picture, section, target, path, own);
  }).join("");
  if (!content) return "";
  const single = !picture.grouped && !style.dashed ? picture.targets[0] : undefined;
  const width = single?.width ?? style.width;
  return element("g", { id: section, fill: "none", stroke: single?.color ?? style.color, "stroke-width": width, "stroke-linecap": "round", "stroke-linejoin": "round", "stroke-dasharray": dash(width) }, content);
}

/** 🖼️ The SVG document: background, fills, then hidden, visible and outline lines. */
export function writeSvg(picture: Picture): string {
  const { width, height, background } = picture;
  let body = "";
  if (background) {
    body += element("g", { id: "background" }, element("rect", { x: -width / 2, y: -height / 2, width, height, fill: background.color, "fill-opacity": background.opacity < 1 ? Number(background.opacity.toFixed(6)) : undefined }));
  }
  body += fillSection(picture);
  for (const lines of picture.lines) body += lineSection(picture, lines);
  return element("svg", { xmlns: "http://www.w3.org/2000/svg", "xmlns:inkscape": "http://www.inkscape.org/namespaces/inkscape", version: "1.1", width, height, viewBox: `${-width / 2} ${-height / 2} ${width} ${height}` }, body);
}
