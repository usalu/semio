/** 📂️ Opening, pasting, exporting, project files, recent documents and autosave. */
import { Layer, type Pixels } from "./doc.ts";
import { t } from "./i18n.ts";
import { PROGRESS, busy, task } from "./tasks.ts";
import { runOperation } from "./filters.ts";
import { clipboard, flats, insert, nextName, pasteInternal, placedLayer, resizeImage } from "./commands.ts";
import { fit } from "./render.ts";
import { drag } from "./input.ts";
import { $, choice, dialog, doc, field, h, notice, numberInput, rgb, size, state, status } from "./state.ts";
import { EXTENSION, pack, unpack, type Project } from "./project.ts";
import { HISTORY_BYTES, claim, clearAll, list, load, lockedElsewhere, newId, release, remove, save } from "./persist.ts";

const LIMIT = 16 * 1024 * 1024;
const REMEMBER = "semio-raster-document";
export const current = { id: newId(), name: "" };
let dirtySince = 0, saving = false, saveTimer = 0, ready = false, quota = false;

export const unsaved = () => !!dirtySince || saving;
export function schedule(): void {
  if (!ready || (!doc.entries.length && doc.origin === "newDocument" && !dirtySince && !sessionStorage.getItem(REMEMBER))) return;
  dirtySince++;
  clearTimeout(saveTimer);
  saveTimer = window.setTimeout(persist, 600);
}
async function attempt(): Promise<void> {
  const name = current.name || t("untitled");
  let result;
  try {
    result = await save(doc, current.id, name, quota ? 0 : HISTORY_BYTES);
  } catch (error) {
    if ((error as DOMException).name !== "QuotaExceededError" || quota) throw error;
    result = await save(doc, current.id, name, 0);
    quota = true;
    notice(t("quotaHistory"));
  }
  if (result === "conflict") {
    await adopt(newId(), `${name} (${t("copySuffix")})`);
    notice(t("changedElsewhere"));
    return attempt();
  }
  sessionStorage.setItem(REMEMBER, current.id);
  status(result.dropped ? `${t("saved")} · ${result.steps} ${t("historySteps")}` : t("saved"));
}
async function persist(): Promise<void> {
  clearTimeout(saveTimer);
  if (!ready || saving || busy || drag) return void (saveTimer = window.setTimeout(persist, 600));
  if (!dirtySince) return;
  saving = true;
  const version = dirtySince;
  try {
    await attempt();
    if (version === dirtySince) dirtySince = 0;
    else saveTimer = window.setTimeout(persist, 600);
  } catch (error) {
    notice(t((error as DOMException).name === "QuotaExceededError" ? "quotaFull" : "saveFailed"));
  }
  saving = false;
}
async function flush(): Promise<void> {
  for (let i = 0; i < 200 && (saving || dirtySince); i++) {
    if (saving) await new Promise(resolve => setTimeout(resolve, 50));
    else await persist();
    if (!saving && dirtySince && i > 2) break;
  }
}
async function adopt(id: string, name: string): Promise<void> {
  release(current.id);
  current.id = id;
  current.name = name;
  await claim(id);
}
async function beginDocument(name: string): Promise<void> {
  await flush();
  await adopt(newId(), name);
  sessionStorage.setItem(REMEMBER, current.id);
}

export function newDocument(width: number, height: number, fill: string | null): void {
  const layer = new Layer(t("background_layer"), width, height);
  if (fill) {
    const [r, g, b] = rgb(fill);
    new Uint32Array(layer.data.buffer).fill((255 << 24 | b << 16 | g << 8 | r) >>> 0);
    layer.flush();
  }
  doc.load({ width, height, layers: [layer], origin: "newDocument" });
  fit();
}

async function decode(blob: Blob): Promise<{ data: Pixels; width: number; height: number; original: [number, number] }> {
  const bitmap = await createImageBitmap(blob, { premultiplyAlpha: "none" });
  const original: [number, number] = [bitmap.width, bitmap.height];
  const factor = Math.min(1, Math.sqrt(LIMIT / (bitmap.width * bitmap.height)), 16384 / Math.max(bitmap.width, bitmap.height));
  const width = Math.max(1, Math.floor(bitmap.width * factor)), height = Math.max(1, Math.floor(bitmap.height * factor));
  const paint = h("canvas", { width, height }).getContext("2d", { willReadFrequently: true })!;
  paint.drawImage(bitmap, 0, 0, width, height);
  bitmap.close();
  return { data: paint.getImageData(0, 0, width, height).data, width, height, original };
}
function scaledNotice(image: { width: number; height: number; original: [number, number] }): void {
  if (image.width !== image.original[0] || image.height !== image.original[1]) notice(`${t("downscaled")}: ${image.original[0]} × ${image.original[1]} → ${image.width} × ${image.height}`);
}
export async function openImage(blob: Blob, name: string, asLayer = false): Promise<void> {
  const started = performance.now();
  try {
    if (name.endsWith(EXTENSION)) {
      const project = unpack(await runOperation<Project>("decodeProject", [blob]).result);
      await beginDocument(name.slice(0, -EXTENSION.length));
      doc.load({ ...project, origin: "openedProject" });
    } else {
      const image = await decode(blob);
      scaledNotice(image);
      if (asLayer) return void doc.run("paste", () => insert(placedLayer(name, image.data, { x: Math.round((doc.width - image.width) / 2), y: Math.round((doc.height - image.height) / 2), w: image.width, h: image.height })));
      await beginDocument(name);
      doc.load({ width: image.width, height: image.height, layers: [new Layer(name, image.width, image.height, image.data)], origin: "openedImage" });
    }
    fit();
    status(`${name} · ${Math.round(performance.now() - started)} ms`);
  } catch (error) {
    console.warn(error);
    status(t("failed"));
  }
}
export async function pasteImage(file: File | undefined): Promise<void> {
  if (!file) return void pasteInternal();
  if (clipboard) {
    const image = await decode(file);
    if (image.width === clipboard.rect.w && image.height === clipboard.rect.h) return void pasteInternal();
  }
  await openImage(file, t("paste"), doc.entries.length > 0);
}
export async function pasteCommand(): Promise<void> {
  if (clipboard) return void pasteInternal();
  try {
    for (const item of await navigator.clipboard.read()) {
      const type = item.types.find(value => value.startsWith("image/"));
      if (type) return await openImage(await item.getType(type), t("paste"), doc.entries.length > 0);
    }
  } catch {}
  status(t("nothingToPaste"));
}
export const openDialog = () => $<HTMLInputElement>("file").click();

function download(blob: Blob, name: string): void {
  const link = h("a", { href: URL.createObjectURL(blob), download: name });
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 10000);
}
export async function saveProject(): Promise<void> {
  if (busy) return;
  await task("saveProject", async run => {
    const blob = await run<Blob>("encodeProject", [pack(doc), PROGRESS]);
    download(blob, `${current.name.replace(/\.\w+$/, "") || "image"}${EXTENSION}`);
  });
}
export const exportBlob = (type: string, quality: number): Promise<Blob> => runOperation<Blob>("render", [flats(doc.layers, []), size(), type, quality, PROGRESS]).result;
export const encodeBlob = (): Promise<Blob> => runOperation<Blob>("encodeProject", [pack(doc), PROGRESS]).result;
export function exportDialog(): void {
  const webp = h("canvas", { width: 1, height: 1 }).toDataURL("image/webp").startsWith("data:image/webp");
  const format = choice("image/png", [["image/png", "PNG"], ["image/jpeg", "JPEG"], ...(webp ? ([["image/webp", "WebP"]] as [string, string][]) : [])]);
  const quality = h("input", { type: "range", min: "0.1", max: "1", step: "0.01", value: "0.92" });
  dialog("export", [field("format", format), field("quality", quality)], { label: "export", apply: async () => {
    const started = performance.now();
    const type = format.value, amount = Number(quality.value);
    void task("export", run => run<Blob>("render", [flats(doc.layers, []), size(), type, amount, PROGRESS])).then(blob => {
      if (!blob) return;
      download(blob, `image.${type.split("/")[1]!.replace("jpeg", "jpg")}`);
      status(`${t("exported")} · ${(blob.size / 1048576).toFixed(2)} MB · ${Math.round(performance.now() - started)} ms`);
    });
  } });
}
export function newDialog(): void {
  const width = numberInput(1920, 1, 8192), height = numberInput(1080, 1, 8192);
  const background = choice("white", [["white", t("white")], ["transparent", t("transparent")], ["foreground", t("foregroundFill")]]);
  dialog("new", [field("width", width), field("height", height), field("fillWith", background)], { label: "ok", apply: () => {
    const w = Number(width.value) | 0, h2 = Number(height.value) | 0;
    if (w < 1 || h2 < 1 || w > 8192 || h2 > 8192 || w * h2 > LIMIT) return false;
    return beginDocument("").then(() => {
      newDocument(w, h2, background.value === "white" ? "#ffffff" : background.value === "foreground" ? state.fg : null);
      dirtySince++;
      void persist();
    });
  } });
}
export function resizeDialog(): void {
  const width = numberInput(doc.width, 1, 8192), height = numberInput(doc.height, 1, 8192);
  const ratio = h("input", { type: "checkbox", checked: true });
  const aspect = doc.width / doc.height;
  width.oninput = () => ratio.checked && (height.value = String(Math.max(1, Math.round(Number(width.value) / aspect))));
  height.oninput = () => ratio.checked && (width.value = String(Math.max(1, Math.round(Number(height.value) * aspect))));
  dialog("resize", [field("width", width), field("height", height), field("keepRatio", ratio)], { apply: () => {
    const w = Number(width.value) | 0, h2 = Number(height.value) | 0;
    if (w < 1 || h2 < 1 || w > 8192 || h2 > 8192 || w * h2 > LIMIT) return false;
    void resizeImage(w, h2);
  } });
}

async function openStored(id: string): Promise<boolean> {
  const free = await claim(id);
  const stored = await load(id);
  if (!stored) return false;
  if (current.id !== id) release(current.id);
  current.id = free ? id : newId();
  current.name = free ? stored.name : `${stored.name} (${t("copySuffix")})`;
  if (!free) (await claim(current.id), notice(t("openElsewhereCopy")));
  sessionStorage.setItem(REMEMBER, current.id);
  doc.load({ ...stored });
  dirtySince = 0;
  if (!free) (dirtySince++, void persist());
  fit();
  return true;
}
export async function recentDialog(): Promise<void> {
  await flush();
  const [documents, locked] = [await list(), await lockedElsewhere()];
  const items = documents.map(entry => {
    let armed = false;
    const open = h("button", { type: "button", class: "name", "data-document": entry.id, "aria-current": entry.id === current.id, onclick: () => (box.close(), entry.id !== current.id && void flush().then(() => openStored(entry.id))) }, `${entry.name} · ${entry.width} × ${entry.height} · ${new Date(entry.updated).toLocaleString()} · ${(entry.bytes / 1048576).toFixed(1)} MB${locked.has(entry.id) ? ` · ${t("openInOtherTab")}` : ""}`);
    const erase = h("button", { type: "button", "data-remove": entry.id, disabled: entry.id === current.id || locked.has(entry.id), onclick: () => {
      if (!armed) return void ((armed = true), (erase.textContent = t("confirmDelete")));
      void remove(entry.id).then(() => item.remove());
    } }, t("removeDocument"));
    const item = h("li", { class: "row" }, open, erase);
    return item;
  });
  const box = dialog("recent", [documents.length ? h("ul", { id: "recent-list" }, ...items) : h("p", {}, t("noRecent"))], {});
}

export async function restoreSession(): Promise<void> {
  try {
    const remembered = sessionStorage.getItem(REMEMBER);
    const documents = await list();
    if (remembered && documents.some(d => d.id === remembered)) {
      if (!(await claim(remembered))) await new Promise(resolve => setTimeout(resolve, 300));
      await openStored(remembered);
    } else if (documents.length) {
      const locked = await lockedElsewhere();
      const free = documents.find(d => !locked.has(d.id));
      if (documents.length && locked.has(documents[0]!.id)) notice(t("latestElsewhere"));
      else if (free) await openStored(free.id);
    }
    if (current.name === "") await claim(current.id);
  } catch (error) {
    console.warn(error);
    notice(t("saveFailed"));
  }
  ready = true;
  document.body.dataset.ready = "true";
}
export async function forget(): Promise<void> {
  clearTimeout(saveTimer);
  dirtySince = 0;
  while (saving) await new Promise(resolve => setTimeout(resolve, 20));
  sessionStorage.removeItem(REMEMBER);
  await clearAll();
}
