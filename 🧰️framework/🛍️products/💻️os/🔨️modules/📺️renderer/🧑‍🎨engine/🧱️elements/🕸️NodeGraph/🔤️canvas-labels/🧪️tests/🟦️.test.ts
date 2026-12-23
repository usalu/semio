/** 🧪️ The shared glyph cases, and which rows of the shared frame the browser writes. */

import { describe, expect, it } from "vitest";
import fixture from "../../../../../../../../../🔨️modules/🖼️canvas/🧫️fixtures/🔤️glyph-advances/🔣️.json";
import frame from "../../../../../../../../../🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/🗃️model/🧫️fixtures/🏷️node-rows/🔣️.json";
import { canvasLabelWidth, paintCanvasLabels, parseCanvasLabelFrame } from "../🟦️.ts";

describe("canvas labels", () => {
  it("measures every shared case as the engine does", () => {
    for (const { text, px, width } of fixture.cases) expect(canvasLabelWidth(text, px)).toBeCloseTo(width, 6);
  });

  it("writes exactly the engine's text rows, unshortened and where they were placed", () => {
    const written: { text: string; x: number; y: number; align: string }[] = [];
    const context = {
      canvas: {},
      textAlign: "",
      fillText(text: string, x: number, y: number) {
        written.push({ text, x, y, align: this.textAlign });
      },
    };
    const parsed = parseCanvasLabelFrame(JSON.stringify(frame));
    paintCanvasLabels(context as unknown as CanvasRenderingContext2D, parsed, frame.width, frame.height);
    const texts = parsed.labels.filter((row) => !["icon", "badge", "action", "picture"].includes(row.role) && row.text);
    expect(written).toEqual(texts.map((row) => ({ text: row.text, x: row.x + frame.width / 2, y: row.y + frame.height / 2, align: row.align })));
  });

  it("writes only rows that can reach into the view and are not under the minimap", () => {
    const written: string[] = [];
    const context = { canvas: {}, fillText: (text: string) => written.push(text) };
    const row = (text: string, x: number, y: number) => ({ key: text, id: text, role: "title" as const, text, x, y, w: 60, h: 16, px: 12, align: "center" as const, tone: "primary" as const, opacity: 1, level: "normal", ghost: false });
    const labels = [row("inside", 0, 0), row("reaching in", -450, 0), row("right of it", 500, 0), row("below it", 0, 400), row("under the minimap", 350, 250)];
    paintCanvasLabels(context as unknown as CanvasRenderingContext2D, { camera: { x: 0, y: 0, zoom: 1 }, labels }, 800, 600, { x: 600, y: 450, width: 200, height: 150 });
    expect(written).toEqual(["inside", "reaching in"]);
  });
});
