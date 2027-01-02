import * as React from "react";
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { InputView } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/✍️input-views/🟦️.tsx";

afterEach(cleanup);
it("retires the old colour draft when Draw changes selected layer with identical paint", () => {
  const dispatch = vi.fn();
  const record = (layer: string) => ({ id: 1, key: "drawing-inspector.fillColor.input", accessibility: { label: "Fill" }, component: { type: "input", kind: "color", value: "#ff0000" }, bindings: [{ trigger: "change", action: { name: "patchLayers" }, args: { field: "fillColor", layerIds: [layer] } }] });
  let current = record("first");
  const context = { controls: { identity: {}, surface: () => "raster", subscribe: () => () => {}, value: () => undefined, disabled: () => false, dispatch, read: () => current } };
  const view = render(<InputView record={current as never} context={context as never} />);
  fireEvent.click(screen.getByRole("button", { name: /Fill/ }));
  const input = document.querySelector("[data-slot=popover-content] input.font-mono") as HTMLInputElement;
  fireEvent.change(input, { target: { value: "#00ff00" } });
  current = record("second");
  view.rerender(<InputView record={current as never} context={context as never} />);
  expect(document.querySelector("[data-slot=popover-content] input.font-mono")).toBeNull();
  fireEvent.blur(input);
  expect(dispatch).not.toHaveBeenCalled();
});

it("keeps a steady gesture when an earlier delivered preview is published late", async () => {
  class Pointer extends MouseEvent { readonly pointerId: number; constructor(type: string, init: PointerEventInit = {}) { super(type, init); this.pointerId = init.pointerId ?? 0; } }
  vi.stubGlobal("PointerEvent", Pointer);
  let finish: (() => void) | undefined;
  const dispatch = vi.fn(() => new Promise<void>(resolve => { finish ??= resolve; }));
  const record = (value: string) => ({ id: 1, key: "drawing-inspector.fillColor.input", accessibility: { label: "Fill" }, component: { type: "input", kind: "color", value }, bindings: [{ trigger: "change", action: { name: "patchLayers" }, args: { field: "fillColor", layerIds: ["first"] } }] });
  let current = record("#ff0000");
  const context = { controls: { identity: {}, surface: () => "raster", subscribe: () => () => {}, value: () => undefined, disabled: () => false, dispatch, read: () => current } };
  const view = render(<InputView record={current as never} context={context as never} />);
  fireEvent.click(screen.getByRole("button", { name: /Fill/ }));
  const area = screen.getAllByRole("slider")[0]!;
  area.setPointerCapture = () => {};
  area.getBoundingClientRect = () => new DOMRect(0, 0, 100, 100);
  fireEvent.pointerDown(area, { pointerId: 7, clientX: 20, clientY: 20 });
  expect(dispatch).toHaveBeenCalledTimes(1);
  const first = (dispatch.mock.calls[0]![2] as { value: string }).value;
  for (let i = 0; i < 160; i++) fireEvent.pointerMove(area, { pointerId: 7, clientX: i % 100, clientY: i < 100 ? 40 : 70 });
  current = record(first);
  view.rerender(<InputView record={current as never} context={context as never} />);
  expect(area.getAttribute("aria-valuenow")).toBe("59");
  fireEvent.pointerUp(area, { pointerId: 7, clientX: 80, clientY: 80 });
  await act(async () => { finish?.(); await Promise.resolve(); await Promise.resolve(); });
  expect(dispatch.mock.calls[1]?.[2]).toMatchObject({ commit: true });
  vi.unstubAllGlobals();
});
