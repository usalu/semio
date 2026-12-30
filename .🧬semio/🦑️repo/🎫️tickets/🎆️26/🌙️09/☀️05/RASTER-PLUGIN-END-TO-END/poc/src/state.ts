/** 🧭️ Shared document, view, tool state and small DOM helpers. */
import { Document, type Layer, type Rect } from "./doc.ts";
import { t, type Key } from "./i18n.ts";
import type { Buffer, Size } from "./ops.ts";

export type Tool = "move" | "rect" | "ellipse" | "lasso" | "wand" | "crop" | "brush" | "pencil" | "eraser" | "bucket" | "gradient" | "clone" | "transform" | "eyedropper" | "text" | "shape" | "hand";
export const PAINT: readonly Tool[] = ["brush", "pencil", "eraser", "clone"];

export const doc = new Document();
export const view = { zoom: 1, x: 0, y: 0 };
export const state = { tool: "brush" as Tool, size: 24, hardness: 1, opacity: 1, tolerance: 24, pressure: true, fg: "#2878dc", bg: "#ffffff", shape: "rectangle" as "rectangle" | "ellipse" | "line", filled: true, lineWidth: 6, gradient: "linear" as "linear" | "radial", toTransparent: false, target: "pixels" as "pixels" | "mask", mode: "replace" as "replace" | "add" | "subtract", radius: 8, settingSource: false };

export const $ = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T;
export const canvas = $<HTMLCanvasElement>("view");
export const context = canvas.getContext("2d")!;

export type Child = Node | string;
export function h<K extends keyof HTMLElementTagNameMap>(tag: K, props: Record<string, unknown> = {}, ...children: Child[]): HTMLElementTagNameMap[K] {
  const element = document.createElement(tag);
  for (const [key, value] of Object.entries(props)) {
    if (key.startsWith("on")) element.addEventListener(key.slice(2), value as EventListener);
    else if (key === "class") element.className = value as string;
    else if (key.startsWith("aria-") || key.startsWith("data-") || key === "role" || key === "for" || key === "style") element.setAttribute(key, String(value));
    else (element as unknown as Record<string, unknown>)[key] = value;
  }
  element.append(...children);
  return element;
}
export function icon(path: string): SVGSVGElement {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("aria-hidden", "true");
  const shape = document.createElementNS("http://www.w3.org/2000/svg", "path");
  shape.setAttribute("d", path);
  svg.append(shape);
  return svg;
}
export const button = (key: Key, run: () => void, props: Record<string, unknown> = {}) => h("button", { type: "button", id: `cmd-${key}`, onclick: run, ...props }, t(key));
export const status = (message: string) => ($("message").textContent = message);
export const announce = (message: string) => ($("announce").textContent = message);
export function notice(message: string): void {
  const box = $("notice");
  const item = h("p", {}, message, h("button", { type: "button", "aria-label": t("dismiss"), onclick: () => item.remove() }, "✕"));
  [...box.children].forEach(other => other.firstChild?.textContent === message && other.remove());
  box.append(item);
}
export const rgb = (hex: string): [number, number, number] => [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16)) as [number, number, number];
export const hex = (r: number, g: number, b: number) => "#" + [r, g, b].map(v => v.toString(16).padStart(2, "0")).join("");
export const size = (): Size => ({ width: doc.width, height: doc.height });
export const everything = (): Rect => ({ x: 0, y: 0, w: doc.width, h: doc.height });
export const bufferOf = (layer: Layer): Buffer => ({ data: layer.data, width: layer.width, height: layer.height, x: layer.x, y: layer.y, mask: layer.mask });
export function canvasOf(data: Uint8ClampedArray<ArrayBuffer>, width: number, height: number): HTMLCanvasElement {
  const target = h("canvas", { width, height });
  target.getContext("2d")!.putImageData(new ImageData(data, width, height), 0, 0);
  return target;
}
export function dialog(title: Key, body: Node[], actions: { apply?: () => unknown; label?: Key; closed?: () => void }): HTMLDialogElement {
  const element = h("dialog", { "aria-label": t(title) });
  const submit = actions.apply ? [h("button", { type: "submit", id: "dialog-apply" }, t(actions.label ?? "apply"))] : [];
  element.append(h("form", { method: "dialog", onsubmit: (event: Event) => {
    event.preventDefault();
    void Promise.resolve(actions.apply?.()).then(done => done !== false && element.close());
  } }, h("h2", {}, t(title)), ...body, h("p", { class: "row" }, ...submit, h("button", { type: "button", id: "dialog-cancel", onclick: () => element.close() }, t("cancel")))));
  element.addEventListener("close", () => {
    actions.closed?.();
    element.remove();
  });
  document.body.append(element);
  element.showModal();
  return element;
}
export function field(key: Key, input: HTMLElement): HTMLElement {
  input.id = `field-${key}`;
  return h("p", { class: "row" }, h("label", { for: input.id }, t(key)), input);
}
export function slider(key: Key, min: number, max: number, value: number, step: number, change: (value: number) => void): HTMLElement {
  const output = h("output", {}, String(value));
  const input = h("input", { type: "range", min: String(min), max: String(max), step: String(step), value: String(value), oninput: () => ((output.textContent = input.value), change(Number(input.value))) });
  input.value = String(value);
  const row = field(key, input);
  row.append(output);
  return row;
}
export const numberInput = (value: number, min: number, max: number) => h("input", { type: "number", min: String(min), max: String(max), value: String(value), required: true });
export function choice(value: string, options: [string, string][]): HTMLSelectElement {
  const element = h("select", {}, ...options.map(([v, label]) => h("option", { value: v }, label)));
  element.value = value;
  return element;
}
