/** 🖌️ Draws drawings or the axonometric view of a catalog house with the family colours of third-pass table A filled into a scratch copy in memory: `bun colour-preview.ts <slug> <drawing,…|axo> [view]`. Output: `../🗑️generated/depiction/`. */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import sharp from "/Users/ueli/Documents/semio/node_modules/sharp";

const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const { defaultDepictionOptions, depictDrawing, depict, loadAxonometric } = await import(`${S}/🔨️modules/🎨️depiction/🟦️.ts`);
const { evaluate } = await import(`${S}/🔨️modules/🧮️evaluation/🟦️.ts`);
const { writeSvg } = await import(`${S}/🔨️modules/📤️export/🖼️svg/🟦️.ts`);

const TABLE: [string, string, number?][] = [
  ["concrete", "#b9b7b0"], ["render insulated-render cladding", "#efece4"], ["insulation mineral-wool xps", "#e6d28a"], ["partition plaster gypsum drywall masonry plasterboard", "#ebe8e1"], ["screed finish", "#c9b694"],
  ["roof-gravel roofing roof-finish roof-insulation", "#a9a79f"], ["pavers paving", "#c4c0b6"], ["stone", "#d3ccbd"], ["oak furniture joinery fitout door", "#b88a5b"], ["door-leaf", "#f1efe9"], ["larch timber", "#c08a56"],
  ["glass triple-glazing", "#9fc3cc", 0.35], ["safety-glass rail-glass", "#b5d6d8", 0.25], ["frame", "#3a3f43"], ["aluminium coping", "#a7abad"], ["steel", "#8d9296"], ["steel-white", "#f2f2ee"], ["unit unit-steel casing appliance steel-grey", "#6f767b"], ["ceramic", "#f7f7f4"],
  ["net", "#2f3437", 0.9], ["rope", "#c9b98f"], ["water", "#4fa9bf", 0.75], ["lawn", "#7f9f5a"], ["roof-turf", "#4f8a4a"], ["sports-floor", "#4c8f74"], ["court-surface", "#b5563f"], ["line-paint", "#ffffff"], ["gravel", "#bdb5a4"], ["soil", "#8a7560"], ["asphalt", "#55585b"],
  ["steel-turquoise pipe-steel", "#058b8c"], ["magenta-steel", "#bc4077"], ["red-steel", "#9b2423"], ["violet-steel", "#844c82"], ["emerald-steel", "#366735"], ["steel-pure-orange", "#e75b12"],
];
const colours = new Map(TABLE.flatMap(([ids, colour, opacity]) => ids.split(" ").map((id) => [id, { colour, ...(opacity === undefined ? {} : { opacity }) }] as const)));

const [slug, list, view = "light-solid"] = process.argv.slice(2);
const document = JSON.parse(readFileSync(join(S, "🗂️catalog/🏠️houses", slug!, "🔣️.json"), "utf8"));
const asset = document.asset ?? document;
asset.materials = asset.materials.map((m: any) => ({ ...m, ...(process.env.GREY ? {} : colours.get(m.id)) }));
const out = join(import.meta.dir, "../🗑️generated/depiction");
mkdirSync(out, { recursive: true });
const scale = Number(process.env.SCALE ?? 50);
for (const id of list!.split(",")) {
  const { viewpoint: _v, scale: _s, representation: _r, ...options } = defaultDepictionOptions("realistic", view, "en", scale) as any;
  const annotations = { ...options.annotations, legend: false };
  const start = Date.now();
  let scene;
  if (id === "axo") {
    await loadAxonometric();
    const selector = { kind: "scale", scale: { denominator: scale } };
    const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, selector);
    scene = depict(state, { ...options, annotations, viewpoint: "axonometric", scale: { denominator: scale }, representation: selector });
  } else scene = depictDrawing(asset, scale, id, { ...options, annotations });
  if (process.env.DUMP) for (const layer of scene.layers) for (const item of layer.items) if (item.id.includes(process.env.DUMP)) console.log(item.id, JSON.stringify(item.commands ?? item).slice(0, 300), JSON.stringify(item.stroke ?? item.fill));
  const path = join(out, `${slug}.s${scale}.${id}.${view}.png`);
  writeFileSync(path, await sharp(Buffer.from(writeSvg(scene)), { density: 300, limitInputPixels: false }).resize(Number(process.env.WIDTH ?? 2000), Number(process.env.HEIGHT ?? 1400), { fit: "contain", background: "#ffffff" }).flatten({ background: "#ffffff" }).png().toBuffer());
  console.log(path, Date.now() - start, "ms");
}
