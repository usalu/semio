import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import { resolve } from "node:path";

test("pane wire examples satisfy their authored schema in an independent validator", async () => {
 const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations");
 const schema=JSON.parse(await readFile(resolve(root,"🧊️set-worksheet-pane/🧬️schema/🔣️.json"),"utf8"));
 const address=JSON.parse(await readFile(resolve(root,"🧭️cell-vacancy-address/🔣️.json"),"utf8"));
 const fixture=JSON.parse(await readFile(resolve(root,"🧊️set-worksheet-pane/wire-fixture.json"),"utf8"));
 const ajv=new Ajv({strict:false}); ajv.addSchema(address); ajv.addSchema({$id:"https://json.schemas.assets.semio-tech.com/s/stdio/xml/1.0/base/diff.json",type:"object"});
 const valid=ajv.compile(schema); expect(fixture.valid).toHaveLength(2);
 for(const row of fixture.valid)expect(valid(row)).toBe(true);
 expect(valid({...fixture.valid[0],workbookViewId:-1})).toBe(false);
 expect(valid({...fixture.valid[0],unexpected:true})).toBe(false);
});
