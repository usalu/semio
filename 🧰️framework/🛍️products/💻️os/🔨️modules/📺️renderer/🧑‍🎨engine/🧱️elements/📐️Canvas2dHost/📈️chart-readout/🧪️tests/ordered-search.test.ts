import {leastIndex} from "d3-array";
import {expect, it} from "vitest";
import fixture from "./ordered-search.json" with {type: "json"};
import {chartNearestV1, chartReadoutV1, chartStepV1, type ChartPointV1} from "../🧮️nearest/🟦️.ts";

const row = (positions: readonly number[]) => positions.map((x, index): ChartPointV1 => [x, 0, 0, String(index), String(index)]);
const readout = (points: readonly ChartPointV1[], alternate?: readonly ChartPointV1[]) => chartReadoutV1([
  {role: "meta", chartReadout: {plot: [-Number.MAX_VALUE, -50, Number.MAX_VALUE, 50], label: "Load", hint: "Read a value"}},
  {role: "meta", chartSeries: {name: "Heating", points}},
  ...(alternate ? [{role: "meta", chartSeries: {name: "Cooling", points: alternate}}] : []),
])!;

it.each(fixture.layouts)("matches the first D3 minimum for $name", ({positions, targets}) => {
  const points = row(positions);
  const chart = readout(points);
  for (const {x, index} of targets) {
    expect(leastIndex(points, point => Math.abs(point[0] - x))).toBe(index);
    expect(chartNearestV1(chart, x, 0)).toEqual({series: 0, point: index});
    const alternate = readout(row([x]), points);
    expect(chartStepV1(alternate, {series: 0, point: 0}, "ArrowUp", false)?.cursor).toEqual({series: 1, point: index});
  }
});

it("reads bounded coordinates for a full-resolution plotted series", () => {
  let coordinateReads = 0;
  const {samples, target, expected, maximumCoordinateReads} = fixture.dense;
  const points = row(Array.from({length: samples}, (_, i) => i)).map(point => new Proxy(point, {
    get(targetPoint, key, receiver) {
      if (key === "0") coordinateReads++;
      return Reflect.get(targetPoint, key, receiver);
    },
  }));
  expect(leastIndex(points, point => Math.abs(point[0] - target))).toBe(expected);
  const chart = readout(points);
  coordinateReads = 0;
  expect(chartNearestV1(chart, target, 0)).toEqual({series: 0, point: expected});
  expect(coordinateReads).toBeLessThanOrEqual(maximumCoordinateReads);
});
