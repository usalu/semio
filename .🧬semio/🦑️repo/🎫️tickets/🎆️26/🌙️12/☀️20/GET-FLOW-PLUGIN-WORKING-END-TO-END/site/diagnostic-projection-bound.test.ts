import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import Ajv from "ajv/dist/2020";
const base="🧰️framework/🛍️products/💻️os/🔨️modules/🎒️pack/🌉️bridge/🌱️original/⚠️diagnostics/";
test("diagnostic projection advertises its finite source-independent work bound",()=>{const law=JSON.parse(readFileSync(base+"🔣️.json","utf8")),source=readFileSync(base+"🦀️.rs","utf8"),db=new Database(":memory:");try{expect(new Ajv({strict:false}).validate(law,law)).toBe(true);const oracle=db.query("SELECT 6+json_array_length(?1,?2)+json_array_length(?1,?3)+json_array_length(?1,?4)<=?5 AS fits").get(JSON.stringify(law),"$.scopeKeys","$.expectedKeys","$.spanKeys",law.projectionWork) as {fits:number};expect(oracle.fits).toBe(1);expect(source.includes("const DIAGNOSTIC_PROJECTION_WORK_BOUND:u64=32;")).toBe(true);expect(source.includes("fn projection_work_demand(")).toBe(true);expect(source.includes("fn projection_key_work_demand(")).toBe(true)}finally{db.close()}});
