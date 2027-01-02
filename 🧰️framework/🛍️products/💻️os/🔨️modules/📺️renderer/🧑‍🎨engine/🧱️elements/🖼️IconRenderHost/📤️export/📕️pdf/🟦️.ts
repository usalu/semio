/** 📕️ Vector PDF of the icon drawing: each page is the SVG the renderer wrote, at its millimetre sheet size, so file and
 * drawing cannot differ. Reads only that SVG subset and throws on anything else. Uncompressed and deterministic.
 *
 * @see https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/PDF32000_2008.pdf
 */

import { drawingColor, drawingNumber as finite, drawingPath, drawingSheet, type DrawingAttributes as Attributes, type DrawingElement as Element, type DrawingPoint } from "../📖️drawing/🟦️.ts";

const POINTS_PER_MILLIMETRE = 72 / 25.4;
const KAPPA = 0.5522847498;

export interface IconPdfPage {
  readonly width: number;
  readonly height: number;
  readonly box: readonly [number, number, number, number];
  readonly content: string;
  readonly groups: readonly string[];
  readonly alphas: readonly (readonly [number, number])[];
}

const number = (value: number): string => String(Math.round(value * 1e5) / 1e5 || 0);

const rgb = (value: string): string => drawingColor(value).map((channel) => number(channel / 255)).join(" ");

function pathOperators(data: string): string {
  let current: DrawingPoint = [0, 0];
  let start = current;
  let out = "";
  const text = ([x, y]: DrawingPoint) => `${number(x)} ${number(y)}`;
  for (const step of drawingPath(data)) {
    if (step.command === "M") {
      current = start = step.to;
      out += `${text(current)} m\n`;
    } else if (step.command === "L") {
      current = step.to;
      out += `${text(current)} l\n`;
    } else if (step.command === "Q") {
      const { control, to } = step;
      const toward = (from: DrawingPoint): DrawingPoint => [from[0] + ((control[0] - from[0]) * 2) / 3, from[1] + ((control[1] - from[1]) * 2) / 3];
      out += `${text(toward(current))} ${text(toward(to))} ${text(to)} c\n`;
      current = to;
    } else {
      current = start;
      out += "h\n";
    }
  }
  return out;
}

function ellipseOperators({ cx, cy, rx, ry }: Attributes): string {
  const [x, y, a, b] = [finite(cx), finite(cy), finite(rx), finite(ry)];
  const p = (dx: number, dy: number) => `${number(x + dx * a)} ${number(y + dy * b)}`;
  const k = KAPPA;
  return `${p(1, 0)} m\n${p(1, k)} ${p(k, 1)} ${p(0, 1)} c\n${p(-k, 1)} ${p(-1, k)} ${p(-1, 0)} c\n${p(-1, -k)} ${p(-k, -1)} ${p(0, -1)} c\n${p(k, -1)} ${p(1, -k)} ${p(1, 0)} c\nh\n`;
}

const CAPS: Readonly<Record<string, number>> = { butt: 0, round: 1, square: 2 };
const JOINS: Readonly<Record<string, number>> = { miter: 0, round: 1, bevel: 2 };
const INHERITED = ["fill", "fill-opacity", "fill-rule", "stroke", "stroke-opacity", "stroke-width", "stroke-linecap", "stroke-linejoin", "stroke-dasharray"] as const;

/** 📄️ One page from the markup of one drawing. */
export function iconPdfPage(svgMarkup: string): IconPdfPage {
  const { root: svg, millimetres, view } = drawingSheet(svgMarkup);
  const [width, height] = [millimetres[0] * POINTS_PER_MILLIMETRE, millimetres[1] * POINTS_PER_MILLIMETRE];
  const box = [view[0]!, view[1]!, view[0]! + view[2]!, view[1]! + view[3]!] as const;
  const clips = new Map<string, string>();
  const groups: string[] = [];
  const alphas: (readonly [number, number])[] = [];
  const alpha = (fill: number, stroke: number): string => {
    let index = alphas.findIndex(([a, b]) => a === fill && b === stroke);
    if (index < 0) index = alphas.push([fill, stroke]) - 1;
    return `/A${index} gs\n`;
  };

  const shape = (path: string, style: Attributes): string => {
    const fill = style.fill !== "none";
    const stroke = style.stroke !== undefined && style.stroke !== "none";
    if (!path || (!fill && !stroke)) return "";
    let out = "q\n";
    const fillOpacity = fill ? finite(style["fill-opacity"] ?? "1") : 1;
    const strokeOpacity = stroke ? finite(style["stroke-opacity"] ?? "1") : 1;
    out += alpha(fillOpacity, strokeOpacity);
    if (fill) out += `${rgb(style.fill ?? "black")} rg\n`;
    if (stroke) {
      const dashes = style["stroke-dasharray"]?.trim().split(/[\s,]+/).map((dash) => number(finite(dash))).join(" ") ?? "";
      out += `${rgb(style.stroke!)} RG\n${number(finite(style["stroke-width"] ?? "1"))} w\n${CAPS[style["stroke-linecap"] ?? "butt"] ?? 0} J\n${JOINS[style["stroke-linejoin"] ?? "miter"] ?? 0} j\n[${dashes}] 0 d\n`;
    }
    const even = style["fill-rule"] === "evenodd" ? "*" : "";
    return `${out}${path}${fill && stroke ? `B${even}` : fill ? `f${even}` : "S"}\nQ\n`;
  };

  const draw = (element: Element, inherited: Attributes): string => {
    const own = element.attributes;
    const style: Record<string, string> = { ...inherited };
    for (const name of INHERITED) if (own[name] !== undefined) style[name] = own[name]!;
    if (element.name === "path") return shape(pathOperators(own.d ?? ""), style);
    if (element.name === "rect") {
      const [x, y, w, h] = [finite(own.x), finite(own.y), finite(own.width), finite(own.height)];
      return shape(`${number(x)} ${number(y)} ${number(w)} ${number(h)} re\n`, style);
    }
    if (element.name === "defs") {
      for (const clip of element.children) {
        if (clip.name !== "clipPath" || clip.children.length !== 1 || clip.children[0]!.name !== "ellipse") throw new Error("PDF export: unsupported definition");
        clips.set(`url(#${clip.attributes.id})`, ellipseOperators(clip.children[0]!.attributes));
      }
      return "";
    }
    if (element.name !== "g") throw new Error(`PDF export: unsupported element ${element.name}`);
    let body = element.children.map((child) => draw(child, style)).join("");
    if (!body) return "";
    const opacity = own.opacity === undefined ? 1 : finite(own.opacity);
    if (opacity < 1) {
      groups.push(body);
      body = `q\n${alpha(opacity, opacity)}/X${groups.length - 1} Do\nQ\n`;
    }
    const clip = own["clip-path"];
    if (clip === undefined) return body;
    const outline = clips.get(clip);
    if (!outline) throw new Error(`PDF export: unknown clip path ${clip}`);
    return `q\n${outline}W n\n${body}Q\n`;
  };

  const body = svg.children.map((child) => draw(child, svg.attributes)).join("");
  const sx = width / view[2]!;
  const sy = height / view[3]!;
  return { width, height, box, groups, alphas, content: `q\n${number(sx)} 0 0 ${number(-sy)} ${number(-view[0]! * sx)} ${number(height + view[1]! * sy)} cm\n4 M\n${body}Q\n` };
}

/** 📚️ One PDF document of `pages`, in order. */
function* iconPdfParts(pages: readonly IconPdfPage[]): Generator<void, Uint8Array> {
  if (pages.length === 0) throw new Error("A PDF needs at least one page");
  const objects: string[] = ["<< /Type /Catalog /Pages 2 0 R >>", ""];
  const kids: number[] = [];
  const encoder = new TextEncoder();
  const stream = (dictionary: string, body: string) => `<< ${dictionary}/Length ${encoder.encode(body).length} >>\nstream\n${body}\nendstream`;
  for (const page of pages) {
    const resources = objects.push("");
    const forms = page.groups.map((group) => objects.push(stream(`/Type /XObject /Subtype /Form /BBox [${page.box.map(number).join(" ")}] /Group << /S /Transparency >> /Resources ${resources} 0 R `, group)));
    const states = page.alphas.map(([fill, stroke], index) => `/A${index} << /ca ${number(fill)} /CA ${number(stroke)} >>`).join(" ");
    objects[resources - 1] = `<< /ProcSet [/PDF] /ExtGState << ${states} >> /XObject << ${forms.map((id, index) => `/X${index} ${id} 0 R`).join(" ")} >> >>`;
    const content = objects.push(stream("", page.content));
    kids.push(objects.push(`<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${number(page.width)} ${number(page.height)}] /Resources ${resources} 0 R /Contents ${content} 0 R >>`));
    yield;
  }
  objects[1] = `<< /Type /Pages /Count ${kids.length} /Kids [${kids.map((id) => `${id} 0 R`).join(" ")}] >>`;
  const parts: Uint8Array[] = [encoder.encode("%PDF-1.7\n%âãÏÓ\n")];
  let length = parts[0]!.length;
  const offsets: number[] = [];
  for (const [index, body] of objects.entries()) {
    offsets.push(length);
    const part = encoder.encode(`${index + 1} 0 obj\n${body}\nendobj\n`);
    parts.push(part);
    length += part.length;
    yield;
  }
  parts.push(encoder.encode(`xref\n0 ${objects.length + 1}\n0000000000 65535 f \n${offsets.map((offset) => `${String(offset).padStart(10, "0")} 00000 n \n`).join("")}trailer\n<< /Size ${objects.length + 1} /Root 1 0 R >>\nstartxref\n${length}\n%%EOF\n`));
  const out = new Uint8Array(parts.reduce((sum, part) => sum + part.length, 0));
  let at = 0;
  for (const part of parts) for (let start = 0; start < part.length; start += 65536) {
    const chunk = part.subarray(start, start + 65536);
    out.set(chunk, at);
    at += chunk.length;
    yield;
  }
  return out;
}

/** 📚️ One PDF document of `pages`, in order. */
export function writeIconPdf(pages: readonly IconPdfPage[]): Uint8Array {
  const parts = iconPdfParts(pages);
  let step = parts.next();
  while (!step.done) step = parts.next();
  return step.value;
}

/** 🤝️ Writes a PDF in cancellable steps without blocking the host between them. */
export async function writeIconPdfCooperatively(pages: readonly IconPdfPage[], control: { signal: AbortSignal; yieldToHost: () => Promise<void> }): Promise<Uint8Array> {
  const parts = iconPdfParts(pages);
  control.signal.throwIfAborted();
  let step = parts.next();
  while (!step.done) {
    await control.yieldToHost();
    control.signal.throwIfAborted();
    step = parts.next();
  }
  return step.value;
}
