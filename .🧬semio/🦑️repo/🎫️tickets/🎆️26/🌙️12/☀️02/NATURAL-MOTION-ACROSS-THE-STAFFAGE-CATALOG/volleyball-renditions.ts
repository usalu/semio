import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import Ajv from "ajv";
import { validateRendition } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🎭️styles/🟦️.ts";
const read = (file: string) => JSON.parse(readFileSync(join(import.meta.dir, file), "utf8"));
const schema = read("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🔣️.json");
const ajv = new Ajv({ strict: true, allErrors: true });
ajv.addSchema(schema);
const conforms = ajv.compile(read("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🎭️style/🔣️.json"));
const catalog = "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog";
const requested = process.argv.slice(2);
for (const id of requested.length ? requested : ["volleyball-player", "beach-volleyball-player"]) {
  const folder = join(catalog, "👤️humans", id);
  const { asset } = read(join(folder, "🔣️.json"));
  for (const styleId of readdirSync(join(import.meta.dir, folder, "🎭️styles"))) {
    const { style } = read(join(catalog, "🎭️styles", styleId, "🔣️.json"));
    const document = read(join(folder, "🎭️styles", styleId, "🔣️.json"));
    const issues = validateRendition(asset, style, document.rendition);
    const valid = conforms(document);
    console.log(id, styleId, valid, issues.map(i => [i.code,i.path]));
    if (!valid || issues.length) process.exitCode = 1;
  }
}
