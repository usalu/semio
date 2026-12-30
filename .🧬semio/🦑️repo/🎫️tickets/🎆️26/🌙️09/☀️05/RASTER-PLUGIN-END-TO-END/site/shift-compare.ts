/** 🔀️ Finds the whole-pixel shift that best explains the second picture as the first: bun shift-compare.ts <before> <after>. */
import sharp from "sharp";

const [before, after] = await Promise.all(process.argv.slice(2).map((path) => sharp(path).ensureAlpha().raw().toBuffer({ resolveWithObject: true })));
const { width, height } = before!.info;
const rows: { dx: number; dy: number; equal: number }[] = [];
for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) {
  let equal = 0, total = 0;
  for (let y = 1; y < height - 1; y++) for (let x = 1; x < width - 1; x++) {
    const a = ((y + dy) * width + x + dx) * 4, b = (y * width + x) * 4;
    total++;
    if (after!.data.compare(before!.data, a, a + 4, b, b + 4) === 0) equal++;
  }
  rows.push({ dx, dy, equal: Math.round((1000 * equal) / total) / 10 });
}
console.log(rows.sort((left, right) => right.equal - left.equal).slice(0, 3).map((row) => `after(x,y) = before(x${row.dx >= 0 ? "+" : ""}${row.dx}, y${row.dy >= 0 ? "+" : ""}${row.dy}): ${row.equal}% identical`).join("\n"));
