import sharp from "sharp";
import { join } from "node:path";
const dir = process.argv[2];
for (const name of ["house", "components", "metabolism"]) {
  const tiles = [];
  for (const [row, view] of ["plan", "plan-hatched", "elevation", "isometric"].entries()) for (const [column, suffix] of ["-svg.png", ".png"].entries()) tiles.push({ input: await sharp(join(dir, `${name}-${view}${suffix}`)).resize(800, 600).flatten({ background: "#ffffff" }).extend({ top: 2, left: 2, right: 2, bottom: 2, background: "#ff00ff" }).png().toBuffer(), left: column * 804, top: row * 604 });
  await sharp({ create: { width: 1608, height: 2416, channels: 3, background: "#ffffff" } }).composite(tiles).png().toFile(join(dir, `sheet-${name}.png`));
}
