import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
const base="🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/";
test("authored native defaults match the neutral port schema and JSON oracle",()=>{
 const schema=JSON.parse(readFileSync(resolve(base,"🧬️schema/🖼️presentation/🔣️.json"),"utf8")),fixture=JSON.parse(readFileSync(resolve(base,"🧪️tests/🧫️fixtures/🖼️presentation/🔣️.json"),"utf8")),source=readFileSync(resolve(base,"🧬️schema/🖼️presentation/🦀️.rs"),"utf8"),ajv=new Ajv({strict:false,useDefaults:true}),validate=ajv.compile({...schema,$ref:"#/$defs/IoPortSpec"}),db=new Database(":memory:");
 try{for(const row of fixture.ports){const data=structuredClone(row);expect(validate(data)).toBe(true);const oracle=db.query("SELECT coalesce(json_extract(?1, ?4), ?2) AS cardinality, coalesce(json_extract(?1, ?5), ?3) AS visible").get(JSON.stringify(row),fixture.portDefaults.cardinality,Number(fixture.portDefaults.visible),"$.cardinality","$.visible") as {cardinality:string;visible:number};expect(data.cardinality).toBe(oracle.cardinality);expect(data.visible).toBe(Boolean(oracle.visible))}expect(source).toContain("#[value(default_text = \"!\")]");expect(source).toMatch(/const fn default_port_visible\(\) -> bool\s*\{\s*true\s*\}/u)}finally{db.close()}
});
