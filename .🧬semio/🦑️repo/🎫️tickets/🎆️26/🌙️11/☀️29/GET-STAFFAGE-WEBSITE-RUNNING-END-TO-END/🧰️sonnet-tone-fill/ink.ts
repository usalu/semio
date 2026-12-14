/** [DEBUG] Ink coverage of the two librsvg rasters. */
import sharp from "sharp";
const d = process.env.DUMP!;
for (const n of ["screen", "dots"]) {
  const { data } = await sharp(`${d}/${n}.png`).greyscale().raw().toBuffer({ resolveWithObject: true });
  let dark = 0, mean = 0, mid = 0;
  for (const v of data) { mean += v; if (v < 128) dark++; if (v > 20 && v < 235) mid++; }
  console.log(n, "dark", dark, "mean", (mean / data.length).toFixed(3), "mid", mid);
}
