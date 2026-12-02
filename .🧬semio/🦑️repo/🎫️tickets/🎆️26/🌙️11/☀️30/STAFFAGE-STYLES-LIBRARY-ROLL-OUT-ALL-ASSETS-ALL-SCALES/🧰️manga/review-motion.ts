/** 🎞️ Render one posed and one animated contact sheet per manga figure with the catalog renderer. */
import { readFileSync, mkdirSync } from "node:fs";
import { join, resolve } from "node:path";
import sharp from "sharp";
const library = resolve("🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string) => import(join(library, "🔨️modules", path, "🟦️.ts"));
const { evaluate } = await load("🧮️evaluation");
const { depict, depictResolved, resolveDepiction, textlessDepictionOptions, loadAxonometric } = await load("🎨️depiction");
const { writeSvg } = await load("📤️export/🖼️svg");
await loadAxonometric();
const read = (path: string) => JSON.parse(readFileSync(path, "utf8"));
const catalog = join(library, "🗂️catalog");
const style = read(join(catalog, "🎭️styles/manga/🔣️.json")).style;
const args = process.argv.slice(2);
const scales = args[0] === "--scales";
if (scales) args.shift();
const [out, ...paths] = args;
mkdirSync(out, { recursive: true });
const panels = [];
for (const [i, path] of paths.entries()) {
  const asset = read(join(catalog, path, "🔣️.json")).asset;
  const rendition = read(join(catalog, path, "🎭️styles/manga/🔣️.json")).rendition;
  const pose = asset.poses[1].id;
  const clip = asset.clips[0].id;
  console.log(asset.id, pose, clip, "0.35 s");
  const queries = scales ? [50,100,200,500].map(denominator => ({denominator, query:{kind:"pose",pose:asset.presentation.defaultPose}})) : [{denominator:100,query:{kind:"pose",pose}}, {denominator:100,query:{kind:"clip",clip,timeS:0.35}}];
  for (const [column,{query,denominator}] of queries.entries()) {
    const bodyOnly = !rendition.representations[String(denominator)];
    const poseScale = bodyOnly ? Math.max(...Object.keys(rendition.representations).map(Number)) : denominator;
    const state = evaluate(asset, query, {kind:"scale", scale:{denominator:poseScale}}, {style, rendition});
    for (const [view, name] of ["elevation","axonometric"].entries()) {
      if (name === "elevation" && !rendition.representations[String(denominator)]) continue;
      const options = textlessDepictionOptions("manga","light-solid",denominator,name);
      const frameOptions = {...options, marginMm:1.5, ...(view ? {axonometric:{kind:"free",azimuthDeg:-35,elevationDeg:20}} : {})};
      const scene = bodyOnly ? depictResolved(state,frameOptions,resolveDepiction(asset,textlessDepictionOptions("manga","light-solid",poseScale,name)),{}) : depict(state,frameOptions,{});
      const svg = writeSvg(scene);
      const input = await sharp(Buffer.from(svg), {unlimited:true, density:Math.max(8, Math.min(160, Math.ceil(25.4 * 380 / Math.max(scene.widthMm,scene.heightMm))))}).resize(190,185,{fit:"contain",background:"white"}).flatten({background:"white"}).png().toBuffer();
      panels.push({input, left:column*380+view*190,top:i*185});
    }
  }
}
await sharp({create:{width:scales ? 1520 : 760,height:185*paths.length,channels:3,background:"white"}}).composite(panels).png().toFile(join(out,scales ? "scales.png" : "motion.png"));
