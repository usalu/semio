import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import Ajv from "ajv/dist/2020";
const base="🧰️framework/🛍️products/💻️os/🔨️modules/🎒️pack/🌉️bridge/🌱️original/";
test("wire projection quote accounts for original intrinsic path",()=>{const law=JSON.parse(readFileSync(base+"🔣️.json","utf8")),source=readFileSync(base+"🦀️.rs","utf8"),db=new Database(":memory:");try{expect(new Ajv({strict:false}).validate(law,law)).toBe(true);const oracle=db.query("SELECT 1 AS root, 1+1 AS value, 1+1+1 AS child, 1+1 AS key").get();expect(law.projectionQuotes).toEqual(oracle);expect(source.includes("<DslValue as DslField>::projection_work_bound(&path[1..])")).toBe(true);expect(source.includes("<DslValue as DslField>::projection_key_work_bound(&path[1..],index)")).toBe(true)}finally{db.close()}});
