import sharp from "sharp";
import { readFile } from "node:fs/promises";
const fixture = JSON.parse(await readFile("✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import-job/🧪️tests/🔣️committed-image.json", "utf8"));
for (const row of fixture.cases) {
  if (!row.extent) continue;
  const [width, height] = row.pixels;
  const [pageWidth, pageHeight] = fixture.page;
  const [top, right, bottom, left] = fixture.margins;
  const output = await sharp({ create: { width, height, channels: 3, background: "white" } }).resize({ width: pageWidth - left - right, height: pageHeight - top - bottom, fit: "inside", withoutEnlargement: true }).png().toBuffer({ resolveWithObject: true });
  const actual = [left, top, output.info.width, output.info.height];
  if (JSON.stringify(actual) !== JSON.stringify(row.extent)) throw new Error(JSON.stringify({ expected: row.extent, actual }));
}
console.log("Three Sharp image-fit cases passed");
