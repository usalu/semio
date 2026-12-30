/** 🏭️ Prepares a playground composition from its authored placements. */
import type { Asset, Language, StyleId, Styling, View } from "@teaching/staffage";
import type { ModelDocument } from "../../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import type { Placement } from "../../../💾️persistence/🟦️.ts";
import type { SeasonLabel } from "../../../🌍️conditions/🟦️.ts";
import { prepareModel, type PrepareControl } from "../../../🧊️spatial/🏭️prepare/🟦️.ts";
import { clipOf, restQuery, routeClips, routePlayback, routePlaybackTimes, windowEndS, playable } from "../../🎞️timeline/🟦️.ts";
import { composePlayground, type Floor, type Part } from "../🧩️compose/🟦️.ts";

/** 🧾️ The cloneable source of a composed playground model. */
export type PlaygroundPreparation = {
  readonly placements: readonly Placement[];
  readonly assets: ReadonlyMap<string, Asset>;
  readonly scale: number;
  readonly view: View;
  readonly style: StyleId;
  readonly stylings?: ReadonlyMap<string, Styling>;
  readonly language: Language;
  readonly timelineS: number;
  /** 🍂️ The season the plants are in, named in the title of the model. */
  readonly season?: SeasonLabel;
};

/** 🟫️ The floor under the placements, including a margin and metre grid. */
export function floorOf(placements: readonly Placement[], assets: ReadonlyMap<string, Asset>): Floor {
  const margin = 1.5;
  const boxes = placements.map((placement) => {
    const asset = assets.get(placement.asset);
    const reach = Math.max(asset?.dimensions.widthM ?? 0.5, asset?.dimensions.depthM ?? 0.5) / 2;
    return { minX: placement.xM - reach, maxX: placement.xM + reach, minZ: placement.zM - reach, maxZ: placement.zM + reach };
  });
  const minX = Math.min(...boxes.map((box) => box.minX), 0) - margin;
  const maxX = Math.max(...boxes.map((box) => box.maxX), 0) + margin;
  const minZ = Math.min(...boxes.map((box) => box.minZ), 0) - margin;
  const maxZ = Math.max(...boxes.map((box) => box.maxZ), 0) + margin;
  const grow = (low: number, high: number): readonly [number, number] => (high - low >= 4 ? [low, high] : [(low + high) / 2 - 2, (low + high) / 2 + 2]);
  const [lowX, highX] = grow(minX, maxX);
  const [lowZ, highZ] = grow(minZ, maxZ);
  return { minXM: Math.floor(lowX), maxXM: Math.ceil(highX), minZM: Math.floor(lowZ), maxZM: Math.ceil(highZ), stepM: 1 };
}

/** 🧩️ Builds all placements, preserving timeline, route, style, and model variants. */
export async function preparePlayground(request: PlaygroundPreparation, control: PrepareControl = {}, prepare: typeof prepareModel = prepareModel): Promise<ModelDocument> {
  const { placements, assets, scale, view, style, stylings, language, timelineS, season } = request;
  const parts: Part[] = [];
  let reported = 0;
  for (const [index, placement] of placements.entries()) {
    control.signal?.throwIfAborted();
    const asset = assets.get(placement.asset);
    if (asset === undefined) throw new Error(`Missing asset: ${placement.asset}`);
    const styling = style === "realistic" ? undefined : stylings?.get(placement.asset);
    const chosen = playable(asset, placement.pick);
    const query = placement.holdS === null ? restQuery(asset, chosen) : routePlayback(asset, placement, 0, timelineS).query;
    const base = { view, style: styling === undefined ? "realistic" as const : style, ...(styling === undefined ? {} : { styling }), scale, language, scales: [scale] };
    const routeWindows = routeClips(asset, placement, chosen, timelineS);
    const candidates = [...new Set(routeWindows.flatMap((entry) => entry.pick?.kind === "clip" ? [entry.pick.clip] : []))].filter((id) => query.kind !== "clip" || query.clip !== id);
    const steps = 1 + candidates.length;
    let step = 0;
    const partControl: PrepareControl = { signal: control.signal, progress: (fraction, phase) => {
      reported = Math.max(reported, (index + (step + fraction) / steps) / placements.length);
      control.progress?.(reported, phase);
    } };
    const mergeById = <T extends { readonly id: string }>(first: readonly T[], next: readonly T[]): readonly T[] => { const seen = new Set(first.map((item) => item.id)); return [...first, ...next.filter((item) => !seen.has(item.id))]; };
    let document = await prepare(asset, { ...base, query }, partControl);
    for (const id of candidates) {
      step++;
      if (document.animations.some((animation) => animation.id === id)) continue;
      const phaseDocument = await prepare(asset, { ...base, query: { kind: "clip", clip: id, timeS: 0 } }, partControl);
      const scenes = [...(document.scenes ?? [])];
      for (const scene of phaseDocument.scenes ?? []) {
        const index = scenes.findIndex((entry) => entry.id === scene.id);
        if (index < 0) scenes.push(scene);
        else scenes[index] = { ...scenes[index]!, nodes: [...new Set([...scenes[index]!.nodes, ...scene.nodes])] };
      }
      document = { ...document, nodes: mergeById(document.nodes, phaseDocument.nodes), solids: mergeById(document.solids, phaseDocument.solids), meshes: mergeById(document.meshes, phaseDocument.meshes), skins: mergeById(document.skins, phaseDocument.skins), materials: mergeById(document.materials, phaseDocument.materials), variants: mergeById(document.variants, phaseDocument.variants), scenes, animations: mergeById(document.animations, phaseDocument.animations) };
    }
    const segments = placement.holdS !== null && query.kind === "clip" ? [{ animation: query.clip, window: { startS: 0, endS: timelineS, speed: 1, offsetS: 0, loop: placement.loop, holdS: query.timeS, clipS: clipOf(asset, { kind: "clip", clip: query.clip })?.durationS ?? 0 } }] : routeWindows.flatMap((entry) => {
      const phaseClip = clipOf(asset, entry.pick);
      return phaseClip === undefined ? [] : [{ animation: phaseClip.id, window: { startS: entry.startS, endS: entry.endS, speed: entry.speed, offsetS: entry.offsetS, loop: entry.timing === "dwell" ? false : placement.loop, holdS: placement.holdS, clipS: phaseClip.durationS } }];
    });
    const clip = clipOf(asset, chosen);
    parts.push({
      id: placement.id, document, xM: placement.xM, zM: placement.zM, yawDeg: placement.yawDeg, route: placement,
      ...((routePlayback(asset, placement, 0, timelineS).mode === "authored" || routeWindows.some((window) => window.facing === "backward")) ? { routeSample: { times: routePlaybackTimes(asset, placement, timelineS), at: (timeS: number) => routePlayback(asset, placement, timeS, timelineS) } } : {}),
      segments, animation: query.kind === "clip" ? query.clip : null, pose: query.kind === "pose" ? query.pose : null,
      window: clip === undefined ? null : { startS: placement.startS, endS: windowEndS(placement, timelineS), speed: placement.speed, offsetS: placement.offsetS, loop: placement.loop, holdS: placement.holdS, clipS: clip.durationS },
      plantNode: asset.rig.root,
    });
  }
  control.signal?.throwIfAborted();
  control.progress?.(1, "scene");
  const document = composePlayground(parts, { id: "playground", timelineS, floor: floorOf(placements, assets) });
  return season === undefined ? document : { ...document, title: { en: `${document.title.en} · ${season.text.en}`, de: `${document.title.de} · ${season.text.de}` } };
}
