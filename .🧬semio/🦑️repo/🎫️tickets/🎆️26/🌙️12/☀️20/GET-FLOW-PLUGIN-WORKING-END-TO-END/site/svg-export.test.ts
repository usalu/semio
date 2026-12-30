import { expect, test } from "bun:test";
import Ajv from "ajv";
import { chromium } from "playwright";
import { inspectEllipseSvgV1 } from "./svg-export.ts";
import fixture from "./svg-export.json";
import schema from "./svg-export.schema.json";

test("the neutral ellipse fixture conforms to its schema", () => {
  expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true);
});

test("browser SVG geometry accepts the known ellipse and rejects misleading or malformed files", async () => {
  const browser = await chromium.launch({ channel: "chrome" });
  try {
    const page = await browser.newPage();
    const svg = (path: string, paint = 'fill="none" stroke="black" stroke-width="1"') => `<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10" viewBox="-10 -5 20 10"><path d="${path}" ${paint}/></svg>`;
    const ellipse = svg("M 0 -5 C 5.522847498 -5 10 -2.761423749 10 0 C 10 2.761423749 5.522847498 5 0 5 C -5.522847498 5 -10 2.761423749 -10 0 C -10 -2.761423749 -5.522847498 -5 0 -5 Z");
    const measured = await inspectEllipseSvgV1(page, ellipse);
    expect(measured.bounds).toEqual([-10, -5, 20, 10]);
    expect(measured.maxDeviation).toBeLessThan(fixture.tolerance);
    expect(measured.darkPixels).toBeGreaterThan(20);
    await expect(inspectEllipseSvgV1(page, ellipse.replace('stroke="black"', 'stroke="none"'))).rejects.toThrow();
    await expect(inspectEllipseSvgV1(page, ellipse.replace('stroke="black"', 'stroke="white"'))).rejects.toThrow();
    await expect(inspectEllipseSvgV1(page, svg("M -10 -5 L 10 -5 L 10 5 L -10 5 Z"))).rejects.toThrow();
    await expect(inspectEllipseSvgV1(page, svg("M 0 -5 C 5.522847498 -5 10 -2.761423749 10 0"))).rejects.toThrow();
    await expect(inspectEllipseSvgV1(page, "<svg><path>")).rejects.toThrow();
  } finally { await browser.close(); }
}, 30000);
