import { expect, test } from "bun:test";
import { add, multiply } from "mathjs";
import fixture from "./🧫️fixtures/🧭️headers.json";
import placement from "./🧫️fixtures/🗺️placement.json";

test("an independent matrix library derives every header case's sample-centre bounds", () => {
  for (const { name, asciiGrid, bounds, millimetres } of fixture.accepted) {
    const tokens = asciiGrid.trim().split(/\s+/);
    const header = (key: string) => {
      const at = tokens.findIndex((token) => token.toLowerCase() === key);
      return at < 0 ? undefined : Number(tokens[at + 1]);
    };
    const spacing = [header("cellsize") ?? header("dx")!, header("cellsize") ?? header("dy")!];
    const corner = header("xllcorner") !== undefined;
    const origin = corner ? [header("xllcorner")!, header("yllcorner")!] : [header("xllcenter")!, header("yllcenter")!];
    const first = add(origin, multiply(spacing, corner ? 0.5 : 0)) as number[];
    const last = add(first, multiply(spacing, [[header("ncols")! - 1, 0], [0, header("nrows")! - 1]])) as number[];
    expect([...first, ...last], name).toEqual(bounds);
    const samples = tokens.slice(-header("ncols")! * header("nrows")!).map((token) => Number(token) * 1000);
    expect([...millimetres].reverse().flat(), name).toEqual(samples);
  }
});

test("an independent matrix library derives the resampled sides and the placed metre bounds", () => {
  for (const { name, header, grid, bounds } of placement.cases) {
    const tokens = header.trim().split(/\s+/).map((token) => token.toLowerCase());
    const value = (key: string) => (tokens.includes(key) ? Number(tokens[tokens.indexOf(key) + 1]) : undefined);
    const spacing = [value("cellsize") ?? value("dx")!, value("cellsize") ?? value("dy")!];
    const count = [value("ncols")!, value("nrows")!];
    const extent = [spacing[0]! * (count[0]! - 1), spacing[1]! * (count[1]! - 1)];
    const longest = Math.max(...extent);
    expect(Math.max(...count) > 129 ? extent.map((side) => Math.round((128 * side) / longest) + 1) : count, name).toEqual(grid);
    const corner = value("xllcorner") !== undefined;
    const first = add([value(corner ? "xllcorner" : "xllcenter")!, value(corner ? "yllcorner" : "yllcenter")!], multiply(spacing, corner ? 0.5 : 0)) as number[];
    const projected = first[0]! > 180;
    const placed = projected ? (multiply([-extent[0]!, -extent[1]!, extent[0]!, extent[1]!], 1 / 2 / 111320) as number[]) : [...first, ...(add(first, extent) as number[])];
    placed.forEach((degrees, index) => expect(degrees, name).toBeCloseTo(bounds[index]!, 9));
  }
});
