/** 🧱️ The mounted gumball overlay's body grab, through the real component: a press on a selected body's rect (an SVG shape that
 * hit-tests regardless of paint, `pointer-events: all` — a transparent fill is not hit-testable in every engine), a move and the
 * release dispatch the stream and the commit of ONE translate over both axes, from the shared corpus `🧫️fixtures/🧫️gumball-body`.
 * jsdom has no layout, so the stacking is asserted structurally: the body rect precedes every handle in the SVG (so the knobs paint
 * and hit above it) and the SVG itself follows the canvas in `Canvas2dHost`. */
import { act, cleanup, render } from "@semio-tech/ui-react/test";
import { createElement } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import corpus from "../🧫️fixtures/🧫️gumball-body/🔣️.json" with { type: "json" };
import ownership from "./🔣️pointer-ownership.json" with { type: "json" };
import visibility from "./🔣️visibility.json" with { type: "json" };
import { Canvas2dGumballOverlay } from "../../🧭️gumball/🟦️.tsx";

afterEach(cleanup);
Object.assign(globalThis.SVGElement.prototype, { setPointerCapture: () => undefined, releasePointerCapture: () => undefined });

function mount() {
  const onDispatch = vi.fn();
  const element = (activeUtility: string) => createElement("div", { className: "semio-canvas-2d-host" }, createElement(Canvas2dGumballOverlay, { layersJson: JSON.stringify([corpus.layer]), activeUtility, camera: corpus.camera, viewportWidth: corpus.viewport.width, viewportHeight: corpus.viewport.height, onDispatch }));
  const view = render(element("transform"));
  return { onDispatch, svg: view.container.querySelector("svg")!, rect: view.container.querySelector("rect")!, hide: () => view.rerender(element("select")) };
}

function pointer(target: Element, type: string, point: { readonly x: number; readonly y: number }) {
  act(() => { target.dispatchEvent(new MouseEvent(type, { bubbles: true, cancelable: true, clientX: point.x, clientY: point.y, button: 0 })); });
}

describe("canvas2d gumball body overlay", () => {
  it("dispatches the stream and the commit of one free move from a press on the body rect", () => {
    const { onDispatch, rect } = mount();
    const { press, release, stream, commit } = corpus.drag;
    pointer(rect, "pointerdown", press);
    pointer(rect, "pointermove", release);
    pointer(rect, "pointerup", release);
    expect(onDispatch.mock.calls).toEqual([[stream.action, stream.args], [commit.action, commit.args]]);
  });

  it("keeps the first pointer in control until release", () => {
    const { onDispatch, rect } = mount();
    const { press, release, stream, commit } = corpus.drag;
    const fire = (type: string, id: number, x: number, y: number) => {
      const event = new MouseEvent(type, { bubbles: true, cancelable: true, clientX: x, clientY: y, button: 0 });
      Object.defineProperty(event, "pointerId", { value: id });
      act(() => { rect.dispatchEvent(event); });
    };
    const points = { press, release, foreign: ownership.foreign };
    for (const event of ownership.events) {
      const point = points[event.point as keyof typeof points];
      fire(event.type, event.id, point.x, point.y);
    }
    const expected = { stream, commit };
    expect(onDispatch.mock.calls).toEqual(ownership.expected.map((name) => {
      const payload = expected[name as keyof typeof expected];
      return [payload.action, payload.args];
    }));
  });

  it.each(visibility.orders)("aborts once when visibility and capture loss occur in order %j", (...order) => {
    const { onDispatch, rect, hide } = mount();
    const { press, release, stream } = corpus.drag;
    pointer(rect, "pointerdown", press);
    pointer(rect, "pointermove", release);
    for (const event of order) {
      if (event === "hide") act(hide);
      else pointer(rect, event, release);
    }
    expect(onDispatch.mock.calls).toEqual([[stream.action, stream.args], [visibility.abort.action, visibility.abort.args]]);
  });

  it("makes the body rect hit-testable without paint and orders it below every handle", () => {
    const { svg, rect } = mount();
    expect((rect as SVGElement).style.pointerEvents).toBe("all");
    const children = [...svg.children];
    const knobs = children.filter((child) => child.tagName === "circle" && child.classList.contains("pointer-events-auto"));
    expect(knobs.length).toBeGreaterThan(0);
    for (const knob of knobs) expect(children.indexOf(rect)).toBeLessThan(children.indexOf(knob));
  });
});
