/** ⏯️ Shared tool-run trace store, cursor echo, and provisional styling. */
import { createContext, useCallback, useContext, useEffect, useLayoutEffect, useMemo, useState } from "../⚛️react-port/🟦️.ts";
import { WindowInstanceIdContext } from "../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { useLocalDocumentOwnerV1 } from "../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import { useShellScopeOptional } from "@semio-tech/ui-react";
import type { ViewToolRunTraceCursor } from "@semio-tech/framework";
import { resolveColorHexes, semanticVar, STYLING_METRICS, tokenVar } from "@semio-tech/ui-styling";
import { base64UrlDecode } from "@semio-tech/framework/io/base64";
import { decodeToolRunTraceDelta, type ToolRunTraceCursor, type ToolRunTraceDelta, type ToolRunTraceSubject, type ToolRunVerdict, TOOL_RUN_VERDICTS } from "@semio-tech/framework/tool-run";

//#region 🗂️RecordStore
/** 🎚️ The `toolRun` styling metrics (`🧰️framework/🔨️modules/🖱️ui/🎨️styling/🔣️.json`). */
export const TOOL_RUN_TRACE_METRICS = STYLING_METRICS.toolRun;

/** 👪️ Subject family of a batch. */
export type ToolRunTraceFamily = ToolRunTraceSubject["kind"];

/** 📦️ One `(family, index, verdict)` batch: parallel columns kept dense by swap-remove, so upsert and
 * retire are O(1) and a renderer uploads only the `dirtyFrom..dirtyTo` range it has not seen. */
export type ToolRunTraceBatch = {
  readonly id: string;
  readonly family: ToolRunTraceFamily;
  readonly index: number;
  readonly verdict: ToolRunVerdict;
  readonly keys: bigint[];
  readonly subjects: ToolRunTraceSubject[];
  stamps: Float32Array;
  matrices: Float32Array;
  count: number;
  dirtyFrom: number;
  dirtyTo: number;
};

/** 📋️ What one lane application changed. */
export type ToolRunTraceStoreApply = { readonly cleared: boolean; readonly pages: number; readonly ops: number };

const NO_CHANGE: ToolRunTraceStoreApply = Object.freeze({ cleared: false, pages: 0, ops: 0 });

type Slot = { batch: ToolRunTraceBatch; index: number };

/** 🧮️ Column-major TRS matrix with a uniform scale — the same layout `Matrix4.elements` uses. */
export function toolRunTraceMatrix(target: Float32Array, offset: number, position: readonly number[], rotation: readonly number[], scale: number): void {
  const [x, y, z, w] = rotation as [number, number, number, number];
  const x2 = x + x, y2 = y + y, z2 = z + z;
  const xx = x * x2, xy = x * y2, xz = x * z2, yy = y * y2, yz = y * z2, zz = z * z2, wx = w * x2, wy = w * y2, wz = w * z2;
  target[offset] = (1 - (yy + zz)) * scale;
  target[offset + 1] = (xy + wz) * scale;
  target[offset + 2] = (xz - wy) * scale;
  target[offset + 3] = 0;
  target[offset + 4] = (xy - wz) * scale;
  target[offset + 5] = (1 - (xx + zz)) * scale;
  target[offset + 6] = (yz + wx) * scale;
  target[offset + 7] = 0;
  target[offset + 8] = (xz + wy) * scale;
  target[offset + 9] = (yz - wx) * scale;
  target[offset + 10] = (1 - (xx + yy)) * scale;
  target[offset + 11] = 0;
  target[offset + 12] = position[0]!;
  target[offset + 13] = position[1]!;
  target[offset + 14] = position[2] ?? 0;
  target[offset + 15] = 1;
}

/** 🗂️ The per-window resident trace — see this module's header. `version` bumps on every change so a
 * React host can subscribe without diffing records. */
export class ToolRunTraceRecordStore {
  #cursor: ToolRunTraceCursor | null = null;
  #lane: string | null = null;
  #records = new Map<bigint, Slot>();
  #batches = new Map<string, ToolRunTraceBatch>();
  #nextStamp = 0;
  #newestTesting: { key: bigint; stamp: number } | null = null;
  version = 0;

  get cursor(): ToolRunTraceCursor | null {
    return this.#cursor;
  }

  get size(): number {
    return this.#records.size;
  }

  get newestStamp(): number {
    return this.#nextStamp - 1;
  }

  get newestTesting(): bigint | null {
    return this.#newestTesting?.key ?? null;
  }

  /** 🧺️ Every non-empty batch. */
  batches(): IterableIterator<ToolRunTraceBatch> {
    return this.#batches.values();
  }

  has(key: bigint): boolean {
    return this.#records.has(key);
  }

  /** 🔎️ Where record `key` lives right now — its batch and dense index — or `null` once retired. The
   * index moves under swap-remove, so a renderer re-reads it every frame instead of caching it. */
  slot(key: bigint): { readonly batch: ToolRunTraceBatch; readonly index: number } | null {
    return this.#records.get(key) ?? null;
  }

  /** 🔢️ Resident records with `verdict`, optionally restricted to one subject family. */
  count(verdict: ToolRunVerdict, family?: ToolRunTraceFamily): number {
    let total = 0;
    for (const batch of this.#batches.values()) if (batch.verdict === verdict && (family === undefined || batch.family === family)) total += batch.count;
    return total;
  }

  /** 📥️ Applies one lane text. An absent lane keeps the records; an unchanged text is not decoded.
   * Throws `Base64DecodeError`/`ToolRunCodecError` on a malformed lane, leaving the records intact. */
  applyLane(lane: string | null | undefined): ToolRunTraceStoreApply {
    if (lane === null || lane === undefined || lane === this.#lane) return NO_CHANGE;
    const delta = decodeToolRunTraceDelta(base64UrlDecode(lane));
    this.#lane = lane;
    return this.applyDelta(delta);
  }

  /** 📬️ Applies one decoded delta — a clear or a new run/generation drops everything first, and pages
   * below the expected cursor page are skipped, so redelivery is idempotent. */
  applyDelta(delta: ToolRunTraceDelta): ToolRunTraceStoreApply {
    const run = delta.identity.id.run;
    const generation = delta.identity.generation;
    const cleared = delta.clear || this.#cursor === null || this.#cursor.run !== run || this.#cursor.generation !== generation;
    if (cleared) this.#clear();
    const expected = cleared ? 0 : this.#cursor!.page;
    let pages = 0;
    let ops = 0;
    for (const page of delta.pages) {
      if (!cleared && page.page < expected) continue;
      for (const op of page.ops) {
        if (op.op === "clear") this.#clear();
        else if (op.op === "retire") this.#retire(op.key);
        else this.#upsert(op.key, op.verdict, op.subject);
      }
      ops += page.ops.length;
      pages += 1;
    }
    this.#cursor = { run, generation, page: cleared ? delta.next : Math.max(delta.next, expected) };
    if (cleared || ops > 0) this.version += 1;
    return { cleared, pages, ops };
  }

  #clear(): void {
    this.#records.clear();
    this.#batches.clear();
    this.#newestTesting = null;
  }

  #batch(subject: ToolRunTraceSubject, verdict: ToolRunVerdict): ToolRunTraceBatch {
    const index = subject.kind === "instance3d" ? subject.mesh : subject.kind === "placement2d" ? subject.shape : 0;
    const id = `${subject.kind}:${index}:${verdict}`;
    let batch = this.#batches.get(id);
    if (!batch) {
      batch = { id, family: subject.kind, index, verdict, keys: [], subjects: [], stamps: new Float32Array(16), matrices: new Float32Array(16 * 16), count: 0, dirtyFrom: 0, dirtyTo: 0 };
      this.#batches.set(id, batch);
    }
    return batch;
  }

  #upsert(key: bigint, verdict: ToolRunVerdict, subject: ToolRunTraceSubject): void {
    this.#retire(key);
    const stamp = this.#nextStamp++;
    const batch = this.#batch(subject, verdict);
    const at = batch.count++;
    if (batch.count > batch.stamps.length) {
      const stamps = new Float32Array(batch.stamps.length * 2);
      stamps.set(batch.stamps);
      batch.stamps = stamps;
      const matrices = new Float32Array(batch.matrices.length * 2);
      matrices.set(batch.matrices);
      batch.matrices = matrices;
    }
    batch.keys[at] = key;
    batch.subjects[at] = subject;
    batch.stamps[at] = stamp;
    if (subject.kind === "instance3d") toolRunTraceMatrix(batch.matrices, at * 16, subject.position, subject.rotation, subject.scale);
    else if (subject.kind === "placement2d") toolRunTraceMatrix(batch.matrices, at * 16, subject.position, [0, 0, Math.sin(subject.rotation / 2), Math.cos(subject.rotation / 2)], 1);
    this.#dirty(batch, at);
    this.#records.set(key, { batch, index: at });
    if (verdict === "testing") this.#newestTesting = { key, stamp };
  }

  #retire(key: bigint): void {
    const slot = this.#records.get(key);
    if (!slot) return;
    this.#records.delete(key);
    const { batch, index } = slot;
    const last = --batch.count;
    if (index !== last) {
      const moved = batch.keys[last]!;
      batch.keys[index] = moved;
      batch.subjects[index] = batch.subjects[last]!;
      batch.stamps[index] = batch.stamps[last]!;
      batch.matrices.copyWithin(index * 16, last * 16, last * 16 + 16);
      this.#records.get(moved)!.index = index;
      this.#dirty(batch, index);
    }
    batch.keys.length = last;
    batch.subjects.length = last;
    if (last === 0) this.#batches.delete(batch.id);
    if (this.#newestTesting?.key === key) {
      this.#newestTesting = null;
      for (const candidate of this.#batches.values()) {
        if (candidate.verdict !== "testing") continue;
        for (let at = 0; at < candidate.count; at += 1) if (this.#newestTesting === null || candidate.stamps[at]! > this.#newestTesting.stamp) this.#newestTesting = { key: candidate.keys[at]!, stamp: candidate.stamps[at]! };
      }
    }
  }

  #dirty(batch: ToolRunTraceBatch, at: number): void {
    if (batch.dirtyFrom >= batch.dirtyTo) {
      batch.dirtyFrom = at;
      batch.dirtyTo = at + 1;
      return;
    }
    batch.dirtyFrom = Math.min(batch.dirtyFrom, at);
    batch.dirtyTo = Math.max(batch.dirtyTo, at + 1);
  }
}

/** 🌫️ Age fade by sequence distance: 1 for the newest record, the `toolRun.fadeFloorOpacity` token after
 * `toolRun.fadeRecords` newer records. The shader twin evaluates the same formula per instance. */
export function toolRunTraceFade(age: number): number {
  const floor = TOOL_RUN_TRACE_METRICS.fadeFloorOpacity;
  return Math.max(floor, 1 - (age / TOOL_RUN_TRACE_METRICS.fadeRecords) * (1 - floor));
}

/** 🔬️ The `data-tool-run-*` counters a host spreads onto its DOM wrapper for runtime probes. */
export function toolRunTraceDataAttributes(store: ToolRunTraceRecordStore): Record<`data-tool-run-${string}`, string> {
  const cursor = store.cursor;
  const attributes: Record<`data-tool-run-${string}`, string> = {
    "data-tool-run-run": cursor ? String(cursor.run) : "",
    "data-tool-run-generation": cursor ? String(cursor.generation) : "",
    "data-tool-run-page": cursor ? String(cursor.page) : "",
    "data-tool-run-records": String(store.size),
  };
  for (const verdict of TOOL_RUN_VERDICTS) attributes[`data-tool-run-${verdict}`] = String(store.count(verdict));
  return attributes;
}

/** 🪝️ Owns one window's store, applies each lane text as it arrives and reports the echo cursor. A
 * malformed lane is logged once and leaves the previous frame's records visible. */
export function useToolRunTraceStore(lane: string | null | undefined, onCursor?: (cursor: ToolRunTraceCursor) => void): { readonly store: ToolRunTraceRecordStore; readonly version: number } {
  const root = useShellScopeOptional()?.rootRef;
  const owner = useLocalDocumentOwnerV1();
  const windowId = useContext(WindowInstanceIdContext);
  const store = useMemo(() => new ToolRunTraceRecordStore(), [root, owner, windowId]);
  const version = useMemo(() => {
    try {
      store.applyLane(lane);
    } catch (error) {
      console.warn("toolRunTrace lane rejected", error);
    }
    return store.version;
  }, [store, lane]);
  const cursor = store.cursor;
  useEffect(() => {
    if (cursor) onCursor?.(cursor);
  }, [store, cursor?.run, cursor?.generation, cursor?.page, onCursor]);
  return { store, version };
}
//#endregion 🗂️RecordStore

//#region 🧭️CursorEcho
type TraceCursorClaim = { publish(cursor: ToolRunTraceCursor): void; release(): void };
type TraceCursorEntry = { cursor?: ToolRunTraceCursor };
const traceCursors = new WeakMap<object, Map<string, TraceCursorEntry>>();

/** 🔐️ Claims one window cursor within its owning shell. */
export function claimTraceCursor(root: object, windowId: string): TraceCursorClaim {
  let windows = traceCursors.get(root);
  if (!windows) traceCursors.set(root, windows = new Map());
  const owner = windows;
  const entry: TraceCursorEntry = {};
  owner.set(windowId, entry);
  return {
    publish(cursor) { if (owner.get(windowId) === entry) entry.cursor = cursor; },
    release() { if (owner.get(windowId) === entry) owner.delete(windowId); },
  };
}

/** 📮️ Echoes exact cursors for live windows in the owning shell. */
export function toolRunTraceCursorViewState(root: object, liveWindowIds: readonly string[]): Record<string, ViewToolRunTraceCursor> {
  const echoed: Record<string, ViewToolRunTraceCursor> = {};
  const windows = traceCursors.get(root);
  for (const windowId of liveWindowIds) {
    const cursor = windows?.get(windowId)?.cursor;
    if (cursor && cursor.run <= BigInt(Number.MAX_SAFE_INTEGER)) echoed[windowId] = { run: Number(cursor.run), generation: cursor.generation, page: cursor.page };
  }
  return echoed;
}

/** 🪝️ Publishes a cursor under the live shell and window claim. */
export function useToolRunTraceCursorEcho(windowId: string | null | undefined): (cursor: ToolRunTraceCursor) => void {
  const root = useShellScopeOptional()?.rootRef;
  const owner = useLocalDocumentOwnerV1();
  const claim = useMemo<{ current?: TraceCursorClaim }>(() => ({}), [root, owner, windowId]);
  useLayoutEffect(() => {
    if (!root || !windowId || owner?.active === false) return;
    const owned = claimTraceCursor(root, windowId);
    claim.current = owned;
    const release = () => {
      if (claim.current === owned) delete claim.current;
      owned.release();
    };
    const unsubscribe = owner?.subscribeRetirement(release);
    return () => { unsubscribe?.(); release(); };
  }, [claim, root, owner, windowId]);
  return useCallback((cursor: ToolRunTraceCursor) => claim.current?.publish(cursor), [claim]);
}
//#endregion 🧭️CursorEcho

//#region 🎨️Paint
/** 🎨️ Verdict paint as design-token CSS expressions: `testing` is the neutral progress accent at the
 * `toolRun.testingOpacity` token, the rest are the theme's success, warning and error tones. */
export const TOOL_RUN_TRACE_VERDICT_PAINT: Readonly<Record<ToolRunVerdict, { readonly fill: string; readonly opacity: number }>> = {
  testing: { fill: semanticVar("accent"), opacity: TOOL_RUN_TRACE_METRICS.testingOpacity },
  success: { fill: tokenVar("success"), opacity: 1 },
  warning: { fill: tokenVar("warning"), opacity: 1 },
  danger: { fill: tokenVar("danger"), opacity: 1 },
};

/** 🔦️ The newest `testing` record's outline — the same `highlighted` token the World3d mesh styles use. */
export const TOOL_RUN_TRACE_HIGHLIGHT_PAINT = tokenVar("secondary");

/** 🎨️ Resolved trace colors for a renderer scope. */
export type ToolRunTracePalette = { readonly fill: Readonly<Record<ToolRunVerdict, string>>; readonly highlight: string };

/** 🖌️ Resolves all trace paints together against the owning shell. */
export function resolveToolRunTracePalette(root?: HTMLElement): ToolRunTracePalette {
  const colors = resolveColorHexes([...TOOL_RUN_VERDICTS.map(verdict => TOOL_RUN_TRACE_VERDICT_PAINT[verdict].fill), TOOL_RUN_TRACE_HIGHLIGHT_PAINT], "gray", root);
  return { fill: Object.fromEntries(TOOL_RUN_VERDICTS.map((verdict, index) => [verdict, colors[index]!])) as Record<ToolRunVerdict, string>, highlight: colors[TOOL_RUN_VERDICTS.length]! };
}


/** 🟩️ The `provisional` style token: the highlighted mesh hue (`secondary`, as `MESH_STYLE_PAINT.highlighted`) at
 * `toolRun.provisionalOpacity`, with a dashed outline that breathes over `toolRun.provisionalDashPeriodMs` unless
 * `prefers-reduced-motion` asks for a static one. Placements a run has made read as highlighted objects; the verdict
 * colours belong to the one candidate under test. */
export const TOOL_RUN_PROVISIONAL_PAINT = {
  fill: tokenVar("secondary"),
  line: tokenVar("secondary"),
  opacity: TOOL_RUN_TRACE_METRICS.provisionalOpacity,
  dash: TOOL_RUN_TRACE_METRICS.provisionalDash,
  dashPeriodMs: TOOL_RUN_TRACE_METRICS.provisionalDashPeriodMs,
} as const;

/** 👁️ The legend toggles a window config exposes (persisted local-only by the host). */
export type ToolRunTraceVisibility = { readonly testing: boolean; readonly accepted: boolean; readonly rejected: boolean };

export const TOOL_RUN_TRACE_VISIBLE_ALL: ToolRunTraceVisibility = Object.freeze({ testing: true, accepted: true, rejected: true });

export function toolRunTraceShows(visibility: ToolRunTraceVisibility, verdict: ToolRunVerdict): boolean {
  return verdict === "testing" ? visibility.testing : verdict === "success" ? visibility.accepted : visibility.rejected;
}

/** 🐢️ `prefers-reduced-motion: reduce`, live. */
export function usePrefersReducedMotion(): boolean {
  const query = typeof window !== "undefined" ? window.matchMedia?.("(prefers-reduced-motion: reduce)") : undefined;
  const [reduced, setReduced] = useState(query?.matches === true);
  useEffect(() => {
    if (!query) return;
    const update = () => setReduced(query.matches);
    query.addEventListener?.("change", update);
    return () => query.removeEventListener?.("change", update);
  }, [query]);
  return reduced;
}
//#endregion 🎨️Paint

/** 🟩️ Instance ids (or interaction ids) a running tool placed provisionally. The host provides the set the
 * framework derives from `ArtifactView::tool_run().provisionalEntities`; the World3d instance path paints
 * members with the `provisional` style and excludes them from picking. */
export const ToolRunProvisionalIdsContext = createContext<ReadonlySet<string>>(new Set());

/** 🟩️ Whether `instance` belongs to the provisional set in context. */
export function useToolRunProvisional(instance: { readonly id: string; readonly interactionId?: string }): boolean {
  const ids = useContext(ToolRunProvisionalIdsContext);
  return ids.size > 0 && (ids.has(instance.id) || (instance.interactionId !== undefined && ids.has(instance.interactionId)));
}
