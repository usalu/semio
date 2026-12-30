import { readFileSync } from "node:fs";
import { isDeepStrictEqual } from "node:util";
import Ajv2020 from "ajv/dist/2020.js";

const root = "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const schema = JSON.parse(readFileSync(root + "📸️snapshot/🖼️thumbnails/🔣️.json", "utf8"));
const fixture = JSON.parse(readFileSync(root + "🧬️mutations/🖇️bind-thumbnail/🧪️tests/🧫️identity.json", "utf8"));
const validate = new Ajv2020({ strict: false }).compile(schema);
for (const row of fixture.cases) {
  const p = row.proposed, e = row.existing;
  const actual = p.recipe !== "rgba-box-png-v1" || !validate(p) ? "invalid"
    : row.currentSource !== p.sourceContentId ? "stale"
    : !e ? "insert"
    : e.sourceContentId !== p.sourceContentId || e.recipe !== p.recipe ? "invalid"
    : isDeepStrictEqual(e, p) ? "unchanged" : "conflict";
  if (actual !== row.expected) throw new Error(row.id + ": " + actual + " != " + row.expected);
  console.log(row.id + ": " + actual);
}
