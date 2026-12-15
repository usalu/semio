import { expect, test } from "bun:test";
import Ajv from "ajv";

const root = new URL("../../../../../../../✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/", import.meta.url);

test("the completion wire admits exactly one typed cache string", async () => {
  const schema = await Bun.file(new URL("🎭️modes/✏️edit/🛠️tools/🪣fill/🧬️completion/🔣️.json", root)).json();
  const fixture = await Bun.file(new URL("🧪️tests/🧫️completion-wire/🔣️.json", root)).json();
  const validate = new Ajv().compile(schema);
  for (const row of fixture.cases) expect({ id: row.id, valid: validate(row.input) }).toEqual({ id: row.id, valid: row.valid });
});
