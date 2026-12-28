import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import fixture from "./structured-source-vectors.json";
import schema from "./structured-source-vectors.schema.json";
const base="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/📨️emission/🏛️host/🧩️structured/";
const sha=(s:string)=>createHash("sha256").update(s).digest("hex");
test("structured source author identity, retained validation and bounded extent vectors",()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 using db=new Database(":memory:");
 const oracle=db.query("select case when (?1=1 and ?2+1>?3) or ?4+1+?5+?6>?7 then null else ?4+1+?5+?6 end value");
 for(const row of fixture.cases){const got=oracle.get(Number(row.container),row.depth,row.maxDepth,row.items,row.keys,row.octets,row.maxItems) as {value:number|null};expect(got.value).toBe(row.expected)}
 const validator=readFileSync(base+"🦀️.rs","utf8"),source=readFileSync(base+"📥️source/🦀️.rs","utf8"),start=validator.indexOf("fn addressed_structured"),end=validator.indexOf("\n}",start)+2;
 expect(start).toBeGreaterThanOrEqual(0);expect(sha(validator.slice(start,end))).toBe(fixture.addressedSha256);
 expect(validator).toContain("pub struct StructuredInputExtent");
 expect(sha(source)).toBe(fixture.sourceSha256);
});
