/** 📏️ Compares the elevation grid limit of the TypeScript parser with Ajv over the neutral shapes. */
import Ajv from "ajv";
import { expect, test } from "bun:test";
import createSchema from "../../../✏️editor/🎮️commands/🏔️elevation-source/➕️create-grid/🔣️.json" with { type: "json" };
import schema from "../../🗺️imported-map/🏔️elevation/🔣️.json" with { type: "json" };
import { ELEVATION_MAX_SIDE, parseElevationSource } from "../../🗺️imported-map/🏔️elevation/🟦️.ts";
import fixture from "../🧫️fixtures/📏️grid-limit/🔣️.json" with { type: "json" };

const ajv = new Ajv({ strict: false });
const validate = ajv.compile(schema);
const validateCreate = ajv.compile(createSchema);
const source = (widths: readonly number[]) => ({ bounds: fixture.bounds, rowsMillimetres: widths.map((width) => Array<number>(width).fill(125)) });

test("elevation grids are accepted up to the shared side and refused past it", () => {
  expect(ELEVATION_MAX_SIDE).toBe(fixture.maximumSide);
  const [west, south, east, north] = fixture.bounds;
  for (const { columns, rows, accepted } of fixture.shapes) {
    const value = source(Array<number>(rows).fill(columns));
    expect(validate(value)).toBe(accepted);
    expect(validateCreate({ west, south, east, north, columns, rows, height: 0 })).toBe(accepted);
    if (accepted) expect(parseElevationSource(value)).toEqual(value);
    else expect(() => parseElevationSource(value)).toThrow();
  }
});

test("unequal row widths are refused by the parser, the invariant the schema declares", () => {
  expect(schema.properties.rowsMillimetres["x-semio-invariant"].map(({ id }) => id)).toEqual(["equal-width-rows"]);
  for (const widths of fixture.raggedRowWidths) expect(() => parseElevationSource(source(widths))).toThrow();
});
