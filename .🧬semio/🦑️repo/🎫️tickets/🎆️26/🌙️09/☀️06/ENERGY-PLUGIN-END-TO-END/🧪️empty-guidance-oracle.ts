/** 🈳️ Validates every expected state of the empty-guidance fixture against the framework's surface empty state schema with ajv. */
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Ajv2020} from "ajv/dist/2020.js";

const root = resolve(import.meta.dirname, "../../../../../../..");
const json = (path: string) => JSON.parse(readFileSync(resolve(root, path), "utf8"));
const validate = new Ajv2020({strict: true, allErrors: true}).compile(json("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🈳️empty-state/🧬️schema/🔣️.json"));
const {cases} = json("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️model/🈳️empty-state/🧪️tests/🧫️fixtures/🔣️.json");
let checked = 0;
for (const {name, zones, expected} of cases) {
  if (expected === null) continue;
  if (zones !== 0 || !validate(expected)) throw new Error(`${name}: ${JSON.stringify(validate.errors)}`);
  checked += 1;
}
console.log(`${checked} states valid, ${cases.length - checked} cases without a state`);
