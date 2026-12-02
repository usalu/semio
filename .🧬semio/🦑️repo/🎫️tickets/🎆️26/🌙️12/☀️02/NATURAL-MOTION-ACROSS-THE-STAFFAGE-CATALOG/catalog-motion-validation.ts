/** 🧾️ Validates the catalog documents and their native motion and rendition contracts. */
import Ajv from "ajv";
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { validateAsset } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
import { validateRendition } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🎭️styles/🟦️.ts";

const staffage = resolve(import.meta.dir, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const catalog = join(staffage, "🗂️catalog");
const partCount = Number(process.argv[2] ?? "1"), part = Number(process.argv[3] ?? "0");
const selection = new Set(process.argv.slice(4));
if (!Number.isInteger(part) || !Number.isInteger(partCount) || part < 0 || part >= partCount) throw Error("Expected a valid part number");
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const manifest = read(join(catalog, "🔣️.json"));
const main = read(join(staffage, "🧬️schema", "🔣️.json"));
const styleSchema = read(join(staffage, "🧬️schema", "🎭️style", "🔣️.json"));
const ajv = new Ajv({ strict: true, allErrors: true }).addSchema(main).addSchema(styleSchema);
const validAsset = ajv.compile({ $ref: `${main.$id}#/$defs/AssetDocument` });
const validRendition = ajv.compile({ $ref: `${styleSchema.$id}#/$defs/RenditionDocument` });
const folders = new Map<string, string>(manifest.categories.map(({ id, folder }: { id: string; folder: string }) => [id, folder]));
const styleIds = ["aquarell", "futuristic", "goofy", "manga", "retro"];
const styles = styleIds.map(id => read(join(catalog, "🎭️styles", id, "🔣️.json")).style);
const rows = [];
const path = join(import.meta.dir, "🗑️generated", `catalog-motion-validation-${partCount}-${part}${selection.size ? "-selected" : ""}.json`);
for (const [index, { id, category }] of manifest.entries.entries()) {
  if (index % partCount !== part || (selection.size && !selection.has(id))) continue;
  const dir = join(catalog, folders.get(category)!, id);
  const input = read(join(dir, "🔣️.json"));
  const issues = [...(validAsset(input) ? [] : validAsset.errors ?? []), ...validateAsset(input.asset)];
  const renditions = styles.map(style => {
    const doc = read(join(dir, "🎭️styles", style.id, "🔣️.json"));
    return { style: style.id, issues: [...(validRendition(doc) ? [] : validRendition.errors ?? []), ...validateRendition(input.asset, style, doc.rendition)] };
  });
  rows.push({ id, issues, renditions });
  if (issues.length || renditions.some(rendition => rendition.issues.length)) console.log(id, issues, renditions.filter(rendition => rendition.issues.length));
  if (rows.length % 20 === 0) { console.log(part, rows.length); writeFileSync(path, JSON.stringify(rows)); }
}
writeFileSync(path, JSON.stringify(rows));
const failures = rows.filter(row => row.issues.length || row.renditions.some(rendition => rendition.issues.length));
console.log(rows.length, "assets", rows.reduce((sum, row) => sum + row.renditions.length, 0), "renditions", failures.length, "assets with findings");
if (failures.length) process.exitCode = 1;
