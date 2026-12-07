/** 🧪️ Validates the live and the staged framework notices fixture against its schema with Ajv and prints the errors of each. */
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const live = join(import.meta.dir, "../../../../../../..");
const path = "🧰️framework/🔨️modules/🎠️kernel/🧪️tests/🧫️fixtures/🧫️framework-notices/🔣️.json";
const validate = new Ajv({ strict: true, allErrors: true }).compile(JSON.parse(readFileSync(join(live, "🧰️framework/🔨️modules/🎠️kernel/🧬️schema/🔣️framework-notices/🔣️.json"), "utf8")));
for (const [name, root] of [["live", live], ["staged", join(import.meta.dir, "🗑️generated/m/tree")]] as const) {
  const valid = validate(JSON.parse(readFileSync(join(root, path), "utf8")));
  console.log(name, valid, JSON.stringify((validate.errors ?? []).slice(0, 3)));
}
