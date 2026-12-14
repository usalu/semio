import {test, expect} from "bun:test";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";

test("holder observation vectors satisfy the shared schema", () => {
 const base = resolve(import.meta.dir, "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧪️tests/🧫️fixtures");
 const read = (name: string) => JSON.parse(readFileSync(resolve(base, name), "utf8"));
 const validate = new Ajv({strict: false}).compile(read("holder-observation.schema.json"));
 expect(validate(read("holder-observation.json"))).toBe(true);
});
