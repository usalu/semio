import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
const root="🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/";
test("diagnostic display uses the current bounded number owner",()=>{
 const provider=readFileSync(root+"🔢️number/🦀️.rs","utf8"),caller=readFileSync(root+"🪧️render/🦀️.rs","utf8"),owner=readFileSync(root+"🦀️.rs","utf8");
 expect(provider).toContain("pub fn render(value:f64)");expect(caller).toContain("DiagnosticNumber::render(value).map_err(|_|ValueError::invariant(\"diagnostic number exceeds its display bound\"))?");expect(caller).not.toContain("DiagnosticNumber::format(value)");expect(owner).toContain("size_of::<Option<(u64,number::DiagnosticNumber)>>()");
});
test("neutral decimal witnesses fit the buffer and round-trip their float bits",()=>{
 const fixture=JSON.parse(readFileSync(root+"🧪️tests/🪧️details/🧫️fixtures/🔣️.json","utf8"));const schema={type:"array",minItems:20,items:{type:"object",required:["bits","text"],properties:{bits:{type:"string",pattern:"^0x[0-9a-f]{16}$"},text:{type:"string",minLength:1,maxLength:328}},additionalProperties:false}};expect(new Ajv({strict:true}).validate(schema,fixture.numbers)).toBe(true);
 const db=new Database(":memory:"),view=new DataView(new ArrayBuffer(8));try{for(const row of fixture.numbers){const n=row.text==="inf"?Infinity:row.text==="-inf"?-Infinity:Number(row.text);if(row.text!=="NaN"){view.setFloat64(0,n,false);expect("0x"+view.getBigUint64(0,false).toString(16).padStart(16,"0"),row.bits).toBe(row.bits);}expect((db.query("select length(?1) <= 328 as ok").get(row.text) as {ok:number}).ok).toBe(1);}}finally{db.close();}
});
