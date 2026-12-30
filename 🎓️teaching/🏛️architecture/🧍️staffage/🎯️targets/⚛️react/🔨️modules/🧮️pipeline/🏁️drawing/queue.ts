import type { Asset, DepictionOptions, EvaluationQuery, Styling } from "@teaching/staffage";
import { packedAsset } from "../../📚️catalog/🗜️payload/🟦️.ts";
import { originOf } from "../../🌍️conditions/🧬️origin/🟦️.ts";
import { drawFigure, type Drawing, type DrawingReply, type DrawingRequest } from "./🟦️.ts";

type AssetReference = { readonly id: number; count: number };
type Lease = { readonly asset: Asset; readonly reference: AssetReference; readonly options: DepictionOptions; readonly styling: Styling | undefined; readonly wrapLoops: boolean; readonly receive: (drawing: Drawing, query: EvaluationQuery) => void; readonly fail: (error: Error) => void; readonly rank: () => number; key: string };
type Work = { readonly query: EvaluationQuery; readonly lease: Lease; readonly id: number };
type DrawingPort = { postMessage(request: DrawingRequest): void; terminate(): void; onmessage: ((event: MessageEvent<DrawingReply>) => void) | null; onerror: ((event: ErrorEvent) => void) | null };
type Slot = { readonly port: DrawingPort; active: Work | null; readonly shipped: Set<number>; readonly styled: Set<number> };

/** 🪢️ A mounted drawing target and its coalescing submission port. */
export type DrawingLease = { readonly request: (query: EvaluationQuery) => void; readonly cancelPending: () => void; readonly release: () => void };

/** 🏊️ The logical cores the page leaves to everything else, and the most drawing workers it starts. */
export const DRAWING_POOL = { reserve: 2, cap: 4 } as const;

/** 🧮️ How many drawing workers a machine of `cores` logical cores gets: all but the reserve, at least one, at most the cap; one when the machine does not say. */
export function drawingPoolSize(cores: number | undefined): number {
  return cores === undefined || !Number.isFinite(cores) ? 1 : Math.min(DRAWING_POOL.cap, Math.max(1, Math.floor(cores) - DRAWING_POOL.reserve));
}

/** ⚙️ How a queue grows: `spawn` starts one more worker when every started one is busy and fewer than `size` run. */
export type DrawingPoolOptions = { readonly size?: number; readonly spawn?: () => DrawingPort | null };

/** 📭️ A mailbox over a pool of workers. It keeps one latest pending request per target, hands the best-ranked one (nearest to the reader first) to a free worker, ships an asset to a worker when that worker first draws it, and lets each reply paint before it advances. */
export class DrawingQueue {
  #sequence = 0;
  readonly #slots: Slot[] = [];
  readonly #leases = new Map<number, Lease>();
  readonly #assets = new WeakMap<Asset, AssetReference>();
  readonly #pending = new Map<number, Work>();
  readonly #size: number;
  #spawn: (() => DrawingPort | null) | null;
  #lives = true;

  readonly empty: () => void;
  constructor(ports: DrawingPort | readonly DrawingPort[], empty: () => void, pool: DrawingPoolOptions = {}) {
    this.empty = empty;
    for (const port of Array.isArray(ports) ? ports : [ports as DrawingPort]) this.#adopt(port);
    this.#spawn = pool.spawn ?? null;
    this.#size = Math.max(this.#slots.length, pool.size ?? 1);
  }

  #adopt(port: DrawingPort): Slot {
    const slot: Slot = { port, active: null, shipped: new Set(), styled: new Set() };
    this.#slots.push(slot);
    port.onmessage = ({ data }) => {
      const active = slot.active;
      if (active?.id !== data.lease) return;
      slot.active = null;
      if (this.#leases.has(data.lease)) {
        if ("drawing" in data) active.lease.receive(data.drawing, active.query);
        else active.lease.fail(new Error(data.error));
      }
      this.#flush();
    };
    port.onerror = () => {
      port.terminate();
      this.#slots.splice(this.#slots.indexOf(slot), 1);
      if (slot.active && this.#leases.has(slot.active.id) && !this.#pending.has(slot.active.id)) this.#pending.set(slot.active.id, slot.active);
      slot.active = null;
      if (this.#slots.length === 0) this.#spawn = null;
      this.#flush();
    };
    return slot;
  }

  #ship(slot: Slot, asset: Asset, reference: AssetReference): void {
    if (slot.shipped.has(reference.id)) return;
    slot.shipped.add(reference.id);
    const origin = originOf(asset);
    const source = origin?.base ?? asset;
    const packed = packedAsset(source);
    const shipped = packed === undefined ? { kind: "asset" as const, id: reference.id, asset: source } : { kind: "packed" as const, id: reference.id, packed };
    slot.port.postMessage(origin === undefined ? shipped : { kind: "season", source: shipped, season: origin.season, state: origin.state });
  }

  retain(asset: Asset, options: DepictionOptions, wrapLoops: boolean, receive: Lease["receive"], fail: Lease["fail"], rank: () => number = () => 0, styling?: Styling): DrawingLease {
    let reference = this.#assets.get(asset);
    if (!reference) {
      this.#assets.set(asset, (reference = { id: ++this.#sequence, count: 0 }));
      if (this.#slots[0]) this.#ship(this.#slots[0], asset, reference);
    }
    reference.count++;
    const lease: Lease = { asset, reference, options, styling, wrapLoops, receive, fail, rank, key: "" };
    const id = ++this.#sequence;
    this.#leases.set(id, lease);
    return {
      request: query => {
        if (!this.#leases.has(id)) return;
        const key = JSON.stringify(query);
        if (lease.key === key) return;
        lease.key = key;
        this.#pending.set(id, { query, lease, id });
        this.#flush();
      },
      cancelPending: () => {
        if (this.#pending.delete(id)) lease.key = "";
      },
      release: () => {
        if (!this.#leases.delete(id)) return;
        this.#pending.delete(id);
        for (const slot of this.#slots) if (slot.styled.delete(id)) slot.port.postMessage({ kind: "release-styling", lease: id });
        if (--reference.count === 0) {
          this.#assets.delete(asset);
          for (const slot of this.#slots) if (slot.shipped.delete(reference.id)) slot.port.postMessage({ kind: "release", id: reference.id });
        }
        if (this.#leases.size === 0 && this.#lives) {
          for (const slot of this.#slots) slot.port.terminate();
          this.#slots.length = 0;
          this.#lives = false;
          this.empty();
        }
      },
    };
  }

  #best(): Work | null {
    let best: Work | null = null;
    let top = -Infinity;
    for (const work of this.#pending.values()) {
      const rank = work.lease.rank();
      if (rank > top) { top = rank; best = work; }
    }
    return best;
  }

  #idle(work: Work): Slot | null {
    let free: Slot | null = null;
    for (const slot of this.#slots) {
      if (slot.active) continue;
      if (slot.shipped.has(work.lease.reference.id)) return slot;
      free ??= slot;
    }
    if (free === null && this.#spawn !== null && this.#slots.length < this.#size) {
      const port = this.#spawn();
      if (port === null) this.#spawn = null;
      else return this.#adopt(port);
    }
    return free;
  }

  #flush(): void {
    if (!this.#lives) return;
    for (;;) {
      const work = this.#best();
      if (work === null) return;
      if (this.#slots.length === 0 && this.#spawn === null) {
        this.#pending.delete(work.id);
        const { query, lease } = work;
        try {
          lease.receive(drawFigure(lease.asset, lease.options, query, lease.wrapLoops, lease.styling), query);
        } catch (error) {
          lease.fail(error instanceof Error ? error : new Error(String(error)));
        }
        continue;
      }
      const slot = this.#idle(work);
      if (slot === null) return;
      this.#pending.delete(work.id);
      slot.active = work;
      const { query, lease } = work;
      this.#ship(slot, lease.asset, lease.reference);
      if (lease.styling && !slot.styled.has(work.id)) {
        slot.styled.add(work.id);
        slot.port.postMessage({ kind: "styling", lease: work.id, styling: lease.styling });
      }
      slot.port.postMessage({ kind: "draw", id: lease.reference.id, lease: work.id, options: lease.options, query, wrapLoops: lease.wrapLoops });
    }
  }
}

let queue: DrawingQueue | null = null;

/** 🧵️ Retains a target on the browser's shared pool of drawing workers; `rank` says how near the reader the target is (higher is served first). */
export function retainDrawing(asset: Asset, options: DepictionOptions, wrapLoops: boolean, receive: Lease["receive"], fail: Lease["fail"], rank?: () => number, styling?: Styling): DrawingLease | null {
  if (options.viewpoint === "axonometric" || typeof Worker !== "function") return null;
  if (queue === null) {
    try {
      const spawn = (): DrawingPort | null => {
        try {
          return new Worker(new URL("./worker.ts", import.meta.url), { type: "module" });
        } catch {
          return null;
        }
      };
      const first = spawn();
      if (first === null) return null;
      queue = new DrawingQueue(first, () => { queue = null; }, { size: drawingPoolSize(globalThis.navigator?.hardwareConcurrency), spawn });
    } catch {
      return null;
    }
  }
  return queue.retain(asset, options, wrapLoops, receive, fail, rank, styling);
}
