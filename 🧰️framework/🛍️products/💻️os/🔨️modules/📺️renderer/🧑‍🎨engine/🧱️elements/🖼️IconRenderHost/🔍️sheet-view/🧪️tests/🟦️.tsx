// @vitest-environment jsdom
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { uiI18n } from "@semio-tech/ui-react";
import { afterEach, expect, it, vi } from "vitest";
import { getRole } from "dom-accessibility-api";
import localeFixture from "../../🧪️tests/🧫️fixtures/🔍️sheet-view/🔣️.json";
import { DrawingSheetView, type SheetFrame } from "../🟦️.tsx";
import { opaqueSheetColor, rasterTooCoarse } from "../🧮️math/🟦️.ts";
import fixture from "./🔣️.json";

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  delete (HTMLElement.prototype as unknown as Record<string, unknown>).clientWidth;
  delete (HTMLElement.prototype as unknown as Record<string, unknown>).clientHeight;
});

const size = () => {
  Object.defineProperty(HTMLElement.prototype, "clientWidth", { configurable: true, get: () => 432 });
  Object.defineProperty(HTMLElement.prototype, "clientHeight", { configurable: true, get: () => 332 });
};

it("keeps settled preview dimensions during immediate touch movement and updates after settling", async () => {
  await uiI18n.changeLanguage("en");
  size();
  vi.useFakeTimers();
  let frame: SheetFrame | undefined;
  const view = render(<DrawingSheetView sheet={{ width: 800, height: 400 }} sheetKey="touch" color="#fff">{value => { frame = value; return null; }}</DrawingSheetView>);
  act(() => vi.advanceTimersByTime(0));
  const surface = view.getByRole("group", { name: "Drawing preview" });
  expect(frame!.settledWidth).toBe(400);
  fireEvent.pointerDown(surface, { pointerId: 1, pointerType: "touch", button: 0, clientX: 100, clientY: 100 });
  fireEvent.pointerDown(surface, { pointerId: 2, pointerType: "touch", button: 0, clientX: 200, clientY: 100 });
  fireEvent.pointerMove(surface, { pointerId: 2, pointerType: "touch", clientX: 300, clientY: 100 });
  expect(frame!.placement!.width).toBe(800);
  expect(frame!.settledWidth).toBe(400);
  fireEvent.pointerUp(surface, { pointerId: 2, pointerType: "touch" });
  fireEvent.pointerUp(surface, { pointerId: 1, pointerType: "touch" });
  act(() => vi.advanceTimersByTime(150));
  expect(frame!.settledWidth).toBe(800);
});

it("retains the view for the same key and fits a replacement key", async () => {
  await uiI18n.changeLanguage("en");
  size();
  let frame: SheetFrame | undefined;
  const sheet = { width: 800, height: 400 };
  const show = (key: string) => <DrawingSheetView sheet={sheet} sheetKey={key} color="#fff">{value => { frame = value; return null; }}</DrawingSheetView>;
  const view = render(show("one"));
  fireEvent.click(view.getByRole("button", { name: "Zoom in" }));
  expect(frame!.placement!.width).toBe(500);
  view.rerender(show("one"));
  expect(frame!.placement!.width).toBe(500);
  view.rerender(show("two"));
  expect(frame!.placement!.width).toBe(400);
});

it("keeps an overlay cancel button interactive", async () => {
  await uiI18n.changeLanguage("en");
  const cancel = vi.fn();
  const view = render(<DrawingSheetView sheet={{ width: 800, height: 400 }} sheetKey="overlay" color={null} overlay={<button onClick={cancel}>Cancel</button>}>{() => null}</DrawingSheetView>);
  const button = view.getByRole("button", { name: "Cancel" });
  fireEvent.pointerDown(button, { pointerId: 1, button: 0 });
  fireEvent.click(button);
  expect(cancel).toHaveBeenCalledOnce();
});


it("retains the neutral raster sharpness and supported opaque-paper cases", () => {
  for (const row of fixture.coarse) expect(rasterTooCoarse(row.natural, row.shot, row.width, row.dpr)).toBe(row.expected);
  for (const row of fixture.colors.filter(row => !row.color?.includes(" / "))) expect(opaqueSheetColor(row.color ?? undefined, row.enabled)).toBe(row.expected);
});

it("CSS functional alpha must not count as opaque paper", () => {
  for (const row of fixture.colors.filter(row => row.color?.includes(" / "))) expect(opaqueSheetColor(row.color ?? undefined, row.enabled), row.color!).toBe(row.expected);
});


it("agrees with CSSOM opacity for supported functional color fixtures", () => {
  for (const row of fixture.colors) {
    if (!row.enabled || !row.color || !/^(?:rgb|rgba|hsl|hsla)\(/i.test(row.color)) continue;
    const element = document.createElement("span");
    element.style.color = row.color;
    const normalized = element.style.color;
    if (!normalized) continue;
    const match = /^(rgb|rgba)\(([^)]+)\)$/.exec(normalized);
    if (!match) continue;
    const parts = match[2]!.split(",").map(part => part.trim());
    if (parts.length !== (match[1] === "rgba" ? 4 : 3)) continue;
    const alpha = match[1] === "rgba" ? Number(parts[3]) : 1;
    if (!Number.isFinite(alpha)) continue;
    expect(opaqueSheetColor(row.color, true), `${row.color} => ${normalized}`).toBe(alpha === 1 ? row.color : null);
  }
});


it("announces settled zoom changes as a polite atomic status in both supported languages", async () => {
  size();
  for (const { locale, labels } of localeFixture.locales) {
    await uiI18n.changeLanguage(locale as "en" | "de");
    vi.useFakeTimers();
    const view = render(<DrawingSheetView sheet={{ width: 800, height: 400 }} sheetKey={locale} color="#fff">{() => null}</DrawingSheetView>);
    act(() => vi.advanceTimersByTime(0));
    const status = view.container.querySelector("[data-drawing-zoom-status]")!;
    expect(status).not.toBeNull();
    expect(getRole(status)).toBe("status");
    expect(status.getAttribute("aria-live")).toBe("polite");
    expect(status.getAttribute("aria-atomic")).toBe("true");
    expect(status.textContent).toBe("50 %");
    fireEvent.click(view.getByRole("button", { name: labels.zoomIn }));
    expect(view.container.querySelector("output")!.textContent).toBe("63 %");
    expect(status.textContent).toBe("50 %");
    act(() => vi.advanceTimersByTime(150));
    expect(status.textContent).toBe("63 %");
    const surface = view.getByRole("group", { name: labels.view });
    fireEvent.keyDown(surface, { key: "+" });
    act(() => vi.advanceTimersByTime(100));
    fireEvent.keyDown(surface, { key: "+" });
    act(() => vi.advanceTimersByTime(149));
    expect(status.textContent).toBe("63 %");
    act(() => vi.advanceTimersByTime(1));
    expect(status.textContent).toBe("98 %");
    cleanup();
    vi.useRealTimers();
  }
});
