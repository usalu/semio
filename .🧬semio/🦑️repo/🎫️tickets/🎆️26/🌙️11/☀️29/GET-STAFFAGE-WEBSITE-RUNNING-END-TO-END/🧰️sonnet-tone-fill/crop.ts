/** [DEBUG] Crops 60 x 45 px of the aligned rasters, enlarged 12 times. */
import sharp from "sharp";
const d = process.env.DUMP!;
for (const n of ["a-screen", "a-dots"]) await sharp(`${d}/${n}.png`).extract({ left: 150, top: 120, width: 60, height: 45 }).resize(720, 540, { kernel: "nearest" }).toFile(`${d}/${n}-crop.png`);
