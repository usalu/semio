import { readFileSync } from "node:fs";
import Ajv from "ajv";

const norm = "✏️s/🔌️plugins/📕️norm";
const read = (path: string) => JSON.parse(readFileSync(path, "utf8"));
const validate = new Ajv({ allErrors: true }).compile(read(`${norm}/⚖️compliance/🧭️spec-trace/🧬️schema/🔣️.json`));
for (const artifact of ["📇️iso16757", "🏭️vdi3805"]) {
  const doc = read(`${norm}/🗿️artifacts/${artifact}/🏅️standards/🔖️1/🪆️subsets/✳️any/🧭️spec-trace/🔣️.json`);
  if (!validate(doc)) throw new Error(JSON.stringify(validate.errors));
  console.log(`${artifact}: schema valid`);
}
