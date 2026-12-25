import { expect, test } from "bun:test";
import { add, multiply } from "mathjs";
import fixture from "./🧫️fixtures/🧭️headers.json";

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
