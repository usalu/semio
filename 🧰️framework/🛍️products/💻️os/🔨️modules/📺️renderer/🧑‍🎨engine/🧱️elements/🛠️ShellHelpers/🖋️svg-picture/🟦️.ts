/** 🖋️ Restricted, resource-free SVG pictures for an explicitly declared image import port. */
import type { AppDefinition } from "@semio-tech/framework";
import { mediaContentTypeV1, MEDIA_SNIFF_BYTES_V1 } from "../🖼️media-clipboard/🧭️route/🟦️.ts";

const SVG = "http://www.w3.org/2000/svg";
const ELEMENTS = new Set(["svg", "g", "path", "rect", "circle", "ellipse", "line", "polyline", "polygon", "defs", "linearGradient", "radialGradient", "stop"]);
const ATTRIBUTES = new Set(["width", "height", "viewBox", "x", "y", "x1", "x2", "y1", "y2", "cx", "cy", "r", "rx", "ry", "d", "points", "fill", "fill-opacity", "fill-rule", "stroke", "stroke-width", "stroke-opacity", "stroke-linecap", "stroke-linejoin", "stroke-miterlimit", "stroke-dasharray", "stroke-dashoffset", "opacity", "transform"]);
const GRADIENT_ATTRIBUTES = new Set(["id", "x1", "x2", "y1", "y2", "cx", "cy", "r", "fx", "fy", "gradientUnits", "gradientTransform", "spreadMethod"]);
const STOP_ATTRIBUTES = new Set(["offset", "stop-color", "stop-opacity"]);
const NO_ATTRIBUTES = new Set<string>();
const LOCAL_ID = /^[A-Za-z_][A-Za-z0-9_.-]{0,127}$/u;
const LOCAL_PAINT = /^url\(#([A-Za-z_][A-Za-z0-9_.-]{0,127})\)$/u;
const MAX_GRADIENT_STOPS = 256;
const MAX_SOURCE = 1024 * 1024;
const MAX_ELEMENTS = 10_000;
const MAX_SIDE = 16_384;
const MAX_PIXELS = 16 * 1024 * 1024;

/** 🔌️ Only the named action's explicit boolean capability enables SVG conversion. */
export function svgPicturePortV1(app: AppDefinition | undefined, action: string): boolean {
  const declared = app as Readonly<{ commands?: readonly Readonly<{ id: string; args?: readonly Readonly<{ id: string; schema: unknown }>[] }>[]; modes?: readonly Readonly<{ commands?: readonly Readonly<{ id: string; args?: readonly Readonly<{ id: string; schema: unknown }>[] }>[] }>[] }> | undefined;
  return [...(declared?.commands ?? []), ...(declared?.modes ?? []).flatMap(mode => mode.commands ?? [])].some(command => command.id === action && command.args?.some(arg => arg.id === "vectorPicture" && (arg.schema as { kind?: unknown } | undefined)?.kind === "boolean"));
}

/** 📐️ Validates an intentionally small SVG subset before handing it to any image decoder. */
export function inspectSvgPictureV1(text: string, Parser: typeof DOMParser = DOMParser, maximumPixels = MAX_PIXELS): { document: Document; width: number; height: number } {
  if (text.length > MAX_SOURCE || /<!|<\?(?!xml\s)/iu.test(text)) throw new Error("svg-picture.unsupported-markup");
  const document = new Parser().parseFromString(text, "image/svg+xml");
  const root = document.documentElement;
  if (root.namespaceURI !== SVG || root.localName !== "svg" || document.querySelector("parsererror")) throw new Error("svg-picture.invalid");
  const elements = document.querySelectorAll("*");
  if (elements.length > MAX_ELEMENTS) throw new Error("svg-picture.complexity");
  const gradients = new Set<string>(); const references: string[] = [];
  for (const element of elements) {
    if (element.namespaceURI !== SVG || !ELEMENTS.has(element.localName)) throw new Error("svg-picture.unsupported-element");
    const gradient = element.localName === "linearGradient" || element.localName === "radialGradient";
    if (gradient && (element.parentElement?.localName !== "defs" || element.children.length > MAX_GRADIENT_STOPS)) throw new Error("svg-picture.gradient-structure");
    if (element.localName === "stop" && (!["linearGradient", "radialGradient"].includes(element.parentElement?.localName ?? "") || element.children.length !== 0)) throw new Error("svg-picture.gradient-structure");
    if (element.localName === "defs" && !["svg", "g"].includes(element.parentElement?.localName ?? "")) throw new Error("svg-picture.gradient-structure");
    if (element.parentElement?.localName === "defs" && !gradient || gradient && Array.from(element.children).some(child => child.localName !== "stop")) throw new Error("svg-picture.gradient-structure");
    const allowed = gradient ? GRADIENT_ATTRIBUTES : element.localName === "stop" ? STOP_ATTRIBUTES : element.localName === "defs" ? NO_ATTRIBUTES : ATTRIBUTES;
    for (const attribute of element.attributes) {
      if (attribute.name === "xmlns" && attribute.value === SVG) continue;
      if (attribute.namespaceURI || !allowed.has(attribute.name)) throw new Error("svg-picture.unsupported-attribute");
      if (attribute.name === "id") {
        if (!LOCAL_ID.test(attribute.value) || gradients.has(attribute.value)) throw new Error("svg-picture.gradient-id");
        gradients.add(attribute.value); continue;
      }
      if ((attribute.name === "fill" || attribute.name === "stroke") && attribute.value.startsWith("url(")) {
        const match = LOCAL_PAINT.exec(attribute.value); if (!match) throw new Error("svg-picture.gradient-reference");
        references.push(match[1]!); continue;
      }
      if (/url|[\\@:/&]|[^a-z0-9#.,+%()\-\s]/iu.test(attribute.value)) throw new Error("svg-picture.unsupported-attribute");
    }
    if (gradient && !element.hasAttribute("id")) throw new Error("svg-picture.gradient-id");
    for (const child of element.childNodes) if (child.nodeType === 3 && child.textContent?.trim()) throw new Error("svg-picture.unsupported-text");
  }
  if (references.some(id => !gradients.has(id))) throw new Error("svg-picture.gradient-reference");
  const view = root.getAttribute("viewBox")?.trim().split(/[\s,]+/u).map(Number);
  const viewValid = view?.length === 4 && view.every(Number.isFinite) && view[2]! > 0 && view[3]! > 0 ? view as [number, number, number, number] : undefined;
  const length = (name: string): number | undefined => {
    const raw = root.getAttribute(name); if (raw === null) return undefined;
    const match = raw.match(/^\s*(\d+(?:\.\d+)?|\.\d+)\s*(?:px)?\s*$/iu);
    if (!match) throw new Error("svg-picture.unsupported-size");
    const value = Number(match[1]); if (!Number.isFinite(value) || value <= 0) throw new Error("svg-picture.invalid-size"); return value;
  };
  let width = length("width"), height = length("height");
  if (viewValid && width !== undefined && height === undefined) height = width * viewValid[3] / viewValid[2];
  if (viewValid && height !== undefined && width === undefined) width = height * viewValid[2] / viewValid[3];
  width = Math.ceil(width ?? (viewValid ? viewValid[2] : 300)); height = Math.ceil(height ?? (viewValid ? viewValid[3] : 150));
  if (!Number.isSafeInteger(width) || !Number.isSafeInteger(height) || width < 1 || height < 1 || width > MAX_SIDE || height > MAX_SIDE || width * height > Math.min(MAX_PIXELS, maximumPixels)) throw new Error("svg-picture.size-limit");
  root.setAttribute("width", String(width)); root.setAttribute("height", String(height));
  return { document, width, height };
}

/** 🖼️ Converts a selected SVG to PNG; ordinary files pass through unchanged. */
export async function svgPictureFileV1(file: File, maximumBytes: number, maximumPixels: number, signal: AbortSignal): Promise<File> {
  signal.throwIfAborted();
  const head = new Uint8Array(await file.slice(0, MEDIA_SNIFF_BYTES_V1).arrayBuffer());
  const detected = mediaContentTypeV1(head);
  signal.throwIfAborted();
  if (detected !== undefined && detected !== "image/svg+xml") return file;
  const binary = head[0] === 0x42 && head[1] === 0x4d || head[0] === 0x49 && head[1] === 0x49 && head[2] === 42 && head[3] === 0 || head[0] === 0x4d && head[1] === 0x4d && head[2] === 0 && head[3] === 42;
  if (detected === undefined && binary) return file;
  if (detected === undefined && file.type.startsWith("image/") && file.type !== "image/svg+xml" && !/\.svg$/iu.test(file.name)) throw new Error("svg-picture.unrecognized-image");
  if (detected !== "image/svg+xml" && file.type !== "image/svg+xml" && !/\.svg$/iu.test(file.name)) return file;
  if (file.size > Math.min(maximumBytes, MAX_SOURCE)) throw new Error("svg-picture.source-limit");
  const text = await file.text(); signal.throwIfAborted();
  const { document, width, height } = inspectSvgPictureV1(text, DOMParser, maximumPixels);
  const blob = new Blob([new XMLSerializer().serializeToString(document)], { type: "image/svg+xml" });
  const url = URL.createObjectURL(blob); const image = new Image();
  const abort = () => { image.src = ""; };
  signal.addEventListener("abort", abort, { once: true });
  try {
    image.decoding = "async"; image.src = url;
    try { await image.decode(); } catch (error) { signal.throwIfAborted(); throw error; }
    signal.throwIfAborted();
    const canvas = new OffscreenCanvas(width, height); const context = canvas.getContext("2d");
    if (!context) throw new Error("svg-picture.canvas-unavailable");
    context.drawImage(image, 0, 0, width, height);
    const png = await canvas.convertToBlob({ type: "image/png" }); signal.throwIfAborted();
    if (png.size > maximumBytes) throw new Error("svg-picture.output-limit");
    return new File([png], file.name.replace(/\.svg$/iu, "") + ".png", { type: "image/png" });
  } finally { signal.removeEventListener("abort", abort); image.src = ""; URL.revokeObjectURL(url); }
}
