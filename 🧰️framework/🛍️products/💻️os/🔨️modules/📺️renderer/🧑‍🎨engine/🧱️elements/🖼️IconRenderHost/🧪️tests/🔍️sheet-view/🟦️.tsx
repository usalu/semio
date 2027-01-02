// @vitest-environment jsdom

import { act, cleanup, fireEvent, render, waitFor } from "@semio-tech/ui-react/test";
import { configureHostPorts, uiI18n } from "@semio-tech/ui-react";
import { Matrix3, Vector2 } from "three";
import { afterEach, expect, it } from "vitest";
import { DrawingSheetView, type SheetFrame } from "../../🔍️sheet-view/🟦️.tsx";
import { IconRenderHost } from "../../🟦️.tsx";
import { opaqueSheetColor, rasterTooCoarse, sheetCamera, sheetCommand, sheetKeyCommand, sheetPercent, sheetPlacement, type SheetCommand, type SheetView } from "../../🔍️sheet-view/🧮️math/🟦️.ts";
import fixture from "../🧫️fixtures/🔍️sheet-view/🔣️.json";

afterEach(cleanup);

it("fits, zooms and pans the sheet as three.js transforms do", () => {
  for (const sample of fixture.cases) {
    const viewport = sample.viewport as [number, number];
    let view: SheetView = null;
    for (const step of sample.steps as { command: SheetCommand; anchor?: [number, number] }[]) view = sheetCommand(view, sample.sheet, viewport, step.command, step.anchor);
    const camera = sheetCamera(view, sample.sheet, viewport), placement = sheetPlacement(view, sample.sheet, viewport);
    const [x, y, zoom] = sample.expected.camera as [number, number, number];
    const matrix = new Matrix3().makeTranslation(viewport[0] / 2, viewport[1] / 2).multiply(new Matrix3().makeScale(zoom, zoom)).multiply(new Matrix3().makeTranslation(-x, -y));
    const near = new Vector2(0, 0).applyMatrix3(matrix), far = new Vector2(sample.sheet.width, sample.sheet.height).applyMatrix3(matrix);
    for (const [actual, expected, oracle] of [[camera.x, x, x], [camera.y, y, y], [camera.zoom, zoom, zoom]]) expect(Math.abs(actual! - expected!) + Math.abs(actual! - oracle!), sample.id).toBeLessThan(fixture.tolerance);
    [placement.x, placement.y, placement.width, placement.height].forEach((value, axis) => {
      expect(Math.abs(value - sample.expected.placement[axis]!), `${sample.id}:${axis}`).toBeLessThan(fixture.tolerance);
      expect(Math.abs(value - [near.x, near.y, far.x - near.x, far.y - near.y][axis]!), `${sample.id}:${axis}:three`).toBeLessThan(fixture.tolerance);
    });
    expect(sheetPercent(view, sample.sheet, viewport), sample.id).toBe(sample.expected.percent);
  }
  for (const [key, command] of fixture.keys) expect(sheetKeyCommand(key as string)).toEqual(command);
  for (const [background, painted, color] of fixture.colors) expect(opaqueSheetColor((background as string | null) ?? undefined, painted as boolean)).toBe(color);
  for (const [raster, shot, span, density, coarse] of fixture.raster) expect(rasterTooCoarse(raster as number, shot as number, span as number, density as number)).toBe(coarse);
});

it("zooms, pans and refits the live preview by wheel, drag, keys and buttons in each language", async () => {
  const size = [["clientWidth", 432], ["clientHeight", 332]] as const;
  for (const [name, value] of size) Object.defineProperty(HTMLElement.prototype, name, { configurable: true, get: () => value });
  const restore = configureHostPorts({ iconRender: { render: async () => ({ dataUrl: "data:image/svg+xml,%3Csvg/%3E" }) } });
  const scene = (width: number, height: number, zoom: number, background?: string) => {
    const request = { assetUrl: "mesh://status", camera: { position: [0, -5, 0], target: [0, 0, 0], zoom }, width, height, format: "svg", background };
    return <IconRenderHost node={{ type: "componentScene", surfaceId: "sheet-test", controllerId: "sheet-test", componentKind: "icon-render", iconRender: { requestJson: JSON.stringify(request) } }} onAction={() => {}} />;
  };
  try {
    for (const { locale, labels } of fixture.locales) {
      await uiI18n.changeLanguage(locale as "de" | "en");
      const view = render(scene(800, 400, 1));
      const surface = view.getByRole("group", { name: labels.view });
      const frame = () => view.container.querySelector<HTMLElement>("[data-icon-shot-frame]")!;
      const box = () => [frame().style.left, frame().style.top, frame().style.width, frame().style.height].map((value) => Math.round(Number.parseFloat(value) * 1000) / 1000);
      const percent = () => view.container.querySelector("output")!.textContent;
      await waitFor(() => expect(view.container.querySelector("img")).not.toBeNull());
      expect(box()).toEqual([16, 66, 400, 200]);
      expect(percent()).toBe("50 %");
      expect(surface.getAttribute("tabindex")).toBe("0");
      expect(view.container.querySelector("[data-drawing-transparent]")?.textContent).toBe(labels.transparent);
      fireEvent.wheel(surface, { deltaY: -200, clientX: 16, clientY: 66 });
      expect(box()).toEqual([16, 66, 800, 400]);
      fireEvent.pointerDown(surface, { pointerId: 1, button: 0, clientX: 100, clientY: 100 });
      fireEvent.pointerMove(surface, { pointerId: 1, clientX: 110, clientY: 90 });
      fireEvent.pointerUp(surface, { pointerId: 1 });
      expect(box()).toEqual([26, 56, 800, 400]);
      view.rerender(scene(800, 400, 2));
      expect(box()).toEqual([26, 56, 800, 400]);
      fireEvent.doubleClick(surface);
      expect(box()).toEqual([16, 66, 400, 200]);
      fireEvent.pointerDown(surface, { pointerId: 1, button: 0, clientX: 100, clientY: 100 });
      fireEvent.pointerDown(surface, { pointerId: 2, button: 0, clientX: 200, clientY: 100 });
      fireEvent.pointerMove(surface, { pointerId: 2, clientX: 300, clientY: 100 });
      fireEvent.pointerUp(surface, { pointerId: 2 });
      fireEvent.pointerUp(surface, { pointerId: 1 });
      expect(box()[2]).toBe(800);
      fireEvent.keyDown(surface, { key: "0" });
      fireEvent.keyDown(surface, { key: "+" });
      expect(percent()).toBe("63 %");
      fireEvent.keyDown(surface, { key: "-" });
      fireEvent.keyDown(surface, { key: "ArrowRight" });
      expect(box()).toEqual([-32, 66, 400, 200]);
      fireEvent.click(view.getByRole("button", { name: labels.actual }));
      expect(percent()).toBe("100 %");
      fireEvent.click(view.getByRole("button", { name: labels.zoomOut }));
      expect(percent()).toBe("80 %");
      fireEvent.click(view.getByRole("button", { name: labels.zoomIn }));
      expect(percent()).toBe("100 %");
      fireEvent.click(view.getByRole("button", { name: labels.fit }));
      expect(percent()).toBe("50 %");
      const checkerboard = view.getByRole("button", { name: labels.checkerboard });
      fireEvent.click(checkerboard);
      expect(checkerboard.getAttribute("aria-pressed")).toBe("true");
      fireEvent.click(view.getByRole("button", { name: labels.actual }));
      view.rerender(scene(400, 400, 2, "#102030"));
      await waitFor(() => expect(box()).toEqual([66, 16, 300, 300]));
      expect(frame().style.background).toMatch(/#102030|rgb\(16, 32, 48\)/);
      expect(view.container.querySelector("[data-drawing-transparent]")).toBeNull();
      cleanup();
    }
  } finally {
    restore();
    for (const [name] of size) delete (HTMLElement.prototype as unknown as Record<string, unknown>)[name];
  }
});

it("re-renders a large raster shot at full size only once the screen outgrows the fast preview", async () => {
  await uiI18n.changeLanguage("en");
  Object.defineProperty(HTMLElement.prototype, "clientWidth", { configurable: true, get: () => 432 });
  Object.defineProperty(HTMLElement.prototype, "clientHeight", { configurable: true, get: () => 332 });
  const options: unknown[] = [];
  const restore = configureHostPorts({ iconRender: { render: async (...args) => {
    options.push(args[3]);
    return { dataUrl: args[3] ? "data:image/png;base64,cHJldmlldw==" : "data:image/png;base64,ZnVsbA==" };
  } } });
  try {
    const request = { assetUrl: "mesh://status", camera: { position: [0, -5, 0], target: [0, 0, 0], zoom: 1 }, width: 4096, height: 2048, format: "png" };
    const view = render(<IconRenderHost node={{ type: "componentScene", surfaceId: "sharp-test", controllerId: "sharp-test", componentKind: "icon-render", iconRender: { requestJson: JSON.stringify(request) } }} onAction={() => {}} />);
    await waitFor(() => expect(view.container.querySelector("img")).not.toBeNull());
    const image = view.container.querySelector("img")!;
    Object.defineProperty(image, "naturalWidth", { configurable: true, value: 2048 });
    image.dispatchEvent(new Event("load"));
    await new Promise((resolve) => setTimeout(resolve, 250));
    expect(options).toEqual([{ rasterPreview: true }]);
    fireEvent.click(view.getByRole("button", { name: "100 %, actual size" }));
    await waitFor(() => expect(view.container.querySelector("img")?.getAttribute("src")).toBe("data:image/png;base64,ZnVsbA=="));
    expect(options).toEqual([{ rasterPreview: true }, undefined]);
  } finally {
    cleanup();
    restore();
    delete (HTMLElement.prototype as unknown as Record<string, unknown>).clientWidth;
    delete (HTMLElement.prototype as unknown as Record<string, unknown>).clientHeight;
  }
});


it("restores the sheet when an active pointer is cancelled or Escape is pressed", async () => {
  await uiI18n.changeLanguage("en");
  Object.defineProperty(HTMLElement.prototype, "clientWidth", { configurable: true, get: () => 432 });
  Object.defineProperty(HTMLElement.prototype, "clientHeight", { configurable: true, get: () => 332 });
  let frame: SheetFrame | undefined;
  try {
    const view = render(<DrawingSheetView sheet={{ width: 800, height: 400 }} sheetKey="cancel" color="#fff">{value => { frame = value; return null; }}</DrawingSheetView>);
    const surface = view.getByRole("group", { name: "Drawing preview" });
    const initial = frame!.placement!.left;
    fireEvent.pointerDown(surface, { pointerId: 1, button: 0, clientX: 100, clientY: 100 });
    fireEvent.pointerMove(surface, { pointerId: 1, clientX: 120, clientY: 100 });
    expect(frame!.placement!.left).toBe(initial + 20);
    fireEvent.pointerCancel(surface, { pointerId: 1 });
    expect(frame!.placement!.left).toBe(initial);
    fireEvent.pointerDown(surface, { pointerId: 2, button: 0, clientX: 100, clientY: 100 });
    fireEvent.pointerMove(surface, { pointerId: 2, clientX: 120, clientY: 100 });
    fireEvent.keyDown(surface, { key: "Escape" });
    expect(frame!.placement!.left).toBe(initial);
    fireEvent.pointerDown(surface, { pointerId: 3, button: 0, clientX: 100, clientY: 100 });
    fireEvent.pointerMove(surface, { pointerId: 3, clientX: 120, clientY: 100 });
    fireEvent.pointerCancel(surface, { pointerId: 99 });
    expect(frame!.placement!.left).toBe(initial + 20);
    fireEvent.pointerUp(surface, { pointerId: 3 });
    act(() => { surface.dispatchEvent(new PointerEvent("lostpointercapture", { bubbles: true, pointerId: 3 })); });
    expect(frame!.placement!.left).toBe(initial + 20);
    fireEvent.pointerDown(surface, { pointerId: 4, button: 0, clientX: 100, clientY: 100 });
    fireEvent.pointerMove(surface, { pointerId: 4, clientX: 130, clientY: 100 });
    act(() => { surface.dispatchEvent(new PointerEvent("lostpointercapture", { bubbles: true, pointerId: 4 })); });
    expect(frame!.placement!.left).toBe(initial + 20);
    const beforePinch = frame!.placement!;
    fireEvent.pointerDown(surface, { pointerId: 5, button: 0, pointerType: "touch", clientX: 100, clientY: 100 });
    fireEvent.pointerDown(surface, { pointerId: 6, button: 0, pointerType: "touch", clientX: 200, clientY: 100 });
    fireEvent.pointerMove(surface, { pointerId: 6, pointerType: "touch", clientX: 250, clientY: 100 });
    expect(frame!.placement!.width).toBeGreaterThan(beforePinch.width);
    fireEvent.pointerCancel(surface, { pointerId: 6, pointerType: "touch" });
    expect(frame!.placement).toEqual(beforePinch);
    fireEvent.pointerMove(surface, { pointerId: 5, pointerType: "touch", clientX: 150, clientY: 100 });
    expect(frame!.placement).toEqual(beforePinch);
  } finally {
    cleanup();
    delete (HTMLElement.prototype as unknown as Record<string, unknown>).clientWidth;
    delete (HTMLElement.prototype as unknown as Record<string, unknown>).clientHeight;
  }
});
