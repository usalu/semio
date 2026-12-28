/** 📈️ The chart readout finds the nearest point of the shared fixture, walks it by keyboard and is a slider to a role query. */
import { cleanup, fireEvent, render, screen } from "@semio-tech/ui-react/test";
import { leastIndex } from "d3-array";
import { createElement } from "react";
import { afterEach, describe, expect, it } from "vitest";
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
    const props = { camera: { current: { x: 320, y: 160, zoom: 1 } }, surface: { current: surface }, viewportWidth: 640, viewportHeight: 320 };
    const { rerender } = render(createElement(CanvasChartReadoutV1, { ...props, layersJson: JSON.stringify(fixture.charts[0]!.records) }));
    fireEvent.pointerMove(surface, { clientX: 160, clientY: 250, buttons: 0 });
    expect(document.querySelector("[data-chart-readout-tip]")?.textContent).toBe(fixture.pointer[0]!.sentence);
    rerender(createElement(CanvasChartReadoutV1, { ...props, layersJson: JSON.stringify(fixture.charts[1]!.records) }));
    expect(document.querySelector("[data-chart-readout-tip]")).toBeNull();
  });

  it("is a slider that speaks the point under the keyboard", () => {
    const records = fixture.charts[0]!.records;
    const shown = chartReadoutV1(records)!;
    render(createElement(CanvasChartReadoutV1, { layersJson: JSON.stringify(records), camera: { current: { x: 320, y: 160, zoom: 1 } }, surface: { current: null }, viewportWidth: 640, viewportHeight: 320 }));
    const slider = screen.getByRole("slider", { name: shown.label });
    fireEvent.focus(slider);
    fireEvent.keyDown(slider, { key: "ArrowRight" });
    expect(slider.getAttribute("aria-valuetext")).toBe(chartSentenceV1(shown, { series: 0, point: 1 }));
  });
});
