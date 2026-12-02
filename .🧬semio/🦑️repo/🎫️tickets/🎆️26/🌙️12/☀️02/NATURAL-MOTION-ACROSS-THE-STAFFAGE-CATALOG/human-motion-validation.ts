import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import Ajv from "ajv";
import { validateAsset } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
const read = (file: string) => JSON.parse(readFileSync(join(import.meta.dir, file), "utf8"));
const schema = read("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🔣️.json");
const ajv = new Ajv({ strict: true, allErrors: true });
ajv.addSchema(schema);
const conforms = ajv.compile({ $ref: schema.$id + "#/$defs/AssetDocument" });
const assets = ["traveller-with-rolling-suitcase","skateboarder", "volleyball-player", "beach-volleyball-player", "running-child", "pregnant-person", "jogger", "person-stretching", "person-pushing-bicycle", "parent-with-stroller", "worker-carrying-box", "photographer-with-camera", "construction-worker-with-shovel", "dancer", "person-hanging-laundry"];
for (const id of assets.filter(id => !process.argv[2] || process.argv.slice(2).includes(id))) {
  const document = read(join("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans", id, "🔣️.json"));
  const valid = conforms(document);
  const issues = validateAsset(document.asset);
  writeFileSync(join(import.meta.dir, '🗑️generated', id+'-motion-issues.json'), JSON.stringify(issues));
  console.log(id, valid, (conforms.errors ?? []).slice(0, 5), issues.map(issue => [issue.code, issue.path]).slice(0, 10), issues.length);
  if (!valid || issues.length) process.exitCode = 1;
}
