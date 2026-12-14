import {readFileSync} from "node:fs";
import {expect,test} from "bun:test";
import Ajv from "ajv";
import rows from "./test-config-selection-cases-dec13.json" with {type:"json"};
import schema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🖥️test-app-mutations/🎚️config/🧬️mutations/📝️change-test-config/🧬️schema/🔣️.json" with {type:"json"};

test("the test config selection is required and nullable in the schema and both codec declarations",()=>{
 const accepts=new Ajv().compile(schema);
 for(const {value,accept} of rows)expect(accepts(value)).toBe(accept);
 const source=readFileSync(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🖥️test-app-mutations/🎚️config/🧬️mutations/📝️change-test-config/🦀️.rs",import.meta.url),"utf8");
 expect(source).toMatch(/#\[serde\(rename_all = "camelCase", deny_unknown_fields\)\]\s*#\[value\(rename_all = "camelCase", deny_unknown_fields\)\]/u);
 expect(source).toMatch(/#\[serde\(deserialize_with = "required_nullable"\)\]\s*#\[value\(required\)\]\s*pub selected: Option<String>/u);
});
