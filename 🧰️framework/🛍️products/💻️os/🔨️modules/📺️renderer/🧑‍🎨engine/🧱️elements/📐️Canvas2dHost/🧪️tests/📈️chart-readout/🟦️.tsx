/** 📈️ The chart readout finds the nearest point of the shared fixture, walks it by keyboard and is a slider to a role query. */
import { act, cleanup, fireEvent, render, screen } from "@semio-tech/ui-react/test";
import Ajv from "ajv";
import viewportCases from "./viewport.json" with { type: "json" };
import cameraFollow from "./camera-follow.json" with { type: "json" };
import inputFollow from "./input-follow.json" with { type: "json" };
import metadataAdmission from "./metadata-admission.json" with { type: "json" };
import { observedCameraRefV1 } from "../../📷️camera-math/🟦️.ts";
import { leastIndex } from "d3-array";
import { createElement } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import fixture from "../../../../../../🔌️plugin/🪟️window-kits/📈️chart/🎯️readout/🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };
import { CanvasChartReadoutV1 } from "../../📈️chart-readout/🟦️.tsx";
import { chartNearestV1, chartReadoutV1, chartSentenceV1, chartStepV1, type ChartCursorV1 } from "../../📈️chart-readout/🧮️nearest/🟦️.ts";

const chartOf = (name: string) => chartReadoutV1(fixture.charts.find((chart) => chart.case === name)!.records)!;

describe("chart readout", () => {
  afterEach(cleanup);

  it.each(fixture.pointer)("$chart at $at", ({ chart, at, cursor, sentence }) => {
    const shown = chartOf(chart);
    const found = chartNearestV1(shown, at[0]!, at[1]!);
    expect(found).toEqual(cursor);
    if (found) expect(chartSentenceV1(shown, found)).toBe(sentence);
  });

  it.each(metadataAdmission)("admits chart metadata: $name", ({records, label, series}) => {
    const shown = chartReadoutV1(records);
    expect(shown?.label ?? null).toBe(label);
    expect(shown?.series.map(row => row.name) ?? []).toEqual(series);
  });

  it("agrees with d3-array along x", () => {
    for (const { chart, at, cursor } of fixture.pointer) {
      if (!cursor) continue;
      const points = chartOf(chart).series[cursor.series]!.points;
      expect(leastIndex(points, (point) => Math.abs(point[0] - at[0]!))).toBe(cursor.point);
    }
  });

  it.each(fixture.keyboard)("$chart walks $keys", ({ chart, keys, cursors }) => {
    let held: ChartCursorV1 | null = null;
    const seen = keys.map((key) => {
      const step = chartStepV1(chartOf(chart), held, key.replace("Shift+", ""), key.startsWith("Shift+"));
      if (step) held = step.cursor;
      return step ? step.cursor : "ignored";
    });
    expect(seen).toEqual(cursors);
  });

  it("dismisses a hover when new chart records replace the plot", () => {
    const surface = document.createElement("div");
    surface.getBoundingClientRect = () => ({ left: 0, top: 0, width: 640, height: 320, right: 640, bottom: 320, x: 0, y: 0, toJSON: () => ({}) });
    const props = { camera: observedCameraRefV1({ x: 320, y: 160, zoom: 1 }), surface: { current: surface }, viewportWidth: 640, viewportHeight: 320 };
    const { rerender } = render(createElement(CanvasChartReadoutV1, { ...props, layersJson: JSON.stringify(fixture.charts[0]!.records) }));
    fireEvent.pointerMove(surface, { clientX: 160, clientY: 250, buttons: 0 });
    expect(document.querySelector("[data-chart-readout-tip]")?.textContent).toBe(fixture.pointer[0]!.sentence);
    rerender(createElement(CanvasChartReadoutV1, { ...props, layersJson: JSON.stringify(fixture.charts[1]!.records) }));
    expect(document.querySelector("[data-chart-readout-tip]")).toBeNull();
  });

  it("keeps pointer, touch and keyboard on the same accessible reading", () => {
    const surface = document.createElement("div");
    surface.getBoundingClientRect = () => ({ left: 0, top: 0, width: 640, height: 320, right: 640, bottom: 320, x: 0, y: 0, toJSON: () => ({}) });
    const touchTap: { current: ((x: number, y: number) => void) | null } = { current: null };
    render(createElement(CanvasChartReadoutV1, { layersJson: JSON.stringify(fixture.charts[0]!.records), camera: observedCameraRefV1({ x: 320, y: 160, zoom: 1 }), surface: { current: surface }, touchTap, viewportWidth: 640, viewportHeight: 320 }));
    const slider = screen.getByRole("slider"), chart = chartOf("monthly-columns-de");
    for (const step of inputFollow) {
      const [x, y] = step.pointer === undefined ? [] : fixture.pointer[step.pointer]!.at;
      if (step.event === "focus") fireEvent.focus(slider);
      if (step.event === "key") fireEvent.keyDown(slider, { key: step.key });
      if (step.event === "hover") fireEvent.pointerMove(surface, { clientX: x, clientY: y, buttons: 0 });
      if (step.event === "leave") fireEvent.pointerLeave(surface);
      if (step.event === "tap") act(() => touchTap.current!(x!, y!));
      const [series, point] = step.expected as [number, number];
      const sentence = chartSentenceV1(chart, { series, point });
      expect(document.querySelector("[data-chart-readout-tip]")?.textContent).toBe(sentence);
      expect(slider.getAttribute("aria-valuetext")).toBe(sentence);
      expect(slider.getAttribute("aria-valuenow")).toBe(String(point + 1));
    }
  });

  it("reads a recognized touch tap and clears it outside the plot or on chart replacement", () => {
    const surface = document.createElement("div");
    surface.getBoundingClientRect = () => ({ left: 40, top: 30, width: 640, height: 320, right: 680, bottom: 350, x: 40, y: 30, toJSON: () => ({}) });
    const touchTap: { current: ((clientX: number, clientY: number) => void) | null } = { current: null };
    const props = { camera: observedCameraRefV1({ x: 320, y: 160, zoom: 1 }), surface: { current: surface }, touchTap, viewportWidth: 640, viewportHeight: 320 };
    const { rerender, unmount } = render(createElement(CanvasChartReadoutV1, { ...props, layersJson: JSON.stringify(fixture.charts[0]!.records) }));
    expect(touchTap.current).toBeTypeOf("function");
    const tap = fixture.pointer[1]!;
    act(() => touchTap.current!(tap.at[0]! + 40, tap.at[1]! + 30));
    expect(document.querySelector("[data-chart-readout-tip]")?.textContent).toBe(tap.sentence);
    expect(screen.getByRole("slider").getAttribute("aria-valuetext")).toBe(tap.sentence);
    const outside = fixture.pointer[3]!;
    act(() => touchTap.current!(outside.at[0]! + 40, outside.at[1]! + 30));
    expect(document.querySelector("[data-chart-readout-tip]")).toBeNull();
    act(() => touchTap.current!(tap.at[0]! + 40, tap.at[1]! + 30));
    expect(document.querySelector("[data-chart-readout-tip]")?.textContent).toBe(tap.sentence);
    rerender(createElement(CanvasChartReadoutV1, { ...props, layersJson: JSON.stringify(fixture.charts[1]!.records) }));
    expect(document.querySelector("[data-chart-readout-tip]")).toBeNull();
    unmount();
    expect(touchTap.current).toBeNull();
  });

  it.each(viewportCases)("keeps the value label inside the $name viewport while the point stays put", (row) => {
    const { width, height, x, y } = row;
    const shape = { type: "object", required: ["name", "width", "height", "x", "y"], additionalProperties: false, properties: { name: { type: "string" }, width: { type: "number", exclusiveMinimum: 0 }, height: { type: "number", exclusiveMinimum: 0 }, x: { type: "number" }, y: { type: "number" } } };
    expect(new Ajv().validate(shape, row)).toBe(true);
    const chart = chartOf("monthly-columns-de"), point = chart.series[0]!.points[0]!;
    render(createElement(CanvasChartReadoutV1, { layersJson: JSON.stringify(fixture.charts[0]!.records), camera: observedCameraRefV1({ x: point[0] + width / 2 - x, y: point[1] + height / 2 - y, zoom: 1 }), surface: { current: null }, viewportWidth: width, viewportHeight: height }));
    const slider = screen.getByRole("slider");
    fireEvent.focus(slider);
    expect(slider.getAttribute("aria-valuetext")).toBe(fixture.pointer[0]!.sentence);
    const tip = document.querySelector<HTMLElement>("[data-chart-readout-tip]")!;
    const label = tip.querySelector<HTMLElement>("span:last-child")!;
    const markerX = Number.parseFloat(tip.style.left), markerY = Number.parseFloat(tip.style.top);
    expect(markerX).toBeCloseTo(x);
    expect(markerY).toBeCloseTo(y);
    expect(label).not.toBeNull();
    const maxWidth = Number.parseFloat(label.style.maxWidth), maxHeight = Number.parseFloat(label.style.maxHeight);
    const labelLeft = markerX + (label.style.left ? Number.parseFloat(label.style.left) : -Number.parseFloat(label.style.right) - maxWidth);
    const labelTop = markerY + (label.style.top ? Number.parseFloat(label.style.top) : -Number.parseFloat(label.style.bottom) - maxHeight);
    expect(maxWidth).toBeGreaterThan(0);
    expect(maxHeight).toBeGreaterThan(0);
    expect(labelLeft).toBeGreaterThanOrEqual(-0.001);
    expect(labelTop).toBeGreaterThanOrEqual(-0.001);
    expect(labelLeft + maxWidth).toBeLessThanOrEqual(width + 0.001);
    expect(labelTop + maxHeight).toBeLessThanOrEqual(height + 0.001);
    const border = Number.parseFloat(label.style.borderWidth), inlinePadding = Number.parseFloat(label.style.paddingInline), blockPadding = Number.parseFloat(label.style.paddingBlock);
    expect(2 * (border + inlinePadding)).toBeLessThanOrEqual(maxWidth + 0.001);
    expect(2 * (border + blockPadding)).toBeLessThanOrEqual(maxHeight + 0.001);
    expect(maxWidth).toBeLessThanOrEqual(256);
    expect(label.style.boxSizing).toBe("border-box");
    expect(label.style.overflowX).toBe("hidden");
    expect(label.style.overflowY).toBe("auto");
    expect(label.style.overflowWrap).toBe("anywhere");
    expect(label.textContent).toBe(fixture.pointer[0]!.sentence);
  });

  it("requeries stationary hover after camera movement while a touch value stays pinned to its sample", () => {
    let nextFrame = 0;
    const pending = new Map<number, FrameRequestCallback>();
    vi.stubGlobal("requestAnimationFrame", (draw: FrameRequestCallback) => { pending.set(++nextFrame, draw); return nextFrame; });
    vi.stubGlobal("cancelAnimationFrame", (id: number) => pending.delete(id));
    const tick = () => act(() => {
      const current = [...pending.values()];
      pending.clear();
      current.forEach(draw => draw(0));
    });
    try {
      const { left, top, width, height } = cameraFollow.viewport;
      const surface = document.createElement("div");
      surface.getBoundingClientRect = () => ({ left, top, width, height, right: left + width, bottom: top + height, x: left, y: top, toJSON: () => ({}) });
      const camera = observedCameraRefV1(cameraFollow.initial);
      const touchTap: { current: ((x: number, y: number) => void) | null } = { current: null };
      const { unmount } = render(createElement(CanvasChartReadoutV1, { layersJson: JSON.stringify(fixture.charts[0]!.records), camera, surface: { current: surface }, touchTap, viewportWidth: width, viewportHeight: height }));
      const tip = () => document.querySelector<HTMLElement>("[data-chart-readout-tip]");
      const chart = chartOf("monthly-columns-de");
      const [x, y] = cameraFollow.pointer as [number, number];
      fireEvent.pointerMove(surface, { clientX: x, clientY: y, buttons: 0 });
      expect(tip()?.textContent).toBe(fixture.pointer[0]!.sentence);
      for (const { camera: view, expected, point, worldX } of cameraFollow.views) {
        expect((x - left - width / 2) / view.zoom + view.x).toBe(worldX);
        if (point !== null) expect(leastIndex(chart.series[0]!.points, sample => Math.abs(sample[0] - worldX))).toBe(point);
        else expect(worldX).toBeLessThan(chart.plot[0] - 12);
        camera.current = { ...view, x: view.x + 1 };
        camera.current = view;
        expect(pending.size).toBe(1);
        tick();
        expect(tip()?.textContent ?? null).toBe(expected);
      }
      fireEvent.pointerLeave(surface);
      expect(tip()).toBeNull();
      camera.current = cameraFollow.views[0]!.camera;
      tick();
      expect(tip()).toBeNull();

      camera.current = cameraFollow.initial;
      tick();
      const [pinX, pinY] = cameraFollow.pin.pointer as [number, number];
      act(() => touchTap.current!(pinX, pinY));
      expect(tip()?.textContent).toBe(cameraFollow.pin.expected);
      camera.current = cameraFollow.views[0]!.camera;
      tick();
      expect(tip()?.textContent).toBe(cameraFollow.pin.expected);
      expect(Number.parseFloat(tip()!.style.left)).toBeCloseTo(cameraFollow.pin.markerX);
      expect(screen.getByRole("slider").getAttribute("aria-valuetext")).toBe(cameraFollow.pin.expected);
      camera.current = cameraFollow.initial;
      unmount();
      expect(pending.size).toBe(0);
    } finally { vi.unstubAllGlobals(); }
  });

  it("is a slider that speaks the point under the keyboard", () => {
    const records = fixture.charts[0]!.records;
    const shown = chartReadoutV1(records)!;
    render(createElement(CanvasChartReadoutV1, { layersJson: JSON.stringify(records), camera: observedCameraRefV1({ x: 320, y: 160, zoom: 1 }), surface: { current: null }, viewportWidth: 640, viewportHeight: 320 }));
    const slider = screen.getByRole("slider", { name: shown.label });
    fireEvent.focus(slider);
    fireEvent.keyDown(slider, { key: "ArrowRight" });
    expect(slider.getAttribute("aria-valuetext")).toBe(chartSentenceV1(shown, { series: 0, point: 1 }));
  });
});
