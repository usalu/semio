import { expect, test } from "bun:test";
import Ajv from "ajv";
import { resolve } from "node:path";
const path = resolve("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔣️.json");
test("new product attributes use a schema-valid source-owned default", async () => {
 const schema = await Bun.file(path).json();
 const attrs = schema.$defs.SheetAttributes;
 const ajv = new Ajv({ strict: false }); ajv.addSchema(schema);
 const validate = ajv.getSchema(schema.$id + "#/$defs/SheetAttributes")!;
 expect(attrs.default).toEqual({kind:"generic",entries:[]});
 expect(validate(attrs.default)).toBe(true);
 expect(validate(null)).toBe(false);
 expect(schema.$defs.ExtensionBag.properties.fields.default).toEqual({});
 expect(ajv.getSchema(schema.$id + "#/$defs/ExtensionBag")!({fields:{}})).toBe(true);
});
