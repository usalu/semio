import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import {Database} from "bun:sqlite";

test("both derive entries preserve the explicit strict agreement guard",()=>{
 const source=readFileSync(new URL("../../../../../../../🧰️framework/🔨️modules/🌱️value/✨️derive/⚙️expansion/🎯️expand-entries/🦀️.rs",import.meta.url),"utf8");
 for(const name of ["expand_to_value","expand_from_value"]){const start=source.indexOf("pub fn "+name+"("),body=source.slice(start,start+700);expect(start).toBeGreaterThanOrEqual(0);expect(body).toContain("agree_with_serde(&input.attrs, &container)?");expect(body).not.toContain("adopt_serde_strictness");}
 const validate=new Ajv().compile({type:"object",properties:{a:{type:"integer"}},required:["a"],additionalProperties:false}),db=new Database(":memory:");try{for(const value of [{a:1},{a:1,extra:2},{}]){const oracle=db.query("select json_type(?,'$.a')='integer' and (select count(*) from json_each(?))=1 as valid").get(JSON.stringify(value),JSON.stringify(value)) as {valid:number|null};expect(validate(value)).toBe(Boolean(oracle.valid));}}finally{db.close();}
});
