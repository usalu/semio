/** 👻️ The gumball gesture feedback: the overlay hands the host screen-space shapes in the very pointer event (live or not,
 * before the app is asked anything), the shapes follow the pointer by the gumball algebra re-derived with `gl-matrix`, and
 * the canvas session paints them in the same frame it is told — no wasm turn between pointer and pixel. */
import { act, cleanup, render } from "@semio-tech/ui-react/test";
import { vec2 } from "gl-matrix";
import { createElement } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import corpus from "../🧫️fixtures/🧫️gumball-body/🔣️.json" with { type: "json" };
import { canvas2dGumballBegin, canvas2dGumballGhost, canvas2dGumballPivotScreen, Canvas2dGumballOverlay, type Canvas2dGumballGhostShape, type Canvas2dGumballMeta } from "../../🧭️gumball/🟦️.tsx";
import { drawGumballGhost } from "../../🖍️layer-paint/🟦️.ts";

afterEach(cleanup);
Object.assign(globalThis.SVGElement.prototype, { setPointerCapture: () => undefined, releasePointerCapture: () => undefined });

const meta = corpus.layer.gumball as unknown as Canvas2dGumballMeta;
const view = { camera: corpus.camera, viewportWidth: corpus.viewport.width, viewportHeight: corpus.viewport.height };

function pointer(target: Element, type: string, point: { readonly x: number; readonly y: number }) {
  act(() => { target.dispatchEvent(new MouseEvent(type, { bubbles: true, cancelable: true, clientX: point.x, clientY: point.y, button: 0 })); });
}

describe("canvas2d gumball gesture feedback", () => {
  it("hands the host the shapes on press and every move, in the same event as the dispatch, and clears them on release", () => {
    const calls: string[] = [];
    const onGhost = vi.fn((shapes: readonly Canvas2dGumballGhostShape[] | null) => calls.push(shapes ? "ghost" : "clear"));
    const onDispatch = vi.fn(() => calls.push("dispatch"));
    const { container } = render(createElement("div", { className: "semio-canvas-2d-host" }, createElement(Canvas2dGumballOverlay, { layersJson: JSON.stringify([corpus.layer]), activeUtility: "transform", camera: corpus.camera, viewportWidth: corpus.viewport.width, viewportHeight: corpus.viewport.height, onDispatch, onGhost })));
    const rect = container.querySelector("rect")!;
    const { press, release } = corpus.drag;
    pointer(rect, "pointerdown", press);
    pointer(rect, "pointermove", release);
    pointer(rect, "pointerup", release);
    expect(calls).toEqual(["ghost", "ghost", "dispatch", "dispatch", "clear"]);
  });

  it("offsets a move ghost by exactly the pointer travel from the pivot, re-derived with gl-matrix", () => {
    const gesture = canvas2dGumballBegin(meta, "moveX", 300, 200);
    const pivot = canvas2dGumballPivotScreen(gesture.pivotLayer, view);
    const shapes = canvas2dGumballGhost(gesture, view, 340, 230);
    const expected = vec2.add(vec2.create(), [pivot.x, pivot.y], [40, 0]);
    const line = shapes.find((shape) => shape.kind === "line")!;
    expect(line).toMatchObject({ kind: "line", x1: pivot.x, y1: pivot.y, x2: expected[0], y2: expected[1] });
  });

  it("rings a scaling at the pointer reach and arms a turn to the pointer", () => {
    const scale = canvas2dGumballGhost(canvas2dGumballBegin(meta, "scaleUniform", 0, 0), view, 100, 300);
    const pivot = canvas2dGumballPivotScreen(meta.pivotLayer, view);
    expect(scale.find((shape) => shape.kind === "ring")).toMatchObject({ r: vec2.dist([pivot.x, pivot.y], [100, 300]) });
    const turn = canvas2dGumballGhost(canvas2dGumballBegin(meta, "rotate", 0, 0), view, 120, 90);
    expect(turn.find((shape) => shape.kind === "line")).toMatchObject({ x2: 120, y2: 90, dash: false });
  });

  it("paints every shape kind onto the canvas in one call", () => {
    const ops: string[] = [];
    const ctx = new Proxy({}, { get: (_, name) => name === "canvas" ? {} : (..._: unknown[]) => { ops.push(String(name)); }, set: () => true }) as unknown as CanvasRenderingContext2D;
    drawGumballGhost(ctx, [{ kind: "line", x1: 0, y1: 0, x2: 1, y2: 1, dash: true }, { kind: "ring", cx: 1, cy: 1, r: 2, dash: false }, { kind: "dot", cx: 0, cy: 0, r: 3 }], "#f59e0b");
    expect(ops.filter((op) => op === "stroke").length).toBe(2);
    expect(ops.filter((op) => op === "fill").length).toBe(1);
    expect(ops).toContain("lineTo");
    expect(ops.filter((op) => op === "arc").length).toBe(2);
  });
});
