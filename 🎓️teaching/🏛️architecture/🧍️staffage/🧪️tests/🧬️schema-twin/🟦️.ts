/** 🧬️ Subject and oracle of the schema twin: the twin states its closed vocabularies, ajv reads the same vocabularies from the normative schema.
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://ajv.js.org/api.html#ajv-getschema-keyref-string-undefined-validatefunction
 */
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { CATEGORIES, LANGUAGES, SCHEMA_VERSION } from "../../📦️packages/🟦️typescript/🟦️.ts";

const schema = JSON.parse(readFileSync(new URL("../../🧬️schema/🔣️.json", import.meta.url), "utf8"));
const ordered = ["humans", "animals", "vegetation", "furniture", "appliances", "objects", "vehicles", "machinery", "components", "houses"];

const compiled = (name: string): any => {
  const ajv = new Ajv({ strict: true });
  ajv.addSchema(schema);
  const found = ajv.getSchema(`${schema.$id}#/$defs/${name}`);
  if (found === undefined) throw new Error(`ajv cannot compile $defs/${name}`);
  return found.schema;
};

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "categories-order": {
      subject: () => ({ projection: { categories: [...CATEGORIES], contractOrder: JSON.stringify([...CATEGORIES]) === JSON.stringify(ordered) } }),
      oracle: () => ({ projection: { categories: compiled("CategoryId").enum, contractOrder: JSON.stringify(compiled("CategoryId").enum) === JSON.stringify(ordered) } }),
    },
    "languages-order": {
      subject: () => ({ projection: { languages: [...LANGUAGES], first: LANGUAGES[0], second: LANGUAGES[1] } }),
      oracle: () => {
        const required: string[] = compiled("Text").required;
        return { projection: { languages: required, first: required[0], second: required[1] } };
      },
    },
    "contract-version": {
      subject: () => ({ projection: { version: SCHEMA_VERSION } }),
      oracle: () => ({ projection: { version: compiled("AssetDocument").properties.version.const } }),
    },
  },
});
