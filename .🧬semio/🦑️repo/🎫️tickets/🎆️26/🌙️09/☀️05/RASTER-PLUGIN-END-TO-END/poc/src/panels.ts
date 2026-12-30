/** 🪟️ Toolbar, menus, tool options, layer tree and history panel. */
import { BLENDS, type Blend, type Layer, type Snapshot } from "./doc.ts";
import { language, setLanguage, t, type Key } from "./i18n.ts";
import { $, PAINT, button, canvas, bufferOf, choice, dialog, doc, field, h, icon, slider, state, view, type Tool } from "./state.ts";
import { draw, fit, zoomAt } from "./render.ts";
import { busy, place, stage, task } from "./tasks.ts";
import { copy, cropTo, cut, deselect, fillWith, invertSelection, layerCommands, moveInto, removeSelection, selectAll, shapeDialog, textDialog, turn } from "./commands.ts";
import { FILTERS, addAdjustment, adjustmentDialog, filterDialog, instant, morphDialog } from "./effects.ts";
import { dropSession, free, startTransform, transformFields } from "./transform.ts";
import { drag, keyboard } from "./input.ts";
import { exportDialog, newDialog, openDialog, pasteCommand, recentDialog, resizeDialog, saveProject } from "./files.ts";

export const TOOLS: [Tool, string, string][] = [
  ["move", "V", "M12 2v20M2 12h20M12 2l-3 3m3-3 3 3M12 22l-3-3m3 3 3-3M2 12l3-3m-3 3 3 3M22 12l-3-3m3 3-3 3"],
  ["rect", "M", "M4 5h3m3 0h4m3 0h3v3m0 3v3m0 3v2h-3m-3 0h-4m-3 0H4v-3m0-3v-3m0-2V5"],
  ["ellipse", "O", "M12 4c5 0 9 3.6 9 8s-4 8-9 8-9-3.6-9-8 4-8 9-8z"],
  ["lasso", "L", "M12 4c5 0 9 2.5 9 6s-4 6-9 6-9-2.5-9-6 4-6 9-6zM7 15c-2 2 0 4 1 6"],
  ["wand", "W", "M4 20 15 9m2-6v4m-2-2h4M20 12v3m-1.5-1.5h3M8 4v3M6.5 5.5h3"],
  ["crop", "C", "M6 2v16h16M2 6h16v16"],
  ["brush", "B", "M20 4 11 13m-1-1 3 3c-2 6-7 5-10 5 3-2 1-8 7-8z"],
  ["pencil", "N", "M4 20l1-5L16 4l4 4L9 19zM14 6l4 4"],
  ["eraser", "E", "M8 20 3 15 14 4l7 7-9 9zm0 0h13M9 9l7 7"],
  ["bucket", "G", "M5 11l7-7 7 7-7 7zM12 4V2m8 13c1 2 2 3 2 4a2 2 0 0 1-4 0c0-1 1-2 2-4z"],
  ["gradient", "R", "M3 5h18v14H3zM7 5v14M10 5v14M12.5 5v14"],
  ["clone", "S", "M9 4a3 3 0 0 1 6 0c0 3-1.500 4-1.500 7H18v4H6v-4h4.500C10.500 8 9 7 9 4zM5 20h14"],
  ["transform", "F", "M4 4h16v16H4zM2 2h4v4H2zM18 2h4v4h-4zM2 18h4v4H2zM18 18h4v4h-4z"],
  ["eyedropper", "I", "M14 6l4 4M16 4a2.800 2.800 0 0 1 4 4l-3 3-4-4zM13 7l-9 9v4h4l9-9"],
  ["text", "T", "M5 6V4h14v2M12 4v16M9 20h6"],
  ["shape", "U", "M3 3h11v11H3zM15.500 10a5.500 5.500 0 1 1-5.500 5.500"],
  ["hand", "H", "M8 12V5a1.500 1.500 0 0 1 3 0v6V4a1.500 1.500 0 0 1 3 0v7V5a1.500 1.500 0 0 1 3 0v8-4a1.500 1.500 0 0 1 3 0v6c0 4-3 7-7 7-4 0-5-3-8-8 0-2 2-2 3 0z"],
];
const SWATCHES = ["#000000", "#ffffff", "#808080", "#2878dc", "#e53935", "#fb8c00", "#fdd835", "#43a047", "#00acc1", "#8e24aa", "#6d4c41", "#ff80ab"];

export function setTool(tool: Tool): void {
  state.tool = tool;
  if (tool !== "crop") keyboard.crop = null;
  keyboard.down = false;
  if (tool !== "transform") dropSession();
  else void startTransform();
  document.querySelectorAll<HTMLButtonElement>("#tools button").forEach(b => b.setAttribute("aria-pressed", String(b.dataset.tool === tool)));
  updateOptions();
  draw();
}
export function setColor(color: string, background = false): void {
  if (background) state.bg = color;
  else state.fg = color;
  $<HTMLInputElement>("fg").value = state.fg;
  $<HTMLInputElement>("bg").value = state.bg;
}
export function swapColors(): void {
  [state.fg, state.bg] = [state.bg, state.fg];
  setColor(state.fg);
}
export function updateOptions(): void {
  const tool = state.tool;
  const items: Node[] = [h("strong", {}, t(tool))];
  const range = (key: Key, min: number, max: number, value: number, set: (v: number) => void) => slider(key, min, max, value, 1, next => (set(next), draw(false)));
  const check = (key: Key, value: boolean, set: (v: boolean) => void) => {
    const input = h("input", { type: "checkbox", checked: value, onchange: () => set(input.checked) });
    return field(key, input);
  };
  const pickOne = (key: Key, value: string, options: [string, string][], set: (v: string) => void) => {
    const input = choice(value, options);
    input.onchange = () => set(input.value);
    return field(key, input);
  };
  if (PAINT.includes(tool)) items.push(range("size", 1, 500, state.size, v => (state.size = v)));
  if (tool === "brush" || tool === "eraser" || tool === "clone") items.push(range("hardness", 0, 100, Math.round(state.hardness * 100), v => (state.hardness = v / 100)));
  if (PAINT.includes(tool) || tool === "bucket" || tool === "gradient" || tool === "shape") items.push(range("opacity", 1, 100, Math.round(state.opacity * 100), v => (state.opacity = v / 100)));
  if (PAINT.includes(tool)) items.push(check("pressure", state.pressure, v => (state.pressure = v)));
  if (tool === "bucket" || tool === "wand") items.push(range("tolerance", 0, 255, state.tolerance, v => (state.tolerance = v)));
  if (tool === "gradient") items.push(pickOne("kind", state.gradient, [["linear", t("linear")], ["radial", t("radial")]], v => (state.gradient = v as typeof state.gradient)), check("toTransparent", state.toTransparent, v => (state.toTransparent = v)));
  if (tool === "clone") items.push(h("button", { type: "button", id: "cmd-setSource", "aria-pressed": state.settingSource, onclick: () => ((state.settingSource = !state.settingSource), updateOptions()) }, t("setSource")));
  if (tool === "rect" || tool === "ellipse" || tool === "lasso" || tool === "wand") items.push(pickOne("mode", state.mode, [["replace", t("replaceMode")], ["add", t("addMode")], ["subtract", t("subtractMode")]], v => (state.mode = v as typeof state.mode)));
  if (tool === "transform" && free) items.push(...transformFields());
  if (tool === "shape") items.push(pickOne("kind", state.shape, [["rectangle", t("rectangle")], ["ellipse", t("ellipseShape")], ["line", t("line")]], v => (state.shape = v as typeof state.shape)), check("filled", state.filled, v => (state.filled = v)), range("stroke", 1, 100, state.lineWidth, v => (state.lineWidth = v)));
  if (tool === "crop") items.push(keyboard.crop && keyboard.crop.w && keyboard.crop.h ? h("span", { class: "row" }, button("apply", () => keyboard.crop && (cropTo(keyboard.crop), (keyboard.crop = null), updateOptions())), button("cancel", () => ((keyboard.crop = null), updateOptions(), draw()))) : h("span", {}, t("cropHint")));
  $("options").replaceChildren(...items);
}

function thumbnail(source: CanvasImageSource, x: number, y: number, width: number, height: number, className = ""): HTMLCanvasElement {
  const scale = Math.min(44 / doc.width, 44 / doc.height);
  const target = h("canvas", { width: Math.max(1, Math.round(doc.width * scale)), height: Math.max(1, Math.round(doc.height * scale)), "aria-hidden": "true", class: className });
  if (width && height) target.getContext("2d")!.drawImage(source, x * scale, y * scale, width * scale, height * scale);
  return target;
}
function maskThumbnail(layer: Layer): HTMLCanvasElement {
  const target = h("canvas", { width: 24, height: 24, "aria-hidden": "true", class: "mask" });
  const paint = target.getContext("2d")!;
  const image = paint.createImageData(24, 24);
  for (let y = 0; y < 24; y++)
    for (let x = 0; x < 24; x++) image.data.set([0, 0, 0, layer.mask![Math.floor((y / 24) * layer.height) * layer.width + Math.floor((x / 24) * layer.width)]!], (y * 24 + x) * 4);
  paint.putImageData(image, 0, 0);
  return target;
}
const GLYPHS: Record<string, string> = { group: "M3 6h6l2 2h10v11H3z", adjustment: "M12 3a9 9 0 1 0 0 18zM12 3a9 9 0 0 1 0 18", text: "M5 6V4h14v2M12 4v16M9 20h6", shape: "M3 3h11v11H3zM15.500 10a5.500 5.500 0 1 1-5.500 5.500" };
function rename(layer: Layer): void {
  const input = h("input", { type: "text", value: layer.name, required: true });
  dialog("rename", [field("rename", input)], { label: "ok", apply: () => doc.run("rename", () => (layer.name = input.value)) });
}
function activate(index: number): void {
  if (index === doc.active || busy) return;
  doc.active = index;
  state.target = "pixels";
  if (state.tool === "transform") setTool("move");
  refresh();
}
function rows(parent: number, depth: number): HTMLElement[] {
  return doc.children(parent).reverse().flatMap(layer => {
    const index = doc.layers.indexOf(layer);
    const visible = h("input", { type: "checkbox", checked: layer.visible, "aria-label": `${t("visible")}: ${layer.name}`, onchange: () => doc.run("visible", () => (layer.visible = visible.checked)) });
    const picture = layer.kind === "pixels" ? thumbnail(layer.canvas, layer.x, layer.y, layer.width, layer.height) : icon(GLYPHS[layer.kind]!);
    const name = h("button", { type: "button", class: "name", "aria-pressed": index === doc.active, "aria-label": `${layer.name}, ${t(`kind_${layer.kind}`)}`, onclick: () => activate(index), ondblclick: () => rename(layer) }, picture, ...(layer.mask ? [maskThumbnail(layer)] : []), h("span", {}, layer.name));
    return [h("li", { class: index === doc.active ? "active" : "", style: `padding-left:${depth * 16}px` }, visible, name), ...(layer.kind === "group" ? rows(layer.id, depth + 1) : [])];
  });
}
function setMask(label: Key, mask: Uint8Array<ArrayBuffer> | null, data = doc.layer.data): void {
  const layer = doc.layer;
  doc.run(label, () => layer.replace(data, layer.width, layer.height, mask));
}
const maskCommands = {
  addMask: () => {
    const layer = doc.layer, mask = new Uint8Array(layer.width * layer.height).fill(doc.selection ? 0 : 255);
    if (doc.selection) for (let y = 0; y < doc.height; y++) mask.set(doc.selection.data.subarray(y * doc.width, (y + 1) * doc.width), (y - layer.y) * layer.width - layer.x);
    setMask("addMask", mask);
    state.target = "mask";
    refresh();
  },
  applyMask: () => {
    const data = doc.layer.data.slice(), mask = doc.layer.mask!;
    for (let i = 0; i < mask.length; i++) data[i * 4 + 3] = (data[i * 4 + 3]! * mask[i]!) / 255;
    setMask("applyMask", null, data);
  },
  invertMask: async () => {
    const layer = doc.layer, before = doc.snapshot();
    await task("invertMask", async run => {
      const mask = await run<Uint8Array<ArrayBuffer>>("invertBytes", [layer.mask]);
      place(await stage(layer, { ...bufferOf(layer), mask }));
      doc.record("invertMask", before);
    });
  },
  deleteMask: () => setMask("deleteMask", null),
};
function layerControls(): Node[] {
  const layer = doc.layer;
  const items: Node[] = [];
  const make = (key: Key, run: () => unknown) => button(key, () => !busy && run());
  const groups = doc.layers.filter(g => g.kind === "group" && !doc.family(layer).includes(g));
  if (groups.length || layer.parent) {
    const group = choice(String(layer.parent), [["0", t("noGroup")], ...groups.map(g => [String(g.id), g.name] as [string, string])]);
    group.onchange = () => moveInto(Number(group.value));
    items.push(field("inGroup", group));
  }
  if (layer.kind === "group") items.push(h("p", { class: "row" }, make("ungroup", layerCommands.ungroup)));
  if (layer.kind === "adjustment" && layer.adjust!.type !== "invert") items.push(h("p", { class: "row" }, make("editAdjustment", () => adjustmentDialog(layer))));
  if (layer.kind === "text" || layer.kind === "shape") items.push(h("p", { class: "row wrap" }, make(layer.kind === "text" ? "editText" : "editShape", () => (layer.kind === "text" ? textDialog(0, 0, layer) : shapeDialog(layer))), make("rasterize", layerCommands.rasterize)));
  if (layer.kind === "pixels") {
    if (!layer.mask) items.push(h("p", { class: "row" }, make("addMask", maskCommands.addMask)));
    else {
      const target = choice(state.target, [["pixels", t("pixelsTarget")], ["mask", t("maskTarget")]]);
      target.onchange = () => (state.target = target.value as typeof state.target);
      items.push(field("paintTarget", target), h("p", { class: "row wrap" }, make("applyMask", maskCommands.applyMask), make("invertMask", maskCommands.invertMask), make("deleteMask", maskCommands.deleteMask)));
    }
  }
  return items;
}
export function updatePanels(): void {
  if (!doc.layers.length) return;
  $("layer-list").replaceChildren(...rows(0, 0));
  const layer = doc.layer;
  const blend = choice(layer.blend, BLENDS.map(b => [b, t(b)] as [string, string]));
  blend.onchange = () => doc.run("blend", () => (layer.blend = blend.value as Blend));
  blend.disabled = layer.kind === "adjustment";
  let started: Snapshot | null = null;
  const opacity = slider("opacity", 0, 100, Math.round(layer.opacity * 100), 1, v => {
    started ??= doc.snapshot();
    layer.opacity = v / 100;
    draw();
  });
  opacity.querySelector("input")!.onchange = () => started && (doc.record("opacity", started), (started = null));
  opacity.querySelector("input")!.id = "layer-opacity";
  opacity.querySelector("label")!.setAttribute("for", "layer-opacity");
  $("layer-props").replaceChildren(field("blend", blend), opacity, ...layerControls());
  const go = (cursor: number) => () => (busy ? undefined : doc.jump(cursor));
  const history = [h("li", {}, h("button", { type: "button", "aria-current": doc.cursor === 0, onclick: go(0) }, t(doc.origin))), ...doc.entries.map((entry, i) => h("li", { class: i >= doc.cursor ? "undone" : "" }, h("button", { type: "button", "aria-current": doc.cursor === i + 1, onclick: go(i + 1) }, t(entry.label))))];
  $("history-list").replaceChildren(...history);
  $("history-list").querySelector('[aria-current="true"]')?.scrollIntoView({ block: "nearest" });
  const disable = (id: string, off: boolean) => {
    const element = $<HTMLButtonElement>(id);
    if (element) element.disabled = off;
  };
  const siblings = doc.children(layer.parent), at = siblings.indexOf(layer);
  disable("cmd-undo", doc.cursor === 0);
  disable("cmd-redo", doc.cursor >= doc.entries.length);
  for (const key of ["deselect", "clear", "grow", "shrink", "feather", "cropToSelection"]) disable(`cmd-${key}`, !doc.selection);
  for (const id of ["cmd-flatten", "layer-flatten"]) disable(id, doc.layers.length < 2);
  disable("layer-delete", doc.family(layer).length >= doc.layers.length);
  disable("layer-up", at >= siblings.length - 1);
  disable("layer-down", at <= 0);
  disable("layer-mergeDown", at <= 0 || siblings[at - 1]!.kind === "adjustment");
}
export function refresh(): void {
  updatePanels();
  draw();
}
let shownSize = "";
export function fitIfNeeded(): void {
  if (`${doc.width}x${doc.height}` !== shownSize) ((shownSize = `${doc.width}x${doc.height}`), fit());
}
export const undo = () => !busy && !drag && doc.undo();
export const redo = () => !busy && !drag && doc.redo();

function anchorMenu(details: HTMLDetailsElement): void {
  const panel = details.querySelector("div")!, anchor = details.getBoundingClientRect();
  panel.style.top = `${anchor.bottom + 2}px`;
  panel.style.left = `${Math.max(4, Math.min(anchor.left, innerWidth - panel.offsetWidth - 4))}px`;
  panel.style.maxHeight = `${innerHeight - anchor.bottom - 8}px`;
}
function menu(key: Key, entries: [Key, () => void][]): HTMLElement {
  const details = h("details", { class: "menu", ontoggle: () => details.open && (document.querySelectorAll<HTMLDetailsElement>(".menu").forEach(m => m !== details && (m.open = false)), anchorMenu(details)) });
  details.append(h("summary", { id: `menu-${key}` }, t(key)), h("div", {}, ...entries.map(([label, run]) => button(label, () => ((details.open = false), run())))));
  return details;
}
export function build(): void {
  document.documentElement.lang = language;
  document.title = `${t("title")} · semio`;
  $("badge").textContent = t("badge");
  const languageButton = h("button", { type: "button", id: "cmd-language", "aria-label": t("language"), onclick: () => (setLanguage(language === "en" ? "de" : "en"), build()) }, language === "en" ? "DE" : "EN");
  const themeButton = h("button", { type: "button", id: "cmd-theme", "aria-label": t("theme"), title: t("theme"), onclick: () => (document.documentElement.dataset.theme = (document.documentElement.dataset.theme ?? (matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light")) === "dark" ? "light" : "dark") }, "◐");
  const arrow = (key: Key, run: () => void, path: string) => {
    const element = h("button", { type: "button", class: "icon", id: `cmd-${key}`, "aria-label": t(key), title: t(key), onclick: run });
    element.append(icon(path));
    return element;
  };
  $("bar").replaceChildren(
    menu("file", [["new", newDialog], ["open", openDialog], ["recent", () => void recentDialog()], ["saveProject", () => void saveProject()], ["export", exportDialog]]),
    arrow("undo", undo, "M9 14 4 9l5-5M4 9h11a5 5 0 0 1 0 10h-3"),
    arrow("redo", redo, "M15 14l5-5-5-5M20 9H9a5 5 0 0 0 0 10h3"),
    menu("edit", [["cut", () => void cut()], ["copy", () => void copy()], ["paste", () => void pasteCommand()]]),
    menu("select", [["selectAll", () => void selectAll()], ["deselect", deselect], ["invertSelection", () => void invertSelection()], ["clear", () => void removeSelection()], ["fillSelection", () => void fillWith(state.fg)], ["grow", () => morphDialog("grow")], ["shrink", () => morphDialog("shrink")], ["feather", () => morphDialog("feather")]]),
    menu("image", [["resize", resizeDialog], ["cropToSelection", () => doc.selection && cropTo(doc.selection.bounds)], ["rotateCw", () => void turn("rotateCw", "cw")], ["rotateCcw", () => void turn("rotateCcw", "ccw")], ["flipH", () => void turn("flipH", "flipH")], ["flipV", () => void turn("flipV", "flipV")], ["flatten", layerCommands.flatten]]),
    menu("layerMenu", [["group", layerCommands.group], ["addAdjustBrightness", () => addAdjustment("brightnessContrast")], ["addAdjustLevels", () => addAdjustment("levels")], ["addAdjustCurves", () => addAdjustment("curves")], ["addAdjustInvert", () => addAdjustment("invert")]]),
    menu("filter", [...(Object.keys(FILTERS) as Key[]).map(key => [key, () => filterDialog(key)] as [Key, () => void]), ["invert", () => void instant("invert", { kind: "invert" })], ["grayscale", () => void instant("grayscale", { kind: "grayscale" })]]),
    menu("viewMenu", [["zoomIn", () => zoomAt(1.25)], ["zoomOut", () => zoomAt(0.8)], ["fit", fit], ["actual", () => zoomAt(1 / view.zoom)]]),
    h("span", { class: "spacer" }), button("panels", () => document.body.classList.toggle("panels")), languageButton, themeButton,
  );
  $("tools").setAttribute("aria-label", t("tools"));
  $("tools").replaceChildren(...TOOLS.map(([tool, key, path]) => {
    const element = h("button", { type: "button", id: `tool-${tool}`, "data-tool": tool, "aria-label": t(tool), title: `${t(tool)} (${key})`, "aria-keyshortcuts": key, "aria-pressed": state.tool === tool, onclick: () => setTool(tool) });
    element.append(icon(path));
    return element;
  }));
  $("options").setAttribute("aria-label", t("options"));
  canvas.setAttribute("aria-label", `${t("canvas")}. ${t("keyboardHint")}`);
  canvas.setAttribute("role", "application");
  $("colors-title").textContent = t("colors");
  $("layers-title").textContent = t("layers");
  $("history-title").textContent = t("history");
  $("fg").setAttribute("aria-label", t("foreground"));
  $("bg").setAttribute("aria-label", t("background"));
  $("swap").setAttribute("aria-label", t("swap"));
  $("swap").title = `${t("swap")} (X)`;
  $("swatches").replaceChildren(...SWATCHES.map(color => h("button", { type: "button", style: `background:${color}`, "aria-label": `${t("swatch")} ${color}`, title: color, onclick: () => setColor(color), oncontextmenu: (event: Event) => (event.preventDefault(), setColor(color, true)) })));
  const actions: [keyof typeof layerCommands, string][] = [["addLayer", "M12 5v14M5 12h14"], ["group", "M3 6h6l2 2h10v11H3z"], ["duplicate", "M9 9h11v11H9zM15 9V4H4v11h5"], ["delete", "M4 7h16M10 7V4h4v3M6 7l1 13h10l1-13M10 11v5M14 11v5"], ["up", "M12 20V5M6 11l6-6 6 6"], ["down", "M12 4v15M6 13l6 6 6-6"], ["mergeDown", "M12 3v11M7 9l5 5 5-5M5 20h14"], ["flatten", "M4 14h16v6H4zM4 9h16M7 4h10"]];
  $("layer-actions").replaceChildren(...actions.map(([key, path]) => {
    const element = h("button", { type: "button", class: "icon", id: `layer-${key}`, "aria-label": t(key), title: t(key), onclick: () => !busy && layerCommands[key]() });
    element.append(icon(path));
    return element;
  }));
  $("drop-hint").textContent = t("drop");
  updateOptions();
  updatePanels();
  draw();
}
