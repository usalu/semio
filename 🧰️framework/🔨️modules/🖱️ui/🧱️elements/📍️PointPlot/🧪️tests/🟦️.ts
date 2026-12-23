/** 🧪️ The plot law against the shared fixture; curve shapes against d3-shape. */
import { describe, expect, test } from "bun:test";
import Ajv from "ajv/dist/2020.js";
import { curveLinear, curveMonotoneX, line } from "d3-shape";
import fixture from "./🧫️fixtures/🔣️.json";
import schema from "../🧬️schema/🔣️.json";
import { addPlotPoint, hitPlot, insertPlotPoint, movePlotPoint, parsePointPlotProps, plotKey, plotPointLabel, plotSegments, projectPlot, samplePlot, unprojectPlot, type PlotPoint, type PlotSpec } from "../📐️geometry/🟦️.ts";

const spec = fixture.spec as unknown as PlotSpec;
const stated = fixture.points as unknown as PlotPoint[];
const pair = (value: unknown) => value as PlotPoint;

/** ✍️ The cubic segments d3 draws through `points`; a straight segment as its thirds. */
function d3Segments(points: readonly PlotPoint[], curve: typeof curveLinear): number[][] {
  const segments: number[][] = [];
  let pen = [0, 0];
  const context = {
    moveTo: (x: number, y: number) => void (pen = [x, y]),
    lineTo: (x: number, y: number) => {
      segments.push([pen[0]!, pen[1]!, pen[0]! + (x - pen[0]!) / 3, pen[1]! + (y - pen[1]!) / 3, x - (x - pen[0]!) / 3, y - (y - pen[1]!) / 3, x, y]);
      pen = [x, y];
    },
    bezierCurveTo: (a: number, b: number, c: number, d: number, x: number, y: number) => {
      segments.push([pen[0]!, pen[1]!, a, b, c, d, x, y]);
      pen = [x, y];
    },
    closePath: () => {},
  };
  line<PlotPoint>((point) => point[0], (point) => point[1]).curve(curve).context(context as unknown as CanvasRenderingContext2D)([...points]);
  return segments;
}

const expectSame = (actual: number[][], expected: number[][]) => {
  expect(actual.length).toBe(expected.length);
  actual.forEach((segment, index) => segment.forEach((value, at) => expect(value).toBeCloseTo(expected[index]![at]!, 9)));
};

describe("point plot curve", () => {
  test("straight segments equal d3 curveLinear", () => {
    for (const { points } of fixture.curves) expectSame(plotSegments(points as unknown as PlotPoint[], "linear").map((segment) => segment.flat()), d3Segments(points as unknown as PlotPoint[], curveLinear));
  });

  test("the monotone curve equals d3 curveMonotoneX where the slope laws agree", () => {
    for (const name of ["identity", "collinear"]) {
      const points = fixture.curves.find((curve) => curve.name === name)!.points as unknown as PlotPoint[];
      expectSame(plotSegments(points, "monotone").map((segment) => segment.flat()), d3Segments(points, curveMonotoneX));
    }
  });

  test("elsewhere it passes the same points, stays monotone in every gap like d3 and stays close to it", () => {
    for (const curve of fixture.curves) {
      const points = curve.points as unknown as PlotPoint[];
      const reference = d3Segments(points, curveMonotoneX);
      plotSegments(points, "monotone").forEach(([start, , , end], index) => {
        expect([...start, ...end]).toEqual([...reference[index]!.slice(0, 2), ...reference[index]!.slice(6)]);
        const [x0, y0, , b, , d, x1, y1] = reference[index]!;
        let previous = start[1];
        for (let step = 1; step <= 32; step += 1) {
          const t = step / 32;
          const x = x0! + (x1! - x0!) * t;
          const value = samplePlot(points, "monotone", x);
          const oracle = (1 - t) ** 3 * y0! + 3 * (1 - t) ** 2 * t * b! + 3 * (1 - t) * t * t * d! + t ** 3 * y1!;
          expect((value - previous) * (end[1] - start[1])).toBeGreaterThanOrEqual(-1e-9);
          expect(Math.abs(value - oracle)).toBeLessThan(0.08 * 255);
          previous = value;
        }
      });
    }
  });
});

describe("point plot editing", () => {
  test("projection and hit testing", () => {
    for (const { point, pixel } of fixture.projections) expect(projectPlot(spec, fixture.rect, pair(point))).toEqual(pair(pixel));
    for (const { pixel, point } of fixture.unprojections) expect(unprojectPlot(spec, fixture.rect, pair(pixel))).toEqual(pair(point));
    for (const { pointer, index } of fixture.hits) expect(hitPlot(spec, fixture.rect, stated, pair(pointer))).toBe(index);
  });

  test("moves, inserts, keys, adds and names", () => {
    for (const { index, to, expected } of fixture.moves) expect(movePlotPoint(spec, stated, index, pair(to))).toEqual(expected as unknown as PlotPoint[]);
    for (const { at, selected, expected } of fixture.inserts) {
      const edit = insertPlotPoint(spec, stated, pair(at));
      expect([edit?.points ?? null, edit?.selected ?? null]).toEqual([expected, selected] as never);
    }
    for (const { selected, key, shift, expected, after } of fixture.keys) {
      const edit = plotKey(spec, stated, selected, key, shift);
      expect([edit?.points ?? null, edit?.selected ?? null]).toEqual([expected, after] as never);
    }
    for (const { points, selected, expected, after } of fixture.adds) {
      const edit = addPlotPoint(spec, points as unknown as PlotPoint[], selected);
      expect([edit?.points ?? null, edit?.selected ?? null]).toEqual([expected, after] as never);
    }
    expect(plotPointLabel(fixture.label.template, stated, fixture.label.index)).toBe(fixture.label.expected);
  });
});

describe("point plot props", () => {
  test("the parser accepts exactly what the schema accepts in the fixture, as ajv reads it", () => {
    const validate = new Ajv().compile(schema);
    const { valid, invalid } = fixture.props;
    expect(validate(valid)).toBe(true);
    expect(parsePointPlotProps(valid)).not.toBeNull();
    for (const change of invalid) {
      expect(validate({ ...valid, ...change })).toBe(false);
      expect(parsePointPlotProps({ ...valid, ...change })).toBeNull();
    }
  });
});
