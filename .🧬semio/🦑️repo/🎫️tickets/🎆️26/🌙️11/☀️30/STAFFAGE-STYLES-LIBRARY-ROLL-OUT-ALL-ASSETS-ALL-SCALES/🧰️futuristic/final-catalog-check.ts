/** 🧾 Verify published Futuristic documents, scale eligibility and human paper pens. */
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";

const root = resolve("🎓️teaching/🏛️architecture/🧍️staffage");
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const main = read(join(root, "🧬️schema/🔣️.json"));
const style = read(join(root, "🧬️schema/🎭️style/🔣️.json"));
const ajv = new Ajv({ strict: false, allErrors: true });
ajv.addSchema(main);
ajv.addSchema({ ...main, $id: undefined }, "/semio.staffage/v2");
ajv.addSchema(style);
const check = ajv.compile({ $ref: style.$id + "#/$defs/RenditionDocument" });
const catalog = join(root, "🗂️catalog");
const manifest = read(join(catalog, "🔣️.json"));
const folders = new Map<string,string>(manifest.categories.map((cat: any) => [cat.id, cat.folder]));
let drawings = 0, volumes = 0, figures = 0;
for (const item of manifest.entries) {
  const folder = join(catalog, folders.get(item.category)!, item.id);
  if (!item.styles.includes("futuristic")) throw Error(item.id + " missing style in manifest");
  const asset = read(join(folder, "🔣️.json")).asset;
  const doc = read(join(folder, "🎭️styles/futuristic/🔣️.json"));
  if (!check(doc)) throw Error(item.id + " " + ajv.errorsText(check.errors));
  const rendition = doc.rendition;
  for (const scale of ["50","100","200","500"]) {
    const drawing = rendition.representations[scale]?.status === "authored";
    const volume = rendition.volumes[scale]?.status === "authored";
    if (drawing !== (asset.representations[scale]?.status === "authored") ||
        volume !== (asset.volumes[scale]?.status === "authored")) throw Error(item.id + " eligibility " + scale);
    drawings += Number(drawing);
    volumes += Number(volume);
  }
  if (item.category !== "humans") continue;
  figures++;
  if (rendition.volumes["500"].outlineMm !== .04) throw Error(item.id + " hull");
  const geo = rendition.representations["500"]?.geometry;
  for (const view of Object.values(geo ?? {}) as any[][]) for (const mark of view) {
    const expected = mark.role === "body" ? .04 : ["detail","glazing"].includes(mark.role) ? .03 : undefined;
    if (expected !== undefined && mark.penMm !== expected) throw Error(item.id + " paper pen " + mark.id);
  }
}
console.log("Futuristic", manifest.entries.length, "valid documents,", drawings, "drawings,", volumes, "volumes,", figures, "human hull/pen audits");
