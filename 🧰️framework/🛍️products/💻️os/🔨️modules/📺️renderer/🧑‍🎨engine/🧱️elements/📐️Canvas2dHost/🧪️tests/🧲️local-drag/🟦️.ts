/** 🧲️ A drag the host previews itself (the meta layer's `localDrag`): the marquee and lasso paint in the canvas frame of the pointer, no press and no move
 * reach the app, the one release carries the whole path, and the pointer events of one frame cost one paint.
 *   1. a declared drag sends NOTHING on press and on every move, and ONE `canvasPointerUp { path }` on release;
 *   2. a rectangle sends its two corners, a lasso its polyline decimated to the cap, press and release kept;
 *   3. a cancel sends nothing and frees the lane;
 *   4. N moves (or N gumball ghosts) of one frame paint once, in the next animation frame;
 *   5. the preview paints the rectangle and the polygon in screen pixels. */
import { afterEach, describe, expect, it, vi } from "vitest";
import { CANVAS_LOCAL_DRAG_PATH_MAX, createFrameCoalescer, decimatePath, localDragPath, type CanvasPointerDispatch } from "../../👆️pointer-lane/🟦️.ts";
import { drawLocalDrag } from "../../🖍️layer-paint/🟦️.ts";
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";

const none = { shift: false, ctrl: false, meta: false, alt: false };

function receiver() {
  const sent: { readonly action: string; readonly args: Record<string, unknown> }[] = [];
  const dispatch: CanvasPointerDispatch = (action, args) => {
    sent.push({ action, args: args ?? {} });
    return Promise.resolve();
  };
  return { sent, dispatch };
}

function frames() {
  const queue: (() => void)[] = [];
  vi.stubGlobal("requestAnimationFrame", (callback: () => void) => queue.push(callback));
  vi.stubGlobal("cancelAnimationFrame", (handle: number) => { queue[handle - 1] = () => undefined; });
  return { run: () => queue.splice(0).forEach((entry) => entry()) };
}

function localSession(shape: "rectangle" | "lasso", dispatch: CanvasPointerDispatch) {
  const live = new JsonLayersCanvasSession(() => "[]", { x: 0, y: 0, zoom: 1 }, () => undefined, dispatch);
  live.setSize(640, 480, 1);
  (live as any).localDrag = shape;
  return live;
}

afterEach(() => vi.unstubAllGlobals());

describe("a drag the host previews itself", () => {
  it("sends nothing for the press and the moves and one release carrying the rectangle's corners", async () => {
    const { sent, dispatch } = receiver();
    const live = localSession("rectangle", dispatch);
    live.pointerDown(10, 20, 0, false, none);
    for (let step = 1; step <= 20; step += 1) live.pointerMove(10 + step * 10, 20 + step * 5, none);
    expect(sent).toEqual([]);
    live.pointerUp(210, 120, { ...none, shift: true });
    await Promise.resolve();
    expect(sent.map((entry) => entry.action)).toEqual(["canvasPointerUp"]);
    expect(sent[0]!.args).toMatchObject({ x: 210, y: 120, shift: true, cancelled: false, path: [[10, 20], [210, 120]], width: 640, height: 480 });
    expect(live.gestureLane()!.activeGesture()).toBeNull();
  });

  it("sends a lasso's whole polyline, press first and release last", async () => {
    const { sent, dispatch } = receiver();
    const live = localSession("lasso", dispatch);
    live.pointerDown(10, 10, 0, false, none);
    for (const [x, y] of [[100, 10], [100, 100], [10, 100]] as const) live.pointerMove(x, y, none);
    live.pointerUp(12, 12, none);
    await Promise.resolve();
    expect(sent).toHaveLength(1);
    expect(sent[0]!.args.path).toEqual([[10, 10], [100, 10], [100, 100], [10, 100], [12, 12]]);
  });

  it("sends a plain click under the utility as a one-corner path, so the guest can pick", async () => {
    const { sent, dispatch } = receiver();
    const live = localSession("rectangle", dispatch);
    live.pointerDown(50, 60, 0, false, none);
    live.pointerUp(50, 60, none);
    await Promise.resolve();
    expect(sent.map((entry) => entry.action)).toEqual(["canvasPointerUp"]);
    expect(sent[0]!.args.path).toEqual([[50, 60], [50, 60]]);
  });

  it("sends nothing on a cancel and frees the lane for the next drag", async () => {
    const { sent, dispatch } = receiver();
    const live = localSession("rectangle", dispatch);
    live.pointerDown(10, 10, 0, false, none);
    live.pointerMove(90, 90, none);
    live.pointerCancel();
    expect(sent).toEqual([]);
    expect(live.gestureLane()!.activeGesture()).toBeNull();
    live.pointerUp(90, 90, none);
    live.pointerDown(20, 20, 0, false, none);
    live.pointerMove(80, 80, none);
    live.pointerUp(80, 80, none);
    await Promise.resolve();
    expect(sent.map((entry) => entry.action)).toEqual(["canvasPointerUp"]);
    expect(sent[0]!.args.path).toEqual([[20, 20], [80, 80]]);
  });

  it("paints once per animation frame however many pointer events the frame held", () => {
    const raf = frames();
    const { dispatch } = receiver();
    const live = localSession("lasso", dispatch);
    const paint = vi.spyOn(live, "renderFrame");
    live.pointerDown(10, 10, 0, false, none);
    for (let step = 1; step <= 50; step += 1) live.pointerMove(10 + step, 10 + step * 2, none);
    expect(paint).not.toHaveBeenCalled();
    raf.run();
    expect(paint).toHaveBeenCalledTimes(1);
    live.pointerMove(200, 200, none);
    live.pointerMove(210, 210, none);
    raf.run();
    expect(paint).toHaveBeenCalledTimes(2);
  });

  it("paints the gumball ghost per frame too, and a cleared ghost at once", () => {
    const raf = frames();
    const live = localSession("rectangle", receiver().dispatch);
    const paint = vi.spyOn(live, "renderFrame");
    for (let step = 0; step < 10; step += 1) live.setGestureGhost([{ kind: "dot", cx: step, cy: step, r: 2 }]);
    expect(paint).not.toHaveBeenCalled();
    raf.run();
    expect(paint).toHaveBeenCalledTimes(1);
    live.setGestureGhost([{ kind: "dot", cx: 1, cy: 1, r: 2 }]);
    live.setGestureGhost(null);
    expect(paint).toHaveBeenCalledTimes(2);
    raf.run();
    expect(paint).toHaveBeenCalledTimes(2);
  });
});

describe("the local drag path", () => {
  it("keeps a rectangle to its two corners and decimates a long lasso evenly with both ends kept", () => {
    expect(localDragPath("rectangle", [[1, 1], [5, 5], [9, 9]])).toEqual([[1, 1], [9, 9]]);
    const long = Array.from({ length: 5000 }, (_, index) => [index, index] as const);
    const lasso = localDragPath("lasso", long);
    expect(lasso).toHaveLength(CANVAS_LOCAL_DRAG_PATH_MAX);
    expect(lasso[0]).toEqual([0, 0]);
    expect(lasso.at(-1)).toEqual([4999, 4999]);
    expect(lasso.map(([x]) => x)).toEqual([...lasso.map(([x]) => x)].sort((left, right) => left - right));
    expect(decimatePath([1, 2, 3], 512)).toEqual([1, 2, 3]);
  });

  it("collapses requests into one run per frame and can flush or cancel it", () => {
    const queued: (() => void)[] = [];
    const run = vi.fn();
    const frame = createFrameCoalescer(run, (callback) => queued.push(callback), (handle) => { queued[handle - 1] = () => undefined; });
    frame.request();
    frame.request();
    frame.request();
    expect(queued).toHaveLength(1);
    queued.shift()!();
    expect(run).toHaveBeenCalledTimes(1);
    frame.request();
    frame.flush();
    expect(run).toHaveBeenCalledTimes(2);
    frame.request();
    frame.cancel();
    queued.splice(0).forEach((callback) => callback());
    expect(run).toHaveBeenCalledTimes(2);
  });

  it("paints the rectangle and the lasso polygon in screen pixels", () => {
    const ops: string[] = [];
    const ctx = new Proxy({}, { get: (_, name) => (...args: unknown[]) => { ops.push(`${String(name)}${name === "rect" ? `:${args.join(",")}` : ""}`); }, set: () => true }) as unknown as CanvasRenderingContext2D;
    drawLocalDrag(ctx, "rectangle", [[40, 30], [10, 10]], "#38bdf8", "rgba(0,0,0,0.1)");
    expect(ops).toContain("rect:10,10,30,20");
    ops.length = 0;
    drawLocalDrag(ctx, "lasso", [[0, 0], [10, 0], [10, 10]], "#38bdf8", "rgba(0,0,0,0.1)");
    expect(ops.filter((op) => op === "lineTo")).toHaveLength(2);
    expect(ops).toContain("closePath");
    ops.length = 0;
    drawLocalDrag(ctx, "lasso", [[0, 0]], "#38bdf8", "rgba(0,0,0,0.1)");
    expect(ops).toEqual([]);
  });
});
