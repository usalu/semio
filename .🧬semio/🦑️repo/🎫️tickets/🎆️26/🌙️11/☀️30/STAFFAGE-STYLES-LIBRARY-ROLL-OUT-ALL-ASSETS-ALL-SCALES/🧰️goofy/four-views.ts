/** 🖼️ Render four real catalog views at all four scales into one sheet per asset. */
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import sharp from "sharp";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "../../../../../../../..", "🎓️teaching/🏛️architecture/🧍️staffage");
const load = (name: string) => import(pathToFileURL(join(root, "🔨️modules", name, "🟦️.ts")).href);
const { evaluate } = await load("🧮️evaluation");
const { depict, textlessDepictionOptions, loadAxonometric } = await load("🎨️depiction");
const { writeSvg } = await load("📤️export/🖼️svg");
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const catalog = join(root, "🗂️catalog");
const style = read(join(catalog, "🎭️styles/goofy/🔣️.json")).style;
await loadAxonometric();
for (const item of process.argv.slice(2)) {
  const [category, slug] = item.includes("/") ? item.split("/") : ["👤️humans", item];
  const dir = join(catalog, category, slug);
  const asset = read(join(dir, "🔣️.json")).asset;
  const rendition = read(join(dir, "🎭️styles/goofy/🔣️.json")).rendition;
  const tiles = [];
  for (const [row, denominator] of [50, 100, 200, 500].entries()) {
    if (rendition.representations[String(denominator)]?.status !== "authored") continue;
    const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, {kind:"scale", scale:{denominator}}, { style, rendition });
    for (const [col, view] of ["elevation","front","plan","axonometric"].entries()) {
      const options = textlessDepictionOptions("goofy", "light-solid", denominator, view);
      const scene = depict(state, {...options, marginMm: .5, ...(view === "axonometric" ? {axonometric:{kind:"free",azimuthDeg:-35,elevationDeg:20}} : {})}, {});
      const previewScale = 800 / Math.max(scene.widthMm, scene.heightMm);
      const width = Math.max(1, Math.round(scene.widthMm * previewScale));
      const height = Math.max(1, Math.round(scene.heightMm * previewScale));
      const svg = writeSvg(scene).replace(/(<svg[^>]*?version="1.1") width="[^"]+" height="[^"]+"/, `$1 width="${width}px" height="${height}px"`);
      const input = await sharp(Buffer.from(svg)).resize(200,190,{fit:"contain",background:"white"}).png().toBuffer();
      tiles.push({input, left:col*200, top:row*190});
    }
  }
  await sharp({create:{width:800,height:760,channels:3,background:"white"}}).composite(tiles).png().toFile(join(here,"../🗑️generated/goofy",slug+"-four-views.png"));
}
