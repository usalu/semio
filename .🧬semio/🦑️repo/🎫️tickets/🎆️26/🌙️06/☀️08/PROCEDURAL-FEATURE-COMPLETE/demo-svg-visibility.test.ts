import { expect, test } from "bun:test";
import { verifyDemoSvgV1 } from "./verify-demo-svg.mjs";
import fixture from "./demo-svg-visibility.fixture.json";

test("the Demo SVG must paint each expected outline", async () => {
  for (const row of fixture.cases) {
    const width = row.width, height = fixture.height, margin = fixture.margin;
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width + 2 * margin}" height="${height + 2 * margin}" viewBox="0 0 ${width + 2 * margin} ${height + 2 * margin}"><g transform="${row.group}"><path d="M 0 0 L ${width} 0 L ${width} ${height} L 0 ${height} Z" ${row.paint}/></g></svg>`;
    const result = verifyDemoSvgV1({ filename: "drawing.svg", content: new TextEncoder().encode(svg) }, new AbortController().signal, width);
    if (row.valid) await expect(result).resolves.toBeUndefined(); else await expect(result).rejects.toThrow();
  }
});
