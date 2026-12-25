/** 📕️ Vector PDF of the icon drawing: each page is the SVG the renderer wrote, at its millimetre sheet size, so file and
 * drawing cannot differ. Reads only that SVG subset and throws on anything else. Uncompressed and deterministic.
 *
 * @see https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/PDF32000_2008.pdf
 */

const POINTS_PER_MILLIMETRE = 72 / 25.4;
const KAPPA = 0.5522847498;

export interface IconPdfPage {
  readonly width: number;
  readonly height: number;
  readonly box: readonly [number, number, number, number];
  readonly content: string;
  readonly groups: readonly string[];
  readonly alphas: readonly number[];
}

type Attributes = Readonly<Record<string, string>>;
type Element = { readonly name: string; readonly attributes: Attributes; readonly children: Element[] };

function parse(markup: string): Element {
  const root: Element = { name: "", attributes: {}, children: [] };
  const open = [root];
  let end = 0;
  for (const match of markup.matchAll(/<(\/?)([\w:-]+)((?:\s+[\w:-]+="[^"]*")*)\s*(\/?)>/g)) {
    if (match.index !== end) break;
    end += match[0].length;
    if (match[1]) {
      if (open.pop()!.name !== match[2]) break;
      continue;
    }
    const element: Element = { name: match[2]!, attributes: Object.fromEntries([...match[3]!.matchAll(/([\w:-]+)="([^"]*)"/g)].map((pair) => [pair[1]!, pair[2]!])), children: [] };
    open.at(-1)!.children.push(element);
    if (!match[4]) open.push(element);
  }
  if (end !== markup.length || open.length !== 1 || root.children.length !== 1 || root.children[0]!.name !== "svg") throw new Error("PDF export reads only the drawing's own SVG");
  return root.children[0]!;
}

const number = (value: number): string => String(Math.round(value * 1e5) / 1e5 || 0);

function finite(value: string | undefined): number {
  const parsed = Number(value);
  if (value === undefined || !Number.isFinite(parsed)) throw new Error(`PDF export: not a number: ${value}`);
  return parsed;
}

const NAMED: Readonly<Record<string, string>> = { black: "#000000", white: "#ffffff", gray: "#808080", grey: "#808080", red: "#ff0000", green: "#008000", blue: "#0000ff" };

function color(value: string): string {
  const text = value.trim().toLowerCase();
  const rgb = /^rgb\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*\)$/.exec(text);
  const hex = /^#(?:([0-9a-f]{3})|([0-9a-f]{6}))$/.exec(NAMED[text] ?? text);
  const digits = hex?.[1] ? [...hex[1]].map((digit) => digit + digit).join("") : hex?.[2];
  const channels = rgb ? rgb.slice(1).map(Number) : digits ? [0, 2, 4].map((at) => Number.parseInt(digits.slice(at, at + 2), 16)) : undefined;
  if (!channels) throw new Error(`PDF export: unsupported colour ${value}`);
  return channels.map((channel) => number(channel / 255)).join(" ");
}

function pathOperators(data: string): string {
  const tokens = data.match(/[A-Za-z]|-?(?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?/g) ?? [];
  let at = 0;
  let current: readonly [number, number] = [0, 0];
  let start = current;
  let out = "";
  const point = (): readonly [number, number] => [finite(tokens[at++]), finite(tokens[at++])];
  const text = ([x, y]: readonly [number, number]) => `${number(x)} ${number(y)}`;
  while (at < tokens.length) {
    const command = tokens[at++]!;
    if (command === "M") {
      current = start = point();
      out += `${text(current)} m\n`;
    } else if (command === "L") {
      current = point();
      out += `${text(current)} l\n`;
    } else if (command === "Q") {
      const control = point();
      const to = point();
      const toward = (from: readonly [number, number]): readonly [number, number] => [from[0] + ((control[0] - from[0]) * 2) / 3, from[1] + ((control[1] - from[1]) * 2) / 3];
      out += `${text(toward(current))} ${text(toward(to))} ${text(to)} c\n`;
      current = to;
    } else if (command === "Z") {
      current = start;
      out += "h\n";
    } else throw new Error(`PDF export: unsupported path command ${command}`);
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
const INHERITED = ["fill", "fill-opacity", "fill-rule", "stroke", "stroke-width", "stroke-linecap", "stroke-linejoin", "stroke-dasharray"] as const;

/** 📄️ One page from the markup of one drawing. */
export function iconPdfPage(svgMarkup: string): IconPdfPage {
  const svg = parse(svgMarkup);
  const millimetres = (value: string | undefined) => {
    if (!value?.endsWith("mm")) throw new Error("PDF export needs a sheet size in millimetres");
    return finite(value.slice(0, -2)) * POINTS_PER_MILLIMETRE;
  };
  const width = millimetres(svg.attributes.width);
  const height = millimetres(svg.attributes.height);
  const view = (svg.attributes.viewBox ?? "").trim().split(/[\s,]+/).map(finite);
  if (view.length !== 4 || view[2]! <= 0 || view[3]! <= 0) throw new Error("PDF export needs a viewBox");
  const box = [view[0]!, view[1]!, view[0]! + view[2]!, view[1]! + view[3]!] as const;
  const clips = new Map<string, string>();
  const groups: string[] = [];
  const alphas: number[] = [];
  const alpha = (value: number): string => {
    if (!alphas.includes(value)) alphas.push(value);
    return `/A${alphas.indexOf(value)} gs\n`;
  };

  const shape = (path: string, style: Attributes): string => {
    const fill = style.fill !== "none";
    const stroke = style.stroke !== undefined && style.stroke !== "none";
    if (!path || (!fill && !stroke)) return "";
    let out = "q\n";
    const opacity = style["fill-opacity"] === undefined ? 1 : finite(style["fill-opacity"]);
    if (fill && opacity < 1) out += alpha(opacity);
    if (fill) out += `${color(style.fill ?? "black")} rg\n`;
    if (stroke) {
      const dashes = style["stroke-dasharray"]?.trim().split(/[\s,]+/).map((dash) => number(finite(dash))).join(" ") ?? "";
      out += `${color(style.stroke!)} RG\n${number(finite(style["stroke-width"] ?? "1"))} w\n${CAPS[style["stroke-linecap"] ?? "butt"] ?? 0} J\n${JOINS[style["stroke-linejoin"] ?? "miter"] ?? 0} j\n[${dashes}] 0 d\n`;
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
      body = `q\n${alpha(opacity)}/X${groups.length - 1} Do\nQ\n`;
    }
    const clip = own["clip-path"];
    if (clip === undefined) return body;
    const outline = clips.get(clip);
    if (!outline) throw new Error(`PDF export: unknown clip path ${clip}`);
    return `q\n${outline}W n\n${body}Q\n`;
  };

  const body = svg.children.map((child) => draw(child, {})).join("");
  const sx = width / view[2]!;
  const sy = height / view[3]!;
  return { width, height, box, groups, alphas, content: `q\n${number(sx)} 0 0 ${number(-sy)} ${number(-view[0]! * sx)} ${number(height + view[1]! * sy)} cm\n4 M\n${body}Q\n` };
}

/** 📚️ One PDF document of `pages`, in order. */
export function writeIconPdf(pages: readonly IconPdfPage[]): Uint8Array {
  if (pages.length === 0) throw new Error("A PDF needs at least one page");
  const objects: string[] = ["<< /Type /Catalog /Pages 2 0 R >>", ""];
  const kids: number[] = [];
  const encoder = new TextEncoder();
  const stream = (dictionary: string, body: string) => `<< ${dictionary}/Length ${encoder.encode(body).length} >>\nstream\n${body}\nendstream`;
  for (const page of pages) {
    const resources = objects.push("");
    const forms = page.groups.map((group) => objects.push(stream(`/Type /XObject /Subtype /Form /BBox [${page.box.map(number).join(" ")}] /Group << /S /Transparency >> /Resources ${resources} 0 R `, group)));
    const states = page.alphas.map((value, index) => `/A${index} << /ca ${number(value)} /CA ${number(value)} >>`).join(" ");
    objects[resources - 1] = `<< /ProcSet [/PDF] /ExtGState << ${states} >> /XObject << ${forms.map((id, index) => `/X${index} ${id} 0 R`).join(" ")} >> >>`;
    const content = objects.push(stream("", page.content));
    kids.push(objects.push(`<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${number(page.width)} ${number(page.height)}] /Resources ${resources} 0 R /Contents ${content} 0 R >>`));
  }
  objects[1] = `<< /Type /Pages /Count ${kids.length} /Kids [${kids.map((id) => `${id} 0 R`).join(" ")}] >>`;
  const parts: Uint8Array[] = [encoder.encode("%PDF-1.7\n%âãÏÓ\n")];
  let length = parts[0]!.length;
  const offsets = objects.map((body, index) => {
    const offset = length;
    const part = encoder.encode(`${index + 1} 0 obj\n${body}\nendobj\n`);
    parts.push(part);
    length += part.length;
    return offset;
  });
  parts.push(encoder.encode(`xref\n0 ${objects.length + 1}\n0000000000 65535 f \n${offsets.map((offset) => `${String(offset).padStart(10, "0")} 00000 n \n`).join("")}trailer\n<< /Size ${objects.length + 1} /Root 1 0 R >>\nstartxref\n${length}\n%%EOF\n`));
  const out = new Uint8Array(parts.reduce((sum, part) => sum + part.length, 0));
  let at = 0;
  for (const part of parts) {
    out.set(part, at);
    at += part.length;
  }
  return out;
}
