import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { SaxesParser } from "saxes";
import refusals from "../../🚫️refusal/🧫️fixtures/🔣️.json";

const read = (name: string): string => readFileSync(new URL(`../🧫️fixtures/${name}`, import.meta.url), "utf8");

const elements = (svg: string): Array<{ name: string; attributes: Record<string, string> }> => {
  const rows: Array<{ name: string; attributes: Record<string, string> }> = [];
  const parser = new SaxesParser();
  parser.on("opentag", tag => rows.push({ name: tag.name, attributes: tag.attributes as Record<string, string> }));
  parser.write(svg).close();
  return rows;
};

const pairs = (dxf: string): Array<[number, string]> => {
  const lines = dxf.trimEnd().split("\n");
  return Array.from({ length: lines.length / 2 }, (_, index) => [Number(lines[2 * index]), lines[2 * index + 1]!]);
};

test("the reviewed SVG states paint in SVG 1.1 syntax only", () => {
  const rows = elements(read("expected.svg"));
  const paints = rows.flatMap(row => [row.attributes.fill, row.attributes.stroke]).filter(value => value !== undefined);
  expect(paints.length).toBeGreaterThan(0);
  for (const value of paints) expect(value).toMatch(/^(none|#[0-9a-f]{6})$/);
  expect(rows.map(row => row.name)).toEqual(["svg", "rect", "g", "path", "path", "path", "text"]);
});

test("the reviewed DXF is the reviewed SVG mirrored about the canvas height", () => {
  const rows = elements(read("expected.svg"));
  const height = Number(rows[0]!.attributes.height);
  const triangle = rows[3]!.attributes.d!.match(/-?\d+(\.\d+)?/g)!.map(Number);
  const dxf = pairs(read("expected.dxf"));
  const first = dxf.findIndex(([code, value]) => code === 0 && value === "VERTEX");
  expect([Number(dxf[first + 1]![1]), Number(dxf[first + 2]![1])]).toEqual([triangle[0]!, height - triangle[1]!]);
  const text = dxf.findIndex(([code, value]) => code === 0 && value === "TEXT");
  expect(Number(dxf[text + 3]![1])).toBe(height - Number(rows[6]!.attributes.y));
  expect(dxf[text + 5]).toEqual([40, rows[6]!.attributes["font-size"]! + ".0"]);
});

test("every drawing refusal is worded in English and German", () => {
  for (const [code, row] of Object.entries(refusals)) {
    expect([code, row.en.length > 0, row.de.length > 0, row.en === row.de]).toEqual([code, true, true, false]);
  }
});
