import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import Ajv from "ajv";

const base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🔖️attempt/";
test("owned broker growth uses one declared module and one refusal frame each",()=>{
 const owner=readFileSync(base+"🦀️.rs","utf8"),wire=readFileSync(base+"📡️wire.rs","utf8"),growth=readFileSync(base+"🔌️growth.rs","utf8");
 expect(owner).toMatch(/#\[path\s*=\s*"🔌️growth\.rs"\]\s*pub\(super\) mod growth;/u);
 expect([...wire.matchAll(/const REFUSAL\s*:/gu)]).toHaveLength(1);expect([...wire.matchAll(/const GROWTH_UNAVAILABLE\s*:/gu)]).toHaveLength(1);
 for(const name of ["ParentPort","Pending","Request","Verdict","Read"])expect(growth).toContain(name);
});
test("wire fixture agrees with independent draft-07 and SQLite checks",()=>{
 const rows=JSON.parse(readFileSync(base+"🧪️tests/wire.json","utf8")),schema={type:"object",additionalProperties:false,required:["v","op","attempt","sourceDigest","localInputKey"],properties:{v:{const:1},op:{enum:["growth-attach","growth-detach"]},attempt:{type:"integer",minimum:1,maximum:9007199254740991},sourceDigest:{type:"string",pattern:"^[a-f0-9]{64}$"},localInputKey:{type:"string",pattern:"^[a-f0-9]{64}$"}}},validate=new Ajv({strict:true}).compile(schema),db=new Database(":memory:");
 try{for(const row of rows){expect(Boolean(validate(row.frame)),row.name).toBe(row.accepted);const count=db.query("select count(*) as n from json_each(?1)").get(JSON.stringify(row.frame)) as {n:number};if(row.accepted)expect(count.n).toBe(5);}}finally{db.close();}
});
