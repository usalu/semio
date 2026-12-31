/** 🧩️ Batched drawing of large world-3d documents, renderer free: which instances are merged or share one instanced draw, the buffers' bounded growth, the instance and outline matrices, the frame-sliced fill and the EN/DE progress and outline notices.
 *
 * 🧫️ Pinned by `🧪️tests/🧫️fixtures/🧩️instance-batches.json`.
 */
import { localizedLabelTextV1 } from "../../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";

/** 📏️ Above this many instances a pane draws them batched; at or below it every instance keeps its own node. */
export const WORLD_INSTANCE_BATCH_THRESHOLD = 512;
/** 📦️ Instances one instanced draw holds; a larger group continues in further draws, so there is no upper count. */
export const WORLD_INSTANCE_BATCH_CHUNK = 4096;
const WORLD_INSTANCE_BATCH_MIN_CAPACITY = 64;
/** ⏱️ Milliseconds of buffer writing per frame. */
export const WORLD_INSTANCE_BATCH_SLICE_MS = 6;
const WORLD_INSTANCE_BATCH_CLOCK_STRIDE = 128;
/** 🧵️ Outline vertices one pane keeps in graphics memory (12 bytes each, 48 MiB in all). */
export const WORLD_INSTANCE_OUTLINE_VERTEX_BUDGET = 4_194_304;

export type WorldBatchSource = {
  readonly id: string;
  readonly meshId?: string;
  readonly disabled?: boolean;
  readonly smoothShading?: boolean;
};

export type WorldInstanceBatch = {
  readonly key: string;
  readonly meshId: string;
  readonly disabled: boolean;
  readonly flatShading: boolean;
  readonly indexes: readonly number[];
};

export type WorldInstancePartition = {
  readonly batches: readonly WorldInstanceBatch[];
  readonly detailed: readonly number[];
};

/** 🗂️ Groups instances by mesh, lock state and shading into draws of at most {@link WORLD_INSTANCE_BATCH_CHUNK}. An appended instance never moves an earlier one to another slot. */
export function partitionWorldInstances<T extends WorldBatchSource>(instances: readonly T[], isDetailed: (instance: T) => boolean, threshold: number = WORLD_INSTANCE_BATCH_THRESHOLD, chunk: number = WORLD_INSTANCE_BATCH_CHUNK): WorldInstancePartition {
  const detailed: number[] = [];
  if (instances.length <= threshold) {
    for (let index = 0; index < instances.length; index += 1) detailed.push(index);
    return { batches: [], detailed };
  }
  const groups = new Map<string, { meshId: string; disabled: boolean; flatShading: boolean; indexes: number[] }>();
  for (let index = 0; index < instances.length; index += 1) {
    const instance = instances[index]!;
    if (isDetailed(instance)) {
      detailed.push(index);
      continue;
    }
    const meshId = instance.meshId ?? instance.id;
    const disabled = instance.disabled === true;
    const flatShading = instance.smoothShading === false;
    const group = `${disabled ? 1 : 0}${flatShading ? 1 : 0}:${meshId}`;
    let entry = groups.get(group);
    if (!entry) groups.set(group, entry = { meshId, disabled, flatShading, indexes: [] });
    entry.indexes.push(index);
  }
  const batches: WorldInstanceBatch[] = [];
  for (const [group, entry] of groups) {
    for (let start = 0; start < entry.indexes.length; start += chunk) {
      batches.push({ key: `${start / chunk}/${group}`, meshId: entry.meshId, disabled: entry.disabled, flatShading: entry.flatShading, indexes: entry.indexes.slice(start, start + chunk) });
    }
  }
  return { batches, detailed };
}

/** 🪜️ The buffer capacity for `count` instances: the next power of two, within one chunk. */
export function worldBatchCapacity(count: number, chunk: number = WORLD_INSTANCE_BATCH_CHUNK): number {
  let capacity = WORLD_INSTANCE_BATCH_MIN_CAPACITY;
  while (capacity < count && capacity < chunk) capacity *= 2;
  return Math.min(capacity, chunk);
}

/** 📐️ Writes the column-major model matrix of a position, unit quaternion and scale at `offset`. */
export function writeWorldInstanceMatrix(target: Float32Array, offset: number, position: readonly number[], rotation: readonly number[] | undefined, scale: readonly number[]): void {
  const [x = 0, y = 0, z = 0, w = 1] = rotation ?? [];
  const [sx = 1, sy = 1, sz = 1] = scale;
  const x2 = x + x, y2 = y + y, z2 = z + z;
  const xx = x * x2, xy = x * y2, xz = x * z2, yy = y * y2, yz = y * z2, zz = z * z2, wx = w * x2, wy = w * y2, wz = w * z2;
  target[offset] = (1 - (yy + zz)) * sx;
  target[offset + 1] = (xy + wz) * sx;
  target[offset + 2] = (xz - wy) * sx;
  target[offset + 3] = 0;
  target[offset + 4] = (xy - wz) * sy;
  target[offset + 5] = (1 - (xx + zz)) * sy;
  target[offset + 6] = (yz + wx) * sy;
  target[offset + 7] = 0;
  target[offset + 8] = (xz + wy) * sz;
  target[offset + 9] = (yz - wx) * sz;
  target[offset + 10] = (1 - (xx + yy)) * sz;
  target[offset + 11] = 0;
  target[offset + 12] = position[0] ?? 0;
  target[offset + 13] = position[1] ?? 0;
  target[offset + 14] = position[2] ?? 0;
  target[offset + 15] = 1;
}

/** 🧵️ Writes one instance's outline: the mesh's line vertices carried by the model matrix at `matrixOffset`, into slot `slot`. */
export function writeWorldInstanceOutline(target: Float32Array, slot: number, source: ArrayLike<number>, matrix: ArrayLike<number>, matrixOffset: number): void {
  const base = slot * source.length;
  for (let vertex = 0; vertex + 2 < source.length; vertex += 3) {
    const x = source[vertex]!, y = source[vertex + 1]!, z = source[vertex + 2]!;
    for (let row = 0; row < 3; row += 1) {
      target[base + vertex + row] = matrix[matrixOffset + row]! * x + matrix[matrixOffset + 4 + row]! * y + matrix[matrixOffset + 8 + row]! * z + matrix[matrixOffset + 12 + row]!;
    }
  }
}

/** ⏳️ Runs `write` from `start` until `total` or until the frame's slice is spent and returns the next index; at least one stride is always written. */
export function advanceWorldBatchFill(start: number, total: number, write: (index: number) => void, now: () => number, sliceMs: number = WORLD_INSTANCE_BATCH_SLICE_MS, stride: number = WORLD_INSTANCE_BATCH_CLOCK_STRIDE): number {
  const deadline = now() + sliceMs;
  let index = start;
  while (index < total) {
    const end = Math.min(total, index + stride);
    for (; index < end; index += 1) write(index);
    if (now() >= deadline) break;
  }
  return index;
}

/** 🧱️ From this many instances of one mesh on they share one instanced draw; fewer are baked into merged chunks. */
export const WORLD_INSTANCING_MINIMUM = 32;

/** ✂️ The instances that need a node of their own so that their components can be picked or shown: those with selected or previewed components, and while components are picked, the hovered and the selected ones. Every other solid shares a draw, however many there are. */
export function worldComponentSplitIds({ componentMode, held, hovered, shown }: { readonly componentMode: boolean; readonly held: readonly string[]; readonly hovered: readonly (string | null | undefined)[]; readonly shown: readonly Iterable<string>[] }): ReadonlySet<string> {
  const split = new Set<string>();
  for (const ids of shown) for (const id of ids) split.add(id);
  if (!componentMode) return split;
  for (const id of held) split.add(id);
  for (const id of hovered) if (id != null) split.add(id);
  return split;
}

export type WorldInstanceDrawPlan = {
  /** 🧩️ Repeated meshes, one instanced draw each. */
  readonly batches: readonly WorldInstanceBatch[];
  /** 🧱️ Instance indexes baked into merged chunks, in document order. */
  readonly merged: readonly number[];
  /** 🙈️ Merged instances currently drawn by a node of their own; their chunk range stays and is left out of the draw. */
  readonly suppressed: ReadonlySet<string>;
  /** 🧊️ Instance indexes drawn as nodes of their own. */
  readonly detailed: readonly number[];
};

/** 🗺️ Decides how each instance is drawn. `structural` instances can never share a draw, `transient` ones leave it only for now, and `bakeable` meshes may be merged. */
export function planWorldInstanceDraws<T extends WorldBatchSource>(instances: readonly T[], { structural, transient, bakeable }: { readonly structural: (instance: T) => boolean; readonly transient: (instance: T) => boolean; readonly bakeable: (meshId: string) => boolean }, threshold: number = WORLD_INSTANCE_BATCH_THRESHOLD, instancing: number = WORLD_INSTANCING_MINIMUM): WorldInstanceDrawPlan {
  const partition = partitionWorldInstances(instances, structural, threshold);
  const repeats = new Map<string, number>();
  for (const batch of partition.batches) repeats.set(batch.meshId, (repeats.get(batch.meshId) ?? 0) + batch.indexes.length);
  const batches: WorldInstanceBatch[] = [];
  const merged: number[] = [];
  const suppressed = new Set<string>();
  const detailed = [...partition.detailed];
  if (partition.batches.length === 0) return { batches, merged, suppressed, detailed: instances.map((_instance, index) => index) };
  for (const batch of partition.batches) {
    const instanced = repeats.get(batch.meshId)! >= instancing || !bakeable(batch.meshId);
    const kept: number[] = [];
    for (const index of batch.indexes) {
      const instance = instances[index]!;
      const away = transient(instance);
      if (away) detailed.push(index);
      if (!instanced) {
        merged.push(index);
        if (away) suppressed.add(instance.id);
      } else if (!away) kept.push(index);
    }
    if (kept.length > 0) batches.push(kept.length === batch.indexes.length ? batch : { ...batch, indexes: kept });
  }
  merged.sort((a, b) => a - b);
  detailed.sort((a, b) => a - b);
  return { batches, merged, suppressed, detailed };
}

/** 🧮️ How many of each batch's instances get an outline within the vertex budget, first batch first. */
export function worldOutlineAllowance(batches: readonly { readonly count: number; readonly verticesPerInstance: number }[], budget: number = WORLD_INSTANCE_OUTLINE_VERTEX_BUDGET): { readonly allowed: readonly number[]; readonly shown: number; readonly total: number } {
  let left = budget, shown = 0, total = 0;
  const allowed = batches.map(({ count, verticesPerInstance }) => {
    if (verticesPerInstance <= 0) return 0;
    const fits = Math.min(count, Math.floor(left / verticesPerInstance));
    left -= fits * verticesPerInstance;
    shown += fits;
    total += count;
    return fits;
  });
  return { allowed, shown, total };
}

export type WorldBatchStatus = {
  readonly drawn: number;
  readonly total: number;
  readonly outlined: number;
  readonly outlinable: number;
};

/** 🗃️ Holds one pane's latest status outside React state, so a filling document re-renders its status line only. */
export function createWorldBatchStatusStore() {
  let status: WorldBatchStatus | null = null;
  const listeners = new Set<() => void>();
  const drawnListeners = new Set<() => void>();
  const drawn = (): boolean => status === null || status.drawn >= status.total;
  return {
    get: (): WorldBatchStatus | null => status,
    drawn,
    subscribe: (listener: () => void): (() => void) => {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
    subscribeDrawn: (listener: () => void): (() => void) => {
      drawnListeners.add(listener);
      return () => void drawnListeners.delete(listener);
    },
    publish: (next: WorldBatchStatus | null): void => {
      if (status?.drawn === next?.drawn && status?.total === next?.total && status?.outlined === next?.outlined && status?.outlinable === next?.outlinable) return;
      const wasDrawn = drawn();
      status = next;
      for (const listener of listeners) listener();
      if (wasDrawn !== drawn()) for (const listener of drawnListeners) listener();
    },
  };
}

/** 💬️ The line a pane shows while it draws and where graphics memory bounds the outlines; `null` once nothing needs saying. A locale without a row gets every language. */
export function worldBatchStatusText(status: WorldBatchStatus, locale: string): string | null {
  const drawing = status.drawn < status.total, bounded = status.outlined < status.outlinable;
  if (!drawing && !bounded) return null;
  const line = (tag: string, progress: (a: string, b: string) => string, outlines: (a: string, b: string) => string): string => {
    const number = new Intl.NumberFormat(tag);
    return [drawing ? progress(number.format(status.drawn), number.format(status.total)) : null, bounded ? outlines(number.format(status.outlined), number.format(status.outlinable)) : null].filter(Boolean).join(" ");
  };
  return localizedLabelTextV1({
    en: line("en-US", (drawn, total) => `Drawing ${drawn} of ${total} objects …`, (shown, total) => `Outlines for ${shown} of ${total} objects (graphics memory limit).`),
    de: line("de-DE", (drawn, total) => `${drawn} von ${total} Objekten gezeichnet …`, (shown, total) => `Umrisse für ${shown} von ${total} Objekten (Grafikspeichergrenze).`),
  }, locale);
}
