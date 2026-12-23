import { describe, expect, it } from "vitest";
import fixture from "../🧫️fixtures/🌓️forced-colors/🔣️.json" with { type: "json" };
import { canvasForcedRecordV1, type CanvasSystemColorsV1 } from "../../🌓️forced-colors/🟦️.ts";

describe("canvas chrome under forced colours", () => {
  it.each(fixture.cases)("$name", ({ record, expected }) => {
    expect(JSON.parse(JSON.stringify(canvasForcedRecordV1(record, fixture.colors as unknown as CanvasSystemColorsV1)))).toEqual(expected);
  });
});
