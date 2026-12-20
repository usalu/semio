/** 🔤️ Canvas text uses the shared drawing fixture and independently parsed CSS font. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import { JSDOM } from "jsdom";
import { drawSceneNode } from "../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🟦️.ts";

const root = "../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🧪️tests/🧫️fixtures/";
const read = (name: string) => JSON.parse(readFileSync(new URL(root + name, import.meta.url), "utf8"));

test("canvas preserves text baseline, family and affine", () => {
  const fixture = read("text-preview.json");
  const validate = new Ajv2020({ strict: false }).compile(read("text-preview.schema.json"));
  expect(validate(fixture)).toBe(true);
  const invalid = structuredClone(fixture);
  invalid.cases[0].family = "Unknown";
  expect(validate(invalid)).toBe(false);
  const style = new JSDOM("<span></span>").window.document.querySelector("span")!.style;
  for (const row of fixture.cases) {
    const calls: unknown[][] = [];
    const ctx = { font: "", save() {}, restore() {}, transform(...values: number[]) { calls.push(["transform", ...values]); }, fillText(...values: unknown[]) { calls.push(["text", ...values]); } };
    drawSceneNode(ctx as unknown as CanvasRenderingContext2D, { x: row.x, y: row.y - row.size, transform: row.transform, text: { content: row.content, fontFamily: row.family, size: row.size }, fill: { kind: "solid", color: [0, 0, 0, 1] } }, new Map());
    expect(calls[0]).toEqual(["transform", ...row.transform]);
    const textCalls = calls.filter(call => call[0] === "text");
    const lines = row.content.split(/\r\n|\r|\n/);
    expect(textCalls.map(call => call[1])).toEqual(lines.filter(Boolean));
    if (row.content === "") {
      expect(ctx.font).toBe("");
      continue;
    }
    style.font = ctx.font;
    expect(style.fontFamily.replaceAll('"', "")).toBe(row.family);
    expect(style.fontSize).toBe(`${row.size}px`);
    expect(textCalls[0]?.slice(2)).toEqual([row.x, row.y]);
  }
});
