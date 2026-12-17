import { expect, test } from "bun:test";
import Ajv from "ajv";
import snapshot from "../../../🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔣️.json";
import mutation from "../../../🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🛢️open-tank-shell-assessment/🧬️schema/🔣️.json";
import expected from "./allof.json";

test("referenced assessment remains typed and requires an empty section list", () => {
  const ajv = new Ajv({ strict: false, allErrors: true }).addSchema(snapshot);
  const validate = ajv.compile(mutation.properties.assessment);
  const value = { id: "a", tankId: "t", scope: "unconfirmed", heightM: 1, rosterSource: "", sections: [] };
  expect(validate(value)).toBe(true);
  expect(validate({ ...value, scope: "unknown" })).toBe(false);
  expect(validate({ ...value, sections: [{}] })).toBe(false);
  expect(validate.errors?.some(error => error.keyword === "maxItems" && error.params.limit === expected.constraint.maxItems)).toBe(true);
});
