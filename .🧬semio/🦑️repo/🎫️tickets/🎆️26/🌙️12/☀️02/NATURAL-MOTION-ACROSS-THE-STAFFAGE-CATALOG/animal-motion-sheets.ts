/** 🎞️ Native depiction contact sheets for inspecting a staffage clip in order. */
import { mkdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import sharp from "sharp";

const staffage = resolve(import.meta.dir, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (file: string) => import(pathToFileURL(join(staffage, file)).href);
const { evaluateDrawing } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { depictAsync, textlessDepictionOptions } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const { writeSvg } = await load("🔨️modules/📤️export/🖼️svg/🟦️.ts");
const manifestRows=JSON.parse(readFileSync(join(staffage,"🗂️catalog","🔣️.json"),"utf8"));
const categoryRow=manifestRows.categories.find(c=>c.id==="animals");
const previews=[];
let ix=0;
for(const item of manifestRows.entries.filter(i=>i.category==="animals")){
 const entry=JSON.parse(readFileSync(join(staffage,"🗂️catalog",categoryRow.folder,item.id,"🔣️.json"),"utf8"));
 for(const clipEntry of entry.asset.clips){
 const slug=item.id,clipId=clipEntry.id;
 const styleId=["realistic","aquarell","manga","retro","futuristic","goofy"][ix%6];
 const scale=["50","100","200"][Math.floor(ix/6)%3]==="200" && ["red-squirrel","red-fox"].includes(slug) ? "100" : ["50","100","200"][Math.floor(ix/6)%3],source=undefined,times=undefined;
 const requestedViews="elevation";
 ix++;
if(ix<=Number(process.argv[2]??0))continue;
const views = requestedViews.split(",");
const denominator = Number(scale);
if (![slug, clipId, styleId].every(value => /^[a-z0-9][a-z0-9-]*$/u.test(value ?? ""))) throw Error("Provide an asset, clip and optional style slug");
if (!views.every(view => ["elevation", "front", "plan", "axonometric"].includes(view))) throw Error("Unknown motion sheet view");

const catalog = join(staffage, "🗂️catalog");
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const manifest = read(join(catalog, "🔣️.json"));
const entry = manifest.entries.find(({ id }: { id: string }) => id === slug);
if (!entry) throw Error(`Unknown asset ${slug}`);
const category = manifest.categories.find(({ id }: { id: string }) => id === entry.category).folder;
const folder = join(catalog, category, slug!);
const asset = read(source || join(folder, "🔣️.json")).asset;
const clip = asset.clips.find(({ id }: { id: string }) => id === clipId);
if (!clip) throw Error(`Unknown clip ${clipId}`);
const styling = styleId === "realistic" ? undefined : {
  style: read(join(catalog, "🎭️styles", styleId, "🔣️.json")).style,
  rendition: read(join(folder, "🎭️styles", styleId, "🔣️.json")).rendition,
};
const tileWidth = 210, tileHeight = 170;
const frames = times === undefined
  ? Array.from({ length: 8 }, (_, i) => clip.durationS * i / (clip.loop ? 8 : 7))
  : times.split(",").map(Number);
if (frames.length > 12 || frames.some(time => !Number.isFinite(time) || time < 0)) throw Error("Provide up to twelve nonnegative frame times");
const columns = frames.length;
const layers = [];
for (const [row, view] of views.entries()) {
  const options = textlessDepictionOptions(styleId, "light-solid", denominator, view, "light");
  const scenes = [];
  for (const timeS of frames) {
    const state = evaluateDrawing(asset, { kind: "clip", clip: clipId, timeS }, options.representation, styling);
    scenes.push(await depictAsync(state, options));
  }
  const xmin = Math.min(...scenes.map(scene => -scene.metadata.origin.xMm));
  const ymin = Math.min(...scenes.map(scene => -scene.metadata.origin.yMm));
  const xmax = Math.max(...scenes.map(scene => scene.widthMm - scene.metadata.origin.xMm));
  const ymax = Math.max(...scenes.map(scene => scene.heightMm - scene.metadata.origin.yMm));
  const unionWidth = xmax - xmin, unionHeight = ymax - ymin;
  const pixelsPerMm = Math.min((tileWidth - 16) / unionWidth, (tileHeight - 38) / unionHeight);
  for (const [column, scene] of scenes.entries()) {
    const width = Math.max(1, Math.round(scene.widthMm * pixelsPerMm));
    const height = Math.max(1, Math.round(scene.heightMm * pixelsPerMm));
    const svg = writeSvg(scene).replace(/(<svg\b[^>]*?\b)width="[^"]+" height="[^"]+"/u, `$1width="${width}" height="${height}"`);
    const input = await sharp(Buffer.from(svg), { unlimited: true }).resize(width, height).png().toBuffer();
    const left = column * tileWidth + Math.round((tileWidth - unionWidth * pixelsPerMm) / 2 + (-scene.metadata.origin.xMm - xmin) * pixelsPerMm);
    const top = 40 + row * tileHeight + 20 + Math.round((tileHeight - 38 - unionHeight * pixelsPerMm) / 2 + (-scene.metadata.origin.yMm - ymin) * pixelsPerMm);
    layers.push({ input, left, top });
  }
  console.error(`Rendered ${view}, ${frames.length} samples`);
}

const width = columns * tileWidth, height = views.length * tileHeight + 44;
const labels = views.flatMap((view, row) => frames.map((timeS, column) => `<text x="${column * tileWidth + 8}" y="${56 + row * tileHeight}">${view} · ${timeS.toFixed(3)} s</text>`));
const text = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}"><g fill="#203044" font-size="12" font-family="sans-serif"><text x="8" y="24" font-size="17">${slug} · ${clipId} · ${styleId} · 1:${denominator}</text>${labels.join("")}</g></svg>`;
const generated = join(import.meta.dir, "🗑️generated");
mkdirSync(generated, { recursive: true });
const png=await sharp({create:{width,height,channels:3,background:"#f4f3ef"}}).composite([...layers,{input:Buffer.from(text)}]).png().toBuffer();
previews.push(png);
if(previews.length===6||ix===38){
 const montage=await sharp({create:{width,height:height*previews.length,channels:3,background:"#fff"}}).composite(previews.map((input,i)=>({input,left:0,top:i*height}))).png().toFile(join(generated,"animal-review-"+String(ix).padStart(2,"0")+".png"));
 previews.length=0;
}
 }
}
