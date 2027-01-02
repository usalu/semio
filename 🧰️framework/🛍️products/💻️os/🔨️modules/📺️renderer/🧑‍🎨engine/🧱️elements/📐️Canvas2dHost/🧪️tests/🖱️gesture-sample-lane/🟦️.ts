/** 🖱️ `Canvas2dHost`'s pointer path through the gesture sample lane (ticket 26/09/16/INPUT-CAUSALITY-LEDGER,
 * design §1 L4 / §2 D), stated as laws over `JsonLayersCanvasSession` with a receiver whose round trips the
 * test settles by hand — "in flight" is a fact the law controls, never a timing accident.
 *
 * What this replaced: one `canvasPointerMove` guest round trip per DOM `pointermove` (a one-second marquee
 * at 60 Hz drained for 1–3 s after mouseup), and `pointerleave` forging a `canvasPointerUp`.
 *   1. N moves while the first dispatch is unresolved cost ONE `canvasPointerMove` carrying all N samples
 *      in order, with `x`/`y` the last sample;
 *   2. down → moves → up arrive as `canvasPointerDown`, `canvasPointerMove`*, `canvasPointerUp { cancelled:
 *      false }`, in that order, never interleaved;
 *   3. a cancel is `canvasPointerUp { cancelled: true }`, and outside a gesture it is a no-op;
 *   4. the lane is armed by the promise `dispatch` returns — a rejected round trip frees it and the owed
 *      items still go out.
 */
import { describe, expect, it } from "vitest";
import hoverGeometry from "./hover-geometry.json";
import { createCanvasPointerGestureLane, type CanvasPointerDispatch } from "../../👆️pointer-lane/🟦️.ts";
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";

type Sent = { readonly action: string; readonly args: Record<string, unknown> };

/** 🔌️ A receiver that records every dispatch and hands the test one deferred promise per send. */
function manualReceiver() {
  const sent: Sent[] = [];
  const pending: { resolve: () => void; reject: (error: unknown) => void }[] = [];
  const dispatch: CanvasPointerDispatch = (action, args) => {
    sent.push({ action, args: args ?? {} });
    return new Promise<void>((resolve, reject) => pending.push({ resolve, reject }));
  };
  const flush = async (): Promise<void> => {
    await Promise.resolve();
    await Promise.resolve();
    await Promise.resolve();
  };
  return {
    sent,
    pending,
    dispatch,
    async settleOne(): Promise<void> {
      const next = pending.shift();
      if (!next) throw new Error("nothing in flight");
      next.resolve();
      await flush();
    },
    async rejectOne(): Promise<void> {
      const next = pending.shift();
      if (!next) throw new Error("nothing in flight");
      next.reject(new Error("refused"));
      await flush();
    },
    async settleAll(): Promise<void> {
      while (pending.length > 0) await this.settleOne();
    },
  };
}

function session(dispatch: CanvasPointerDispatch, meta: { releaseAfterMove?: boolean } = {}): JsonLayersCanvasSession {
  const picture = JSON.stringify([{ role: "meta", ...meta }]);
  const live = new JsonLayersCanvasSession(() => picture, { x: 0, y: 0, zoom: 1 }, () => undefined, dispatch);
  live.setSize(640, 480, 1);
  return live;
}

describe("🖱️ Canvas2dHost gesture sample lane", () => {
  it("publishes and clears the attached picture's geometry witness", async () => {
    let picture = JSON.stringify([{ role: "meta", hoverGeometry: hoverGeometry.initial }]);
    const attributes = new Map<string, string>();
    const surface = { setAttribute: (key: string, value: string) => attributes.set(key, value), removeAttribute: (key: string) => attributes.delete(key) };
    const canvas = { closest: () => surface, getContext: () => null } as unknown as HTMLCanvasElement;
    const live = new JsonLayersCanvasSession(() => picture, { x: 0, y: 0, zoom: 1 }, () => undefined);
    await live.attachCanvas(canvas, 640, 480, 1);
    expect(attributes.get("data-canvas-hover-geometry")).toBe(hoverGeometry.initial);
    picture = JSON.stringify([{ role: "meta", hoverGeometry: hoverGeometry.changed }]);
    live.syncLayersJson();
    expect(attributes.get("data-canvas-hover-geometry")).toBe(hoverGeometry.changed);
    picture = "[]"; live.syncLayersJson();
    expect(attributes.has("data-canvas-hover-geometry")).toBe(false);
    picture = JSON.stringify([{ role: "meta", hoverGeometry: hoverGeometry.initial }]); live.syncLayersJson();
    live.detachGpu();
    expect(attributes.has("data-canvas-hover-geometry")).toBe(false);
  });

  it("re-hits a stationary pointer only when opted-in geometry changes", async () => {
    const receiver = manualReceiver();
    let picture = JSON.stringify([{ role: "meta", hoverGeometry: hoverGeometry.initial }]);
    const live = new JsonLayersCanvasSession(() => picture, { x: 0, y: 0, zoom: 1 }, () => undefined, receiver.dispatch);
    live.setSize(640, 480, 1);
    live.syncLayersJson();
    live.pointerMove(hoverGeometry.screen[0]!, hoverGeometry.screen[1]!, { shift: true });
    live.updateCamera({ x: 20, y: 0, zoom: 2 });
    picture = JSON.stringify([{ role: "meta", hoverGeometry: hoverGeometry.changed }, { role: "overlay" }]);
    live.syncLayersJson();
    live.syncLayersJson();
    await receiver.settleAll();
    expect(receiver.sent.map(({ action }) => action)).toEqual(["canvasPointerMove", "canvasPointerMove"]);
    expect(receiver.sent[1]!.args).toMatchObject({ x: 330, y: 250, worldX: hoverGeometry.worldAfterCamera[0], worldY: hoverGeometry.worldAfterCamera[1], shift: true });
    picture = JSON.stringify([{ role: "meta", hoverGeometry: hoverGeometry.changed }, { role: "overlay", id: "changed" }]);
    live.syncLayersJson();
    await receiver.settleAll();
    expect(receiver.sent).toHaveLength(2);
    live.pointerHoverLeave();
    picture = JSON.stringify([{ role: "meta", hoverGeometry: "geometry-c" }]);
    live.syncLayersJson();
    await receiver.settleAll();
    expect(receiver.sent.map(({ action }) => action)).toEqual(["canvasPointerMove", "canvasPointerMove", "canvasPointerLeave"]);
    live.pointerDown(330, 250, 0, false);
    picture = JSON.stringify([{ role: "meta", hoverGeometry: "geometry-d" }]);
    live.syncLayersJson();
    await receiver.settleAll();
    expect(receiver.sent.map(({ action }) => action)).toEqual(["canvasPointerMove", "canvasPointerMove", "canvasPointerLeave", "canvasPointerDown"]);
  });

  it("adopts a new witness under an idle pointer without reentrant replay, and ignores invalid or disabled witnesses", async () => {
    let picture = JSON.stringify([{ role: "meta" }]);
    let sends = 0;
    let live: JsonLayersCanvasSession;
    live = new JsonLayersCanvasSession(() => picture, { x: 0, y: 0, zoom: 1 }, () => undefined, () => { sends += 1; live.syncLayersJson(); });
    live.setSize(640, 480, 1);
    live.pointerMove(330, 250);
    await Promise.resolve();
    picture = JSON.stringify([{ role: "meta", hoverGeometry: "" }]);
    live.syncLayersJson();
    expect(sends).toBe(1);
    picture = JSON.stringify([{ role: "meta", hoverGeometry: hoverGeometry.initial }]);
    live.syncLayersJson();
    await Promise.resolve();
    await Promise.resolve();
    expect(sends).toBe(2);
    picture = JSON.stringify([{ role: "meta", hover: false, hoverGeometry: hoverGeometry.changed }]);
    live.syncLayersJson();
    await Promise.resolve();
    expect(sends).toBe(2);
  });

  it("carries pen pressure on the press and one pressure per batched sample, and none for a mouse", async () => {
    const held = { shift: false, ctrl: false, meta: false, alt: false };
    const receiver = manualReceiver();
    const live = session(receiver.dispatch);
    live.pointerDown(10, 10, 0, false, { ...held, pressure: 0.25 });
    live.pointerMove(20, 20, { ...held, pressure: 0.5 });
    live.pointerMove(30, 30, { ...held, pressure: 0.75 });
    await receiver.settleAll();
    expect(receiver.sent[0]!.args.pressure).toBe(0.25);
    expect(receiver.sent[1]!.args.pressure).toBe(0.75);
    expect(receiver.sent[1]!.args.pressures).toEqual([0.5, 0.75]);

    const mouse = manualReceiver();
    const plain = session(mouse.dispatch);
    plain.pointerDown(10, 10, 0, false, held);
    plain.pointerMove(20, 20, held);
    await mouse.settleAll();
    for (const sent of mouse.sent) {
      expect(sent.args).not.toHaveProperty("pressure");
      expect(sent.args).not.toHaveProperty("pressures");
    }
  });

  it("batches 40 moves issued while the press is unresolved into ONE canvasPointerMove carrying every sample in order", async () => {
    const receiver = manualReceiver();
    const live = session(receiver.dispatch);
    live.pointerDown(10, 10, 0, false, { shift: false, ctrl: false, meta: false, alt: false });
    expect(receiver.sent.map((entry) => entry.action)).toEqual(["canvasPointerDown"]);
    for (let index = 1; index <= 40; index += 1) live.pointerMove(10 + index, 10 + 2 * index);
    expect(receiver.sent.length).toBe(1);
    await receiver.settleOne();
    expect(receiver.sent.length).toBe(2);
    const move = receiver.sent[1]!;
    expect(move.action).toBe("canvasPointerMove");
    const samples = move.args.samples as readonly (readonly [number, number])[];
    expect(samples.length).toBe(40);
    expect(samples.map(([x]) => x)).toEqual(Array.from({ length: 40 }, (_, index) => 11 + index));
    expect(samples[39]).toEqual([50, 90]);
    expect(move.args.x).toBe(50);
    expect(move.args.y).toBe(90);
    expect(move.args.width).toBe(640);
    expect(move.args.height).toBe(480);
    await receiver.settleAll();
    expect(receiver.sent.length).toBe(2);
  });

  it("keeps only the newest samples of a stalled batch, so the guest never replays the stale path of a long stall (latest wins)", async () => {
    const receiver = manualReceiver();
    const live = session(receiver.dispatch);
    live.pointerDown(0, 0, 0, false, { shift: false, ctrl: false, meta: false, alt: false });
    for (let index = 1; index <= 300; index += 1) live.pointerMove(index, 2 * index);
    expect(receiver.sent.length).toBe(1);
    expect(live.gestureLane()!.owed()).toBe(256);
    await receiver.settleOne();
    expect(receiver.sent.length).toBe(2);
    const move = receiver.sent[1]!;
    const samples = move.args.samples as readonly (readonly [number, number])[];
    const worldSamples = move.args.worldSamples as readonly (readonly [number, number])[];
    expect(samples.length).toBe(256);
    expect(samples[0]).toEqual([45, 90]);
    expect(samples[255]).toEqual([300, 600]);
    expect(worldSamples.length).toBe(256);
    expect(move.args).toMatchObject({ x: 300, y: 600 });
    await receiver.settleAll();
    expect(receiver.sent.length).toBe(2);
  });

  it("delivers down, moves, up in issue order and never interleaves the release with owed samples", async () => {
    const receiver = manualReceiver();
    const live = session(receiver.dispatch);
    live.pointerDown(0, 0, 0, false, { shift: true, ctrl: false, meta: false, alt: false });
    live.pointerMove(1, 1);
    live.pointerMove(2, 2);
    live.pointerUp(3, 3, { shift: true, ctrl: false, meta: false, alt: false });
    live.pointerMove(4, 4);
    await receiver.settleAll();
    expect(receiver.sent.map((entry) => entry.action)).toEqual(["canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "canvasPointerMove"]);
    expect(receiver.sent[0]!.args).toMatchObject({ x: 0, y: 0, button: 0, shift: true, ctrl: false, meta: false, alt: false, width: 640, height: 480 });
    expect(receiver.sent[1]!.args.samples).toEqual([
      [1, 1],
      [2, 2],
    ]);
    expect(receiver.sent[2]!.args).toMatchObject({ x: 3, y: 3, shift: true, cancelled: false, width: 640, height: 480 });
    expect(receiver.sent[3]!.args).toMatchObject({ x: 4, y: 4, samples: [[4, 4]] });
  });

  it("stamps every command with its sample's world position under the camera held when it was sampled", async () => {
    const receiver = manualReceiver();
    const live = new JsonLayersCanvasSession(() => "[]", { x: 10, y: -5, zoom: 2 }, () => undefined, receiver.dispatch);
    live.setSize(640, 480, 1);
    live.pointerDown(320, 240, 0, false, { shift: false, ctrl: false, meta: false, alt: false });
    live.pointerMove(330, 250);
    live.pointerMove(340, 260);
    live.updateCamera({ x: 0, y: 0, zoom: 1 });
    live.pointerUp(340, 260, { shift: false, ctrl: false, meta: false, alt: false });
    await receiver.settleAll();
    expect(receiver.sent.map((entry) => entry.action)).toEqual(["canvasPointerDown", "canvasPointerMove", "canvasPointerUp"]);
    expect(receiver.sent[0]!.args).toMatchObject({ worldX: 10, worldY: -5 });
    expect(receiver.sent[1]!.args).toMatchObject({ worldX: 20, worldY: 5, worldSamples: [[15, 0], [20, 5]] });
    expect(receiver.sent[2]!.args).toMatchObject({ worldX: 20, worldY: 20, cancelled: false });
  });

  it("turns a cancel mid-gesture into canvasPointerUp { cancelled: true } at the last known sample, and ignores one outside a gesture", async () => {
    const receiver = manualReceiver();
    const live = session(receiver.dispatch);
    live.pointerMove(5, 5);
    live.pointerCancel();
    await receiver.settleAll();
    expect(receiver.sent.map((entry) => entry.action)).toEqual(["canvasPointerMove"]);
    live.pointerDown(20, 20, 0, false, { shift: false, ctrl: false, meta: false, alt: false });
    live.pointerMove(30, 40);
    live.pointerCancel();
    await receiver.settleAll();
    expect(receiver.sent.map((entry) => entry.action)).toEqual(["canvasPointerMove", "canvasPointerDown", "canvasPointerMove", "canvasPointerUp"]);
    expect(receiver.sent[3]!.args).toMatchObject({ x: 30, y: 40, cancelled: true, shift: false, ctrl: false, meta: false, alt: false, width: 640, height: 480 });
    live.pointerMove(50, 60);
    live.pointerUp(50, 60, { shift: false, ctrl: false, meta: false, alt: false });
    live.pointerCancel();
    await receiver.settleAll();
    expect(receiver.sent.length).toBe(4);
    live.pointerDown(1, 1, 0, false, { shift: false, ctrl: false, meta: false, alt: false });
    await receiver.settleAll();
    expect(receiver.sent.length).toBe(5);
    expect(receiver.sent[4]!.action).toBe("canvasPointerDown");
  });

  it("frees the lane on a refused round trip and still sends what was owed", async () => {
    const receiver = manualReceiver();
    const warned: string[] = [];
    const original = console.warn;
    console.warn = (message: unknown) => {
      warned.push(String(message));
    };
    try {
      const lane = createCanvasPointerGestureLane(receiver.dispatch, () => ({ width: 640, height: 480 }));
      lane.begin(1, [0, 0, {shift:false,ctrl:false,meta:false,alt:false}, 0, 0], { button: 0, shift: false, ctrl: false, meta: false, alt: false, width: 640, height: 480 });
      lane.offer([1, 1, {shift:false,ctrl:false,meta:false,alt:false}, 1, 1]);
      lane.end([2, 2, {shift:false,ctrl:false,meta:false,alt:false}, 2, 2], { shift: false, ctrl: false, meta: false, alt: false, width: 640, height: 480 });
      expect(lane.inFlight()).toBe(true);
      await receiver.rejectOne();
      expect(warned.length).toBe(1);
      expect(warned[0]).toContain("canvas2d gesture lane");
      await receiver.settleAll();
      expect(receiver.sent.map((entry) => entry.action)).toEqual(["canvasPointerDown", "canvasPointerMove", "canvasPointerUp"]);
      expect(lane.inFlight()).toBe(false);
      expect(lane.owed()).toBe(0);
    } finally {
      console.warn = original;
    }
  });

  it("keeps the pan branch off the lane: a middle-button drag moves the camera locally and dispatches nothing", async () => {
    const receiver = manualReceiver();
    const cameras: { x: number; y: number; zoom: number }[] = [];
    const live = new JsonLayersCanvasSession(() => "[]", { x: 0, y: 0, zoom: 1 }, (camera) => cameras.push(camera), receiver.dispatch);
    live.setSize(640, 480, 1);
    live.pointerDown(100, 100, 1, false, { shift: false, ctrl: false, meta: false, alt: false });
    live.pointerMove(110, 120);
    live.pointerCancel();
    live.pointerMove(200, 200);
    await receiver.settleAll();
    expect(cameras.length).toBe(1);
    expect(cameras[0]).toMatchObject({ x: -10, y: -20 });
    expect(receiver.sent.map((entry) => entry.action)).toEqual(["canvasPointerMove"]);
    expect(receiver.sent[0]!.args).toMatchObject({ x: 200, y: 200 });
  });

  it("retains move modifiers at sampling time across delayed dispatch and release", async () => {
    const receiver = manualReceiver();
    const live = session(receiver.dispatch);
    const keys = { shift: true, alt: true, ctrl: false, meta: false };
    live.pointerDown(0, 0, 0, false);
    live.pointerMove(10, 20, keys);
    keys.shift = false;
    keys.alt = false;
    live.pointerUp(10, 20, keys);
    live.pointerMove(30, 40, keys);
    await receiver.settleAll();
    expect(receiver.sent[1]!.args).toMatchObject({ x: 10, y: 20, shift: true, alt: true, samples: [[10,20]] });
    expect(receiver.sent[2]!.args).toMatchObject({ shift: false, alt: false, cancelled: false });
    expect(receiver.sent[3]!.args).toMatchObject({ x: 30, y: 40, shift: false, alt: false });
  });

  it("applies the persistent selection mode to plain presses and releases so the radios govern clicks, marquee and lasso", async () => {
    const none = { shift: false, ctrl: false, meta: false, alt: false };
    const expected = { replace: [false, false], additive: [true, false], subtractive: [false, true], invertive: [true, true] } as const;
    for (const [mode, [shift, ctrl]] of Object.entries(expected)) {
      const receiver = manualReceiver();
      const live = new JsonLayersCanvasSession(() => "[]", { x: 0, y: 0, zoom: 1 }, () => undefined, receiver.dispatch, undefined, () => mode as "replace");
      live.setSize(640, 480, 1);
      live.pointerDown(5, 5, 0, false, none);
      live.pointerUp(60, 60, none);
      await receiver.settleAll();
      expect(receiver.sent[0]!.args, mode).toMatchObject({ shift, ctrl, meta: false });
      expect(receiver.sent.at(-1)!.args, mode).toMatchObject({ shift, ctrl, meta: false });
    }
  });
  it("keeps a left drag marquee-ing instead of panning while a non-selective radio is on", async () => {
    const none = { shift: false, ctrl: false, meta: false, alt: false };
    for (const [mode, selecting] of [["replace", false], ["additive", true], ["subtractive", true], ["invertive", true]] as const) {
      const receiver = manualReceiver();
      const live = new JsonLayersCanvasSession(() => JSON.stringify([{ role: "meta", leftDragPans: true }]), { x: 0, y: 0, zoom: 1 }, () => undefined, receiver.dispatch, undefined, () => mode);
      live.setSize(640, 480, 1);
      live.pointerDown(5, 5, 0, false, none);
      live.pointerMove(60, 60, none);
      live.pointerUp(60, 60, none);
      await receiver.settleAll();
      expect(receiver.sent.some(({ action }) => action === "canvasPointerDown"), mode).toBe(selecting);
    }
  });
  describe("a utility that declares releaseAfterMove", () => {
    const none = { shift: false, ctrl: false, meta: false, alt: false };
    const declared = (dispatch: CanvasPointerDispatch) => session(dispatch, { releaseAfterMove: true });

    it("dispatches only the press for a plain click, and the lane is free for the next gesture", async () => {
      const receiver = manualReceiver();
      const live = declared(receiver.dispatch);
      live.pointerDown(10, 10, 0, false, none);
      live.pointerMove(12, 11, none);
      live.pointerUp(12, 11, none);
      await receiver.settleAll();
      expect(receiver.sent.map((entry) => entry.action)).toEqual(["canvasPointerDown", "canvasPointerMove"]);
      expect(live.gestureLane()!.activeGesture()).toBeNull();
      live.pointerDown(30, 30, 0, false, none);
      live.pointerUp(30, 30, none);
      await receiver.settleAll();
      expect(receiver.sent.map((entry) => entry.action)).toEqual(["canvasPointerDown", "canvasPointerMove", "canvasPointerDown"]);
    });

    it("dispatches press, moves and release once the pointer travelled past the click threshold", async () => {
      const receiver = manualReceiver();
      const live = declared(receiver.dispatch);
      const shift = { ...none, shift: true };
      live.pointerDown(10, 10, 0, false, shift);
      live.pointerMove(40, 40, shift);
      live.pointerMove(11, 10, shift);
      live.pointerUp(11, 10, shift);
      await receiver.settleAll();
      expect(receiver.sent.map((entry) => entry.action)).toEqual(["canvasPointerDown", "canvasPointerMove", "canvasPointerUp"]);
      expect(receiver.sent[2]!.args).toMatchObject({ cancelled: false });
    });

    it("keeps the release of a gesture that never moved when the utility declares nothing", async () => {
      const receiver = manualReceiver();
      const live = session(receiver.dispatch);
      live.pointerDown(10, 10, 0, false, none);
      live.pointerUp(10, 10, none);
      await receiver.settleAll();
      expect(receiver.sent.map((entry) => entry.action)).toEqual(["canvasPointerDown", "canvasPointerUp"]);
    });

    it("still ends a tracked gesture with a cancelled release on pointercancel, moved or not", async () => {
      for (const travel of [0, 30]) {
        const receiver = manualReceiver();
        const live = declared(receiver.dispatch);
        live.pointerDown(10, 10, 0, false, none);
        if (travel > 0) live.pointerMove(10 + travel, 10, none);
        live.pointerCancel();
        await receiver.settleAll();
        expect(receiver.sent.map((entry) => entry.action), `${travel}`).toEqual(travel > 0 ? ["canvasPointerDown", "canvasPointerMove", "canvasPointerUp"] : ["canvasPointerDown", "canvasPointerUp"]);
        expect(receiver.sent.at(-1)!.args, `${travel}`).toMatchObject({ cancelled: true });
        expect(live.gestureLane()!.activeGesture()).toBeNull();
      }
    });
  });
});

import selectExcursion from "../🧫️fixtures/select-excursion.json";
import selectExcursionSchema from "../🧫️fixtures/select-excursion.schema.json";
import Ajv2020 from "ajv/dist/2020";
import { Vector2 } from "three";

describe("🏃️ selection excursion", () => {
  it("uses a valid language-neutral fixture", () => {
    expect(new Ajv2020().validate(selectExcursionSchema, selectExcursion)).toBe(true);
  });
  for (const row of selectExcursion) it(row.name, async () => {
    const receiver = manualReceiver();
    const live = new JsonLayersCanvasSession(() => JSON.stringify([{ role: "meta", utility: row.utility }]), { x: 0, y: 0, zoom: 1 }, () => undefined, receiver.dispatch);
    live.setSize(640, 480, 1);
    live.pointerDown(0, 0, 0, false);
    live.pointerMove(row.peak, 0);
    for (let i = 0; i < row.returns; i++) live.pointerMove(1, 0);
    live.pointerUp(1, 0);
    await receiver.settleAll();
    const moves = receiver.sent.filter(entry => entry.action === "canvasPointerMove");
    const delivered = moves.flatMap(entry => (entry.args.samples as readonly (readonly [number, number])[]).slice(-8));
    expect(new Vector2(row.peak, 0).length() > 4 && row.utility === "select").toBe(row.witness);
    expect(delivered.some(([x, y]) => new Vector2(x, y).length() > 4)).toBe(row.witness);
    expect(receiver.sent.at(-1)?.action).toBe("canvasPointerUp");
    expect(moves.length).toBeLessThanOrEqual(2);
  });
});

describe("🔐️ selection excursion ownership", () => {
  it("rearms on the next press and delivers cancellation in order", async () => {
    const receiver = manualReceiver();
    const live = new JsonLayersCanvasSession(() => JSON.stringify([{ role: "meta", utility: "select" }]), { x: 0, y: 0, zoom: 2 }, () => undefined, receiver.dispatch);
    live.setSize(640, 480, 1);
    live.pointerDown(0, 0, 0, false);
    live.pointerMove(4, 0);
    live.pointerMove(5, 0, { shift: true, ctrl: false, meta: false, alt: false });
    live.pointerCancel();
    live.pointerDown(0, 0, 0, false);
    live.pointerMove(7, 0);
    live.pointerUp(0, 0);
    await receiver.settleAll();
    const events = receiver.sent;
    expect(events.map(e => e.action)).toEqual(["canvasPointerDown", "canvasPointerMove", "canvasPointerMove", "canvasPointerUp", "canvasPointerDown", "canvasPointerMove", "canvasPointerUp"]);
    expect(events[2]!.args).toMatchObject({ x: 5, shift: true });
    expect(events[3]!.args.cancelled).toBe(true);
    expect(events[5]!.args.x).toBe(7);
  });
  it("does not add a threshold barrier to a secondary press", async () => {
    const receiver = manualReceiver();
    const live = new JsonLayersCanvasSession(() => JSON.stringify([{ role: "meta", utility: "select", secondaryPresses: true }]), { x: 0, y: 0, zoom: 1 }, () => undefined, receiver.dispatch);
    live.setSize(640, 480, 1);
    live.pointerDown(0, 0, 2, false);
    live.pointerMove(10, 0);
    for (let i = 0; i < 20; i++) live.pointerMove(1, 0);
    live.pointerUp(1, 0);
    await receiver.settleAll();
    expect(receiver.sent[0]!.args.button).toBe(2);
    const moves = receiver.sent.filter(e => e.action === "canvasPointerMove");
    expect(moves).toHaveLength(1);
    expect(moves[0]!.args.samples).toHaveLength(21);
  });
});
