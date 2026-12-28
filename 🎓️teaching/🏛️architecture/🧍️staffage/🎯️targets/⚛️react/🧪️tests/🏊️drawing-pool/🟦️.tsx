/** 🏊️ The drawing queue serves several workers, the previews the reader sees first, and starts workers only when they are needed.
 * @see ./🥒️.feature — the scenarios
 * @see ../../🔨️modules/🧮️pipeline/🏁️drawing/queue.ts — `DrawingQueue`, `drawingPoolSize`
 * @see ../../🔨️modules/🖼️previews/🚦️live/🟦️.ts — `PreviewLiveSet.rank`
 */
import { afterEach, describe, expect, it, vi } from "vitest";
import { DRAWING_POOL, DrawingQueue, drawingPoolSize } from "../../🔨️modules/🧮️pipeline/🏁️drawing/queue.ts";
import type { Drawing, DrawingReply, DrawingRequest } from "../../🔨️modules/🧮️pipeline/🏁️drawing/🟦️.ts";
import type { Styling } from "@teaching/staffage";
import { PreviewLiveSet } from "../../🔨️modules/🖼️previews/🚦️live/🟦️.ts";
import { depictionOptions } from "../../🔨️modules/🧮️pipeline/🟦️.ts";
import { walker } from "../🧰️support/🧰️.ts";

const options = depictionOptions({ view: "dark-line", style: "realistic", viewpoint: "elevation", scale: { denominator: 100 }, language: "en" });
const query = (timeS: number) => ({ kind: "clip", clip: "walk", timeS }) as const;
const drawing = { markup: "<svg/>", points: 1 } as unknown as Drawing;

class Port {
  readonly posted: DrawingRequest[] = [];
  terminated = false;
  onmessage: ((event: MessageEvent<DrawingReply>) => void) | null = null;
  onerror: ((event: ErrorEvent) => void) | null = null;
  postMessage(request: DrawingRequest): void { this.posted.push(request); }
  terminate(): void { this.terminated = true; }
  get draws(): Extract<DrawingRequest, { kind: "draw" }>[] { return this.posted.filter((request): request is Extract<DrawingRequest, { kind: "draw" }> => request.kind === "draw"); }
  answer(): void { const last = this.draws[this.draws.length - 1]!; this.onmessage?.({ data: { lease: last.lease, drawing } } as MessageEvent<DrawingReply>); }
  fail(): void { this.onerror?.({} as ErrorEvent); }
}

const noop = () => undefined;
afterEach(() => vi.restoreAllMocks());

describe("pool size", () => {
  it("keeps a reserve and a cap", () => {
    expect(DRAWING_POOL).toEqual({ reserve: 2, cap: 4 });
    expect([1, 2, 4, 8, 32, undefined].map(drawingPoolSize)).toEqual([1, 1, 2, 4, 4, 1]);
  });
});

describe("pool", () => {
  it("ships style geometry once per worker lease and releases it afterwards", () => {
    const port = new Port();
    const queue = new DrawingQueue([port], noop);
    const styling = { style: { id: "goofy" } } as Styling;
    const lease = queue.retain(walker, options, false, noop, noop, undefined, styling);
    lease.request(query(0));
    port.answer();
    lease.request(query(1));
    lease.release();
    expect(port.posted.map((request) => request.kind)).toEqual(["asset", "styling", "draw", "draw", "release-styling", "release"]);
    expect(port.posted[1]).toMatchObject({ lease: port.draws[0]?.lease, styling });
  });
  it("draws side by side and gives a freed worker the waiting drawing", () => {
    const ports = [new Port(), new Port()];
    const queue = new DrawingQueue(ports, noop);
    const leases = [0, 1, 2].map((index) => queue.retain(walker, options, false, noop, noop));
    leases.forEach((lease, index) => lease.request(query(index)));
    expect(ports.map((port) => port.draws.length)).toEqual([1, 1]);
    ports[1]!.answer();
    expect(ports.map((port) => port.draws.length)).toEqual([1, 2]);
  });

  it("serves the nearest first and re-reads ranks when a worker frees", () => {
    const port = new Port();
    const queue = new DrawingQueue([port], noop);
    const ranks = { busy: 9, far: 0, near: 1, inside: 2 };
    const make = (name: keyof typeof ranks, timeS: number) => { const lease = queue.retain(walker, options, false, noop, noop, () => ranks[name]); lease.request(query(timeS)); return lease; };
    make("busy", 0);
    make("far", 1);
    make("near", 2);
    make("inside", 3);
    port.answer();
    expect(port.draws[1]!.query).toEqual(query(3));
    port.answer();
    expect(port.draws[2]!.query).toEqual(query(2));
    ranks.far = 5;
    port.answer();
    expect(port.draws[3]!.query).toEqual(query(1));
  });

  it("starts workers when they are needed", () => {
    const spawned: Port[] = [];
    const queue = new DrawingQueue([], noop, { size: 3, spawn: () => { const port = new Port(); spawned.push(port); return port; } });
    const first = queue.retain(walker, options, false, noop, noop);
    first.request(query(0));
    expect(spawned).toHaveLength(1);
    queue.retain(walker, options, false, noop, noop).request(query(1));
    queue.retain(walker, options, false, noop, noop).request(query(2));
    queue.retain(walker, options, false, noop, noop).request(query(3));
    expect(spawned).toHaveLength(3);
    expect(spawned.map((port) => port.draws.length)).toEqual([1, 1, 1]);
  });

  it("ships an asset to a worker when it draws there and releases it everywhere", () => {
    const ports = [new Port(), new Port()];
    const queue = new DrawingQueue(ports, noop);
    const a = queue.retain(walker, options, false, noop, noop);
    const b = queue.retain(walker, options, false, noop, noop);
    a.request(query(0));
    b.request(query(1));
    expect(ports.map((port) => port.posted.filter((request) => request.kind === "asset").length)).toEqual([1, 1]);
    a.release();
    expect(ports.every((port) => port.posted.every((request) => request.kind !== "release"))).toBe(true);
    b.release();
    expect(ports.map((port) => port.posted.filter((request) => request.kind === "release").length)).toEqual([1, 1]);
  });

  it("hands the drawing of a failed worker to another", () => {
    const ports = [new Port(), new Port()];
    const queue = new DrawingQueue(ports, noop);
    queue.retain(walker, options, false, noop, noop).request(query(0));
    queue.retain(walker, options, false, noop, noop).request(query(1));
    ports[0]!.fail();
    expect(ports[0]!.terminated).toBe(true);
    expect(ports[1]!.draws.map((request) => request.query)).toEqual([query(1)]);
    ports[1]!.answer();
    expect(ports[1]!.draws.map((request) => request.query)).toEqual([query(1), query(0)]);
  });

  it("does not draw a cancelled request", () => {
    const port = new Port();
    const queue = new DrawingQueue([port], noop);
    queue.retain(walker, options, false, noop, noop).request(query(0));
    const waiting = queue.retain(walker, options, false, noop, noop);
    waiting.request(query(1));
    waiting.cancelPending();
    port.answer();
    expect(port.draws).toHaveLength(1);
  });
});

describe("live set rank", () => {
  it("ranks inside, near and far previews", () => {
    const callbacks: { readonly callback: IntersectionObserverCallback; readonly margin: boolean; readonly elements: Set<Element> }[] = [];
    vi.stubGlobal("IntersectionObserver", class {
      readonly watch: (typeof callbacks)[number];
      constructor(callback: IntersectionObserverCallback, init?: IntersectionObserverInit) { this.watch = { callback, margin: init?.rootMargin !== undefined, elements: new Set() }; callbacks.push(this.watch); }
      observe(element: Element): void { this.watch.elements.add(element); }
      unobserve(element: Element): void { this.watch.elements.delete(element); }
      disconnect(): void { this.watch.elements.clear(); }
    });
    const set = new PreviewLiveSet();
    const seats = ["inside", "near", "far"].map(() => { const element = document.createElement("div"); return { element, seat: set.seat({ element, live: noop }) }; });
    const see = (element: Element, inside: boolean, near: boolean): void => { for (const watch of callbacks) if (watch.elements.has(element)) watch.callback([{ target: element, isIntersecting: watch.margin ? near : inside } as IntersectionObserverEntry], watch as never); };
    see(seats[0]!.element, true, true);
    see(seats[1]!.element, false, true);
    see(seats[2]!.element, false, false);
    expect(seats.map(({ seat }) => seat.rank())).toEqual([2, 1, 0]);
    vi.unstubAllGlobals();
  });
});
