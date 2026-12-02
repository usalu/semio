/** 🧾 Checks published rendition documents against the staffage schema with Ajv. */
import Ajv from "ajv";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const staffage = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const json = (path: string) => JSON.parse(readFileSync(join(staffage, path), "utf8"));
const main = json("🧬️schema/🔣️.json");
const style = json("🧬️schema/🎭️style/🔣️.json");
const ajv = new Ajv({ strict: false, allErrors: true });
ajv.addSchema(main);
ajv.addSchema({ ...main, $id: undefined }, "/semio.staffage/v2");
ajv.addSchema(style);
const check = ajv.compile({ $ref: style.$id + "#/$defs/RenditionDocument" });

type Category = { id: string; folder: string };
type Entry = { id: string; category: string };
const { categories, entries }: { categories: Category[]; entries: Entry[] } = json("🗂️catalog/🔣️.json");
const folders = new Map(categories.map(({ id, folder }) => [id, folder]));
const selected = entries.slice(Number(process.argv[2] ?? 0), Number(process.argv[3] ?? entries.length));
let files = 0;
let invalid = 0;
for (const { id, category } of selected) {
  const folder = folders.get(category);
  if (folder === undefined) throw new Error(`Unknown catalog category ${category} for ${id}`);
  for (const style of ["goofy", "aquarell", "manga", "futuristic", "retro"]) {
    const path = join("🗂️catalog", folder, id, "🎭️styles", style, "🔣️.json");
    if (!existsSync(join(staffage, path))) continue;
    files++;
    if (files % 100 === 0) console.error(`Schema reviewed ${files} rendition files`);
    if (check(json(path))) continue;
    invalid++;
    console.error(`${id}/${style} ${JSON.stringify(check.errors?.slice(0, 4))}`);
  }
}
console.log(`Ajv checked ${files} rendition files across ${selected.length} catalog entries, ${invalid} invalid`);
process.exit(invalid === 0 ? 0 : 1);
