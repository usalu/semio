import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import {Database} from "bun:sqlite";

test("case finding catalog renders both paths in each language",()=>{
 const catalog=JSON.parse(readFileSync(new URL("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔠️case-guard/📖️texts/🔣️.json",import.meta.url),"utf8"));
 const validate=new Ajv({strict:false}).compile({type:"object",required:["version","languages","messages"],properties:{version:{const:1},languages:{const:["en","de"]},messages:{type:"object",required:["finding.case-collision"],properties:{"finding.case-collision":{type:"object",required:["en","de"],properties:{en:{type:"string"},de:{type:"string"}}}}}}});
 expect(validate(catalog),JSON.stringify(validate.errors)).toBe(true);
 const db=new Database(":memory:");try{for(const language of catalog.languages){const text=catalog.messages["finding.case-collision"][language];const row=db.query("select replace(replace(?, '{path}', ?), '{twin}', ?) as message").get(text,"d/Foo.ts","d/foo.ts") as {message:string};expect(row.message).toContain("d/Foo.ts");expect(row.message).toContain("d/foo.ts");expect(row.message).not.toContain("{");}expect(catalog.messages["finding.case-collision"].de).toContain("Schreibweise");}finally{db.close();}
});
