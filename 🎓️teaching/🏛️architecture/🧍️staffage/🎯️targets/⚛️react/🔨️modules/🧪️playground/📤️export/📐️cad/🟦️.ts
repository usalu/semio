/** 📐️ A playground's planar CAD scene at the current shared timeline instant, in model metres. */
import { DwgUnavailableError, modelScene } from "@teaching/staffage";
import type { JobControl, ModelLayer, ModelScene, PlanarViewpoint, Point, Text } from "@teaching/staffage";
import { evaluateState, structureOf } from "../../../🧮️pipeline/🟦️.ts";
import { linePosition } from "../../🧱️compose/🟦️.ts";
import { routePlayback } from "../../🎞️timeline/🟦️.ts";
import type { CompositionExport } from "../🟦️.ts";

/** 📐️ A placed CAD drawing in its asset-local coordinates. */
export type CadPart = { readonly scene: ModelScene; readonly xM: number; readonly liftM: number; readonly rootM: number; readonly yawDeg: number; readonly mirrored: boolean };

/** 🧭️ Transforms an asset-local point into the playground's projected model coordinates. */
export function cadPoint(point: Point, part: Pick<CadPart, "xM" | "liftM" | "rootM" | "yawDeg" | "mirrored">, viewpoint: PlanarViewpoint): Point {
  const x = point.x - (viewpoint === "front" ? 0 : part.rootM);
  if (viewpoint === "plan") {
    const angle = part.yawDeg * Math.PI / 180, lateral = point.y * (part.mirrored ? -1 : 1);
    return { x: part.xM + x * Math.cos(angle) - lateral * Math.sin(angle), y: part.liftM + x * Math.sin(angle) + lateral * Math.cos(angle) };
  }
  const flipped = viewpoint === "elevation" && part.mirrored !== (Math.cos(part.yawDeg * Math.PI / 180) < 0);
  return { x: part.xM + x * (flipped ? -1 : 1), y: part.liftM + point.y };
}

/** 🧩️ Merges placed model-space layers without scaling their metre coordinates. */
export function composePlanarCad(parts: readonly CadPart[], viewpoint: PlanarViewpoint, timeS: number): ModelScene {
  if (parts.length === 0) throw new Error("No drawable placements");
  const layers = new Map<string, { name: string; aci: number; lineweight: number; polylines: ModelLayer["polylines"][number][]; texts: ModelLayer["texts"][number][] }>();
  for (const part of parts) for (const layer of part.scene.layers) {
    const target = layers.get(layer.name) ?? { name: layer.name, aci: layer.aci, lineweight: layer.lineweight, polylines: [], texts: [] };
    target.polylines.push(...layer.polylines.map((line) => ({ ...line, points: line.points.map((point) => cadPoint(point, part, viewpoint)) })));
    target.texts.push(...layer.texts.map((text) => ({ ...text, at: cadPoint(text.at, part, viewpoint), rotationDeg: (text.rotationDeg ?? 0) + (viewpoint === "plan" ? part.yawDeg : 0) })));
    layers.set(layer.name, target);
  }
  return { units: "m", asset: "playground", timeS, representation: parts[0]!.scene.representation, layers: [...layers.values()] };
}

const label: Text = { en: "Drawing placements", de: "Platzierungen werden gezeichnet" };
const yieldToBrowser = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 0));

/** 🏗️ Evaluates and projects every placement at the requested playhead, yielding between placements. */
export async function playgroundCadScene(job: CompositionExport, control: JobControl = {}): Promise<ModelScene> {
  if (job.view === "thermal") throw new Error("Thermal colour fields are not supported in planar CAD export.");
  const parts: CadPart[] = [];
  const placements = job.placements.filter((placement) => job.assets.has(placement.asset));
  for (const [index, placement] of placements.entries()) {
    control.signal?.throwIfAborted();
    await yieldToBrowser();
    control.signal?.throwIfAborted();
    const asset = job.assets.get(placement.asset)!;
    const playback = routePlayback(asset, placement, job.timeS, job.timelineS);
    const query = playback.query;
    const styling = job.stylings?.get(placement.asset);
    const state = evaluateState(asset, query, { kind: "scale", scale: { denominator: job.scale } }, styling?.style.id === job.style ? styling : undefined);
    const position = linePosition(job.viewpoint, playback.position, job);
    parts.push({ scene: modelScene(state, { viewpoint: job.viewpoint, ground: false, ...(job.view === "forces" || job.view === "moments" ? { analysis: { structure: structureOf(state) }, diagrams: job.view === "moments" ? ["moment"] : [] } : {}) }), xM: position.horizontalM, liftM: position.liftM, rootM: state.bones[asset.rig.root]?.origin.x ?? 0, yawDeg: placement.yawDeg + playback.heading, mirrored: placement.mirrored });
    control.progress?.(index + 1, placements.length + 1, label);
  }
  return composePlanarCad(parts, job.viewpoint, job.timeS);
}

/** 📤️ The two CAD formats of the composed planar scene. */
export type PlanarCadFormat = "dwg" | "dxf";
export type PlanarCadResult =
  | { readonly type: "done"; readonly bytes: ArrayBuffer }
  | { readonly type: "unavailable"; readonly missing: string; readonly reason: Text }
  | { readonly type: "error"; readonly message: string };

/** 📦️ Exports the current scene with a cancellable worker for CAD serialization. */
export async function exportPlanarCad(job: CompositionExport, format: PlanarCadFormat, control: JobControl = {}): Promise<Blob> {
  const scene = await playgroundCadScene(job, control);
  control.signal?.throwIfAborted();
  return new Promise((resolve, reject) => {
    let worker: Worker;
    try { worker = new Worker(new URL("./🧵️worker/🟦️.ts", import.meta.url), { type: "module" }); }
    catch (error) { reject(error); return; }
    const finish = (): void => { control.signal?.removeEventListener("abort", abort); worker.terminate(); };
    const abort = (): void => { finish(); reject(control.signal?.reason ?? new DOMException("Aborted", "AbortError")); };
    control.signal?.addEventListener("abort", abort, { once: true });
    worker.onmessage = (event: MessageEvent<PlanarCadResult>): void => {
      finish();
      if (event.data.type === "unavailable") reject(new DwgUnavailableError(event.data.missing, event.data.reason));
      else if (event.data.type === "error") reject(new Error(event.data.message));
      else { control.progress?.(1, 1, { en: "CAD export complete", de: "CAD-Export abgeschlossen" }); resolve(new Blob([event.data.bytes], { type: format === "dxf" ? "application/dxf" : "application/acad" })); }
    };
    worker.onerror = (event): void => { finish(); reject(new Error(event.message)); };
    try { worker.postMessage({ scene, format, title: job.title }); }
    catch (error) { finish(); reject(error); }
  });
}
