import { expect, test } from "bun:test";
import { contours } from "d3-contour";
import fixture from "./🧫️fixtures/📌️pinned/🔣️.json";

test("pinned contour crossings of grid edges match d3-contour", () => {
  for (const { name, source, routes } of fixture.cases) {
    if (source.missingSamples !== null || name === "plateau") continue;
    const [west, south, east, north] = source.bounds as [number, number, number, number];
    const height = source.rowsMillimetres.length;
    const width = source.rowsMillimetres[0]!.length;
    const values = [...source.rowsMillimetres].reverse().flat().map(value => value / 1000);
    const levels = [...new Set(routes.map(route => route.elevationMetres))];
    expect(levels.length, name).toBeGreaterThan(2);
    const key = (column: number, row: number) => `${column.toFixed(7)} ${row.toFixed(7)}`;
    const onGrid = (value: number) => Math.abs(value - Math.round(value)) < 1e-7;
    for (const level of levels) {
      const ours = routes.filter(route => route.elevationMetres === level).flatMap(route => route.points as [number, number][])
        .map(([lon, lat]) => [((lon - west) / (east - west)) * (width - 1), ((lat - north) / (south - north)) * (height - 1)] as const)
        .filter(([column, row]) => onGrid(column) || onGrid(row));
      const theirs = contours().size([width, height]).thresholds([level])(values)[0]!.coordinates.flat(2)
        .filter(([x, y]) => x! > 0 && x! < width && y! > 0 && y! < height)
        .map(([x, y]) => [x! - 0.5, y! - 0.5] as const);
      const set = (points: readonly (readonly [number, number])[]) => [...new Set(points.map(([column, row]) => key(column, row)))].sort();
      expect(set(ours), `${name} ${level}`).toEqual(set(theirs));
    }
  }
});
