/** 🧪️ libvips renders the shared page fixture at the miniature size and agrees on the probed cells. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "../🧫️fixtures/🔣️.json";

test("librsvg agrees with the page miniature probes", async () => {
  const [width, height] = fixture.page;
  const rects = fixture.frames.map(({ bounds: [x, y, w, h], fill: [r, g, b] }) => `<rect x="${x}" y="${y}" width="${w}" height="${h}" fill="rgb(${r * 255},${g * 255},${b * 255})"/>`).join("");
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 ${width} ${height}"><rect width="${width}" height="${height}" fill="#fff"/>${rects}</svg>`;
  const { data, info } = await sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  expect([info.width, info.height]).toEqual([16, 16]);
  for (const { cell: [column, row], rgba } of fixture.probes) expect([...data.subarray((row! * 16 + column!) * 4, (row! * 16 + column!) * 4 + 4)]).toEqual(rgba);
});
