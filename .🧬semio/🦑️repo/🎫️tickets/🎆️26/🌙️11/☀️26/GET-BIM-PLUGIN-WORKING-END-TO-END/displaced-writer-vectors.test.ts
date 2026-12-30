import { expect, test } from "bun:test";
import Ajv from "ajv";
import rows from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/📥️staging/🧱️components/🧪️tests/displaced-writer.json";
import schema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/📥️staging/🧱️components/🧪️tests/displaced-writer.schema.json";

test("the neutral writer selection vectors have the independent schema verdict", () => {
 const ajv=new Ajv();expect(ajv.validate(schema,rows)).toBe(true);
 for(const row of rows){
  const select=ajv.compile({type:"object",properties:{issuer:{not:{const:row.id}},artifact:{const:true},committed:{const:false},cancelled:{const:false},handedOff:{const:false}},required:["issuer","artifact","committed","cancelled","handedOff"]});
  expect(select(row),row.name).toBe(row.selected);
 }
});
