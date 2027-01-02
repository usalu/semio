/** 📖️ Shared validated drawing input. */
import { describe, expect, it } from "vitest";
import fixture from "./🔣️.json";
import { drawingColor, drawingPath, drawingSheet } from "../../📤️export/📖️drawing/🟦️.ts";

describe("drawing export input", () => {
  it("reads the neutral path and colour cases", () => {
    expect(Array.from(drawingPath(fixture.path))).toEqual(fixture.steps);
    for (const sample of fixture.colors) expect(drawingColor(sample.input)).toEqual(sample.rgb);
    for (const path of fixture.rejectedPaths) expect(() => Array.from(drawingPath(path))).toThrow();
    expect(() => drawingColor("rgb(256,0,0)")).toThrow();
  });
  it("requires a single balanced drawing and positive sheet dimensions", () => {
    const svg = '<svg width="20mm" height="30mm" viewBox="-1 2 4 6"><g/></svg>';
    expect(drawingSheet(svg)).toMatchObject({ millimetres: [20, 30], view: [-1, 2, 4, 6] });
    expect(() => drawingSheet(svg.replace("20mm", "0mm"))).toThrow();
    expect(() => drawingSheet(svg.replace("</svg>", "</g></svg>"))).toThrow();
  });
});
