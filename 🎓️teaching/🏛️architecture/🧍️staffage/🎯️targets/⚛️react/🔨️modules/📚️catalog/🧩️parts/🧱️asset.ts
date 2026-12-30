/** 🧱️ An indexed asset whose authored volumes are hydrated explicitly. */
import type { Asset, ScaleVolume } from "@teaching/staffage";
import { inflateZlib } from "../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/📤️export/🎬️fbx/🗜️deflate/🟦️.ts";
import { VolumePartCache, volumeOfPart, type PartControl, type PartSource } from "./🟦️.ts";

/** 🗂️ The compressed header, drawing data and scale identities of one asset revision. */
export type IndexedAssetPayload = {
  readonly header: string;
  readonly drawings?: Readonly<Record<string, string>>;
  readonly index: { readonly revision: string; readonly volumes: readonly { readonly denominator: number; readonly status: "authored" | "unavailable" }[] };
};

type State = { readonly base: Asset; readonly index: IndexedAssetPayload["index"]; readonly cache: VolumePartCache; readonly loaded: Set<number> };
const indexed = new WeakMap<Asset, State>();

/** 🪴️ A view whose volumes are derived lazily from a source shares its hydration state. */
export function derivedAsset(source: Asset, view: Asset): Asset {
  const state = indexed.get(source);
  if (state !== undefined) indexed.set(view, state);
  return view;
}
const decode = (text: string): unknown => JSON.parse(new TextDecoder().decode(inflateZlib(Uint8Array.from(atob(text), (character) => character.charCodeAt(0)))));

/** 📖️ Creates a status-readable asset which refuses access to unhydrated volume bodies; whoever only lists a volume, as the development build of React does with every property it is given, does not meet them. */
export function indexedAsset(payload: IndexedAssetPayload, source: PartSource): Asset {
  const asset = decode(payload.header) as Asset;
  const volumes: Record<string, ScaleVolume> = {};
  for (const { denominator, status } of payload.index.volumes) {
    if (status === "unavailable") volumes[String(denominator)] = { status, denominator } as ScaleVolume;
    else {
      const placeholder = { status, denominator };
      for (const key of ["body", "thermal", "structure", "decisions"]) Object.defineProperty(placeholder, key, { enumerable: false, get: () => { throw new Error(`Volume 1:${denominator} is not loaded`); } });
      Object.defineProperty(volumes, String(denominator), { enumerable: true, configurable: true, value: placeholder });
    }
  }
  Object.defineProperty(asset, "volumes", { enumerable: true, value: volumes });
  for (const [scale, text] of Object.entries(payload.drawings ?? {})) {
    const representation = asset.representations[scale as keyof Asset["representations"]];
    Object.defineProperty(representation, "geometry", { enumerable: true, configurable: true, get() {
      const value = decode(text);
      Object.defineProperty(representation, "geometry", { enumerable: true, value });
      return value;
    } });
  }
  indexed.set(asset, { base: asset, index: payload.index, cache: new VolumePartCache(source), loaded: new Set() });
  return asset;
}

/** 🧭️ Whether an asset still depends on explicitly loaded volume parts. */
export const isIndexedAsset = (asset: Asset): boolean => indexed.has(asset);

/** ✅️ Whether the requested authored scales are already complete. */
export function assetVolumesReady(asset: Asset, scales: readonly number[]): boolean {
  const state = indexed.get(asset);
  return state === undefined || scales.every((scale) => {
    const entry = state.index.volumes.find((item) => item.denominator === scale);
    return entry !== undefined && (entry.status === "unavailable" || state.loaded.has(scale));
  });
}

/** 📥️ Ensures the requested authored scales are complete before synchronous modelling or cloning. */
export async function ensureAssetVolumes(asset: Asset, scales: readonly number[], control: PartControl = {}): Promise<void> {
  control.signal?.throwIfAborted();
  const state = indexed.get(asset);
  if (state === undefined) { control.progress?.(1); return; }
  const needed = [...new Set(scales)].filter((scale) => {
    const entry = state.index.volumes.find((item) => item.denominator === scale);
    if (entry === undefined) throw new RangeError(`No volume at 1:${scale}`);
    return entry.status === "authored" && !state.loaded.has(scale);
  });
  if (needed.length === 0) { control.progress?.(1); return; }
  const controller = new AbortController();
  const abort = (): void => controller.abort(control.signal?.reason);
  control.signal?.addEventListener("abort", abort, { once: true });
  const progress = new Map(needed.map((scale) => [scale, 0]));
  try {
    await Promise.all(needed.map(async (scale) => {
      const part = await state.cache.read(state.index.revision, scale, { signal: controller.signal, progress: (fraction) => {
        progress.set(scale, fraction);
        control.progress?.([...progress.values()].reduce((sum, value) => sum + value, 0) / needed.length);
      } });
      controller.signal.throwIfAborted();
      const volume = volumeOfPart(part);
      if (volume.status !== "authored") { state.cache.forget(state.index.revision, scale); throw new Error(`Volume 1:${scale} does not match its index`); }
      Object.defineProperty(state.base.volumes, String(scale), { enumerable: true, configurable: true, value: volume });
      state.loaded.add(scale);
    }));
  } catch (error) {
    controller.abort();
    throw error;
  } finally {
    control.signal?.removeEventListener("abort", abort);
  }
}
