/** 📤️ Exports the playground as one SVG: draws every placement through the shared evaluator, composes them at true paper offsets and hands the file to the browser.
 *
 * Progress is reported per placement and the loop yields to the browser between placements, so the page stays responsive and `signal` stops the job at the next placement.
 *
 * @see ../🧱️compose/🟦️.ts — the pure composition
 * @see ../../🧮️pipeline/🟦️.ts — `figureFrame`
 */
import { mmPerMetre, writeSvg } from "@teaching/staffage";
import type { Asset, DrawingItem, DrawingScene, JobControl, Language, StyleId, Styling, Text, View, PlanarViewpoint } from "@teaching/staffage";
import type { PdfPlacement } from "../../../../../🔨️modules/📤️export/📕️pdf/🟦️.ts";
import { figureFrame } from "../../🧮️pipeline/🟦️.ts";
import type { Background, Placement } from "../../💾️persistence/🟦️.ts";
import { routePlayback } from "../🎞️timeline/🟦️.ts";
import { extentM } from "../📐️geometry/🟦️.ts";
import { MARGIN_MM, aboveGroundMm, belowGroundMm, composeSvg, linePosition, type ComposedPart } from "../🧱️compose/🟦️.ts";

/** 🧾️ What an export needs. */
export type CompositionExport = { readonly placements: readonly Placement[]; readonly assets: ReadonlyMap<string, Asset>; readonly scale: number; readonly view: View; readonly style?: StyleId; readonly stylings?: ReadonlyMap<string, Styling>; readonly viewpoint: PlanarViewpoint; readonly background: Background; readonly lengthM: number; readonly depthM: number; readonly language: Language; readonly timeS: number; readonly timelineS: number; readonly title: string };

const yieldToBrowser = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 0));
const label: Text = { en: "Drawing placements", de: "Platzierungen werden gezeichnet" };

/** 📐️ Converts the composition's paper dimensions to pixels, preserving its aspect ratio within the browser canvas limit. */
export function compositionRasterSize(svg: string, pixelsPerMm: number): { readonly widthPx: number; readonly heightPx: number } {
  const root = /<svg\b[^>]*\bwidth="([\d.]+)mm"[^>]*\bheight="([\d.]+)mm"/u.exec(svg);
  if (root === null || !Number.isFinite(pixelsPerMm) || pixelsPerMm <= 0) throw new Error("Invalid composition dimensions or raster resolution");
  const width = Number(root[1]) * pixelsPerMm, height = Number(root[2]) * pixelsPerMm;
  const fit = Math.min(1, 8192 / Math.max(width, height));
  return { widthPx: Math.max(1, Math.round(width * fit)), heightPx: Math.max(1, Math.round(height * fit)) };
}

type DrawnPart = ComposedPart & { readonly scene: DrawingScene };

async function drawComposition(job: CompositionExport, control: JobControl, svg = true): Promise<DrawnPart[]> {
  const parts: DrawnPart[] = [];
  const extent = { lengthM: job.lengthM, depthM: job.depthM };
  const drawable = job.placements
    .filter((placement) => job.assets.has(placement.asset))
    .map((placement) => { const asset = job.assets.get(placement.asset)!; const playback = routePlayback(asset, placement, job.timeS, job.timelineS); return { placement, asset, playback, position: linePosition(job.viewpoint, playback.position, extent) }; })
    .sort((a, b) => a.position.nearness - b.position.nearness);
  for (const [index, { placement, asset, playback, position }] of drawable.entries()) {
    control.signal?.throwIfAborted();
    await yieldToBrowser();
    control.signal?.throwIfAborted();
    const query = playback.query;
    const styling = job.stylings?.get(placement.asset);
    const chosen = styling?.style.id === job.style ? styling : undefined;
    const { scene, state } = figureFrame(asset, query, { view: job.view, style: chosen?.style.id ?? "realistic", ...(chosen && { styling: chosen }), viewpoint: job.viewpoint, scale: { denominator: job.scale }, language: job.language, transparent: true, annotations: { dimensions: false, scaleBar: false, legend: false, labels: false, ground: false } });
    const yawDeg = placement.yawDeg + playback.heading;
    const mirrored = job.viewpoint === "elevation" && placement.mirrored !== (Math.cos(yawDeg * Math.PI / 180) < 0);
    const planTurn = job.viewpoint === "plan" && (yawDeg !== 0 || placement.mirrored) ? { yawDeg, mirrored: placement.mirrored } : undefined;
    const rootM = job.viewpoint === "front" ? 0 : state.bones[asset.rig.root]?.origin.x ?? 0;
    parts.push({ id: placement.id, asset: asset.id, title: asset.title[job.language], xM: position.horizontalM, liftM: position.liftM, mirrored, ...(planTurn && { planTurn }), scene, markup: svg ? writeSvg(scene) : "", widthMm: scene.widthMm, heightMm: scene.heightMm, originXMm: scene.metadata.origin.xMm + rootM * scene.metadata.mmPerMetre, originYMm: scene.metadata.origin.yMm });
    control.progress?.(index + 1, drawable.length, label);
  }
  return parts;
}

/** 🖼️ Draws and composes the playground; rejects with an `AbortError` when cancelled. */
export async function exportComposition(job: CompositionExport, control: JobControl = {}): Promise<string> {
  const parts = await drawComposition(job, control);
  return composeSvg(parts, { scale: job.scale, view: job.view, viewpoint: job.viewpoint, lengthM: extentM(job.viewpoint, job).acrossM, background: job.background, language: job.language, title: job.title });
}

/** 📕️ Prepares the vector PDF page and the same placed scenes used by the SVG composition. */
export async function prepareCompositionPdf(job: CompositionExport, control: JobControl = {}): Promise<{ readonly page: DrawingScene; readonly parts: readonly PdfPlacement[] }> {
  const parts = await drawComposition(job, control, false);
  if (parts.length === 0) throw new Error("No drawable placements");
  const k = mmPerMetre({ denominator: job.scale }), pt = 72 / 25.4;
  const length = extentM(job.viewpoint, job).acrossM;
  const ground = MARGIN_MM + aboveGroundMm(parts, job.scale);
  const width = 2 * MARGIN_MM + length * k, height = ground + MARGIN_MM + 8 + belowGroundMm(parts, job.scale);
  const palette = job.background === "dark" ? { background: "#0b1a1f", ink: "#e8e4d4" } : job.background === "paper" ? { background: "#f4efe1", ink: "#1b1b1b" } : { background: "#ffffff", ink: "#1b1b1b" };
  const items: DrawingItem[] = [{ kind: "path", id: "ground", commands: [{ op: "M", x: MARGIN_MM, y: ground }, { op: "L", x: MARGIN_MM + length * k, y: ground }], stroke: { color: palette.ink, widthMm: 0.5 } }];
  const step = job.scale >= 500 ? 5 : job.scale >= 200 ? 2 : 1;
  for (let metre = 0; metre <= length + 1e-9; metre += step) {
    const x = MARGIN_MM + metre * k;
    items.push({ kind: "path", id: `tick-${metre}`, commands: [{ op: "M", x, y: ground }, { op: "L", x, y: ground + 2.5 }], stroke: { color: palette.ink, widthMm: 0.18 } }, { kind: "text", id: `label-${metre}`, x, y: ground + 6, text: `${metre} m`, sizeMm: 2.5, color: palette.ink, anchor: "middle" });
  }
  const first = parts[0]!.scene;
  const page: DrawingScene = { ...first, widthMm: width, heightMm: height, background: job.background === "transparent" ? null : palette.background, layers: [{ id: "ground", title: { en: "Ground and scale", de: "Boden und Massstab" }, items }], legends: [], metadata: { ...first.metadata, asset: "playground", title: { en: job.title, de: job.title }, timeS: job.timeS } };
  const placements = parts.map((part): PdfPlacement => {
    const angle = -(part.planTurn?.yawDeg ?? 0) * Math.PI / 180;
    const mirror = part.planTurn?.mirrored ? -1 : 1;
    const a = part.planTurn ? Math.cos(angle) : part.mirrored ? -1 : 1, b = part.planTurn ? -Math.sin(angle) * mirror : 0;
    const c = part.planTurn ? Math.sin(angle) : 0, d = part.planTurn ? Math.cos(angle) * mirror : 1;
    const gx = MARGIN_MM + part.xM * k, gy = ground - (part.liftM ?? 0) * k;
    const e = pt * (gx - a * part.originXMm + b * (part.heightMm - part.originYMm));
    const f = pt * (height - gy + c * part.originXMm - d * (part.heightMm - part.originYMm));
    return { scene: part.scene, matrix: [a, -c, -b, d, e, f] };
  });
  return { page, parts: placements };
}

/** 📕️ Writes the current composition as vector PDF in a cancellable worker. */
export async function exportCompositionPdf(job: CompositionExport, control: JobControl = {}): Promise<Blob> {
  const prepared = await prepareCompositionPdf(job, control);
  control.signal?.throwIfAborted();
  control.progress?.(0, 1, { en: "Writing PDF", de: "PDF wird geschrieben" });
  control.signal?.throwIfAborted();
  return new Promise((resolve, reject) => {
    let worker: Worker;
    try { worker = new Worker(new URL("./📕️pdf/🧵️worker/🟦️.ts", import.meta.url), { type: "module" }); }
    catch (error) { reject(error); return; }
    const finish = (): void => { control.signal?.removeEventListener("abort", abort); worker.terminate(); };
    const abort = (): void => { finish(); reject(control.signal?.reason ?? new DOMException("Aborted", "AbortError")); };
    control.signal?.addEventListener("abort", abort, { once: true });
    worker.onmessage = (event: MessageEvent<{ type: "done"; bytes: ArrayBuffer } | { type: "error"; message: string }>): void => {
      finish();
      if (event.data.type === "error") reject(new Error(event.data.message));
      else { control.progress?.(1, 1, { en: "PDF written", de: "PDF geschrieben" }); resolve(new Blob([event.data.bytes], { type: "application/pdf" })); }
    };
    worker.onerror = (event): void => { finish(); reject(new Error(event.message)); };
    try { worker.postMessage(prepared); } catch (error) { finish(); reject(error); }
  });
}

/** 💾️ Offers text as a file download. */
export function downloadText(filename: string, text: string, mime = "image/svg+xml"): void {
  downloadBlob(filename, new Blob([text], { type: mime }));
}

/** 💾️ Offers a binary or text blob as a file download. */
export function downloadBlob(filename: string, blob: Blob): void {
  const url = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = url;
  link.download = filename;
  document.body.append(link);
  link.click();
  link.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}
