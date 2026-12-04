import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {mkdtempSync,mkdirSync,writeFileSync,existsSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {retireStaleUnitsV1} from "../🟦️.ts";
import {declareV1,judgeStalenessV1} from "../../../../../../🏗️build/🌐️remote-cache/🏷️retention/🍂️staleness/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../../🔏️key/🟦️.ts";
import schema from "./unreached.schema.json" with {type:"json"};
import cases from "./unreached.json" with {type:"json"};

const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
test("unreached publication grace is bounded and does not shelter stale content",async()=>{
 expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true);
 const db=new Database(":memory:"),grace=UNIT_CACHE_POLICY_V1.gc.staleness.unreachedGraceMilliseconds;
 expect(grace).toBe(86400000);
 try{for(const row of cases){
  const entry={key:"unit",storedAt:1,refs:[sha("output")],declaration:declareV1({kind:"rust-unit",toolchain:sha("tool"),sources:row.stale?[{path:"source",sha256:sha("before")}]:[],externs:[]})};
  const result=await judgeStalenessV1([entry],{now:1+row.ageMs,graceMilliseconds:100,unreachedGraceMilliseconds:grace,digest:async()=>sha("after")});
  const oracle=db.query("SELECT CASE WHEN ?1 AND ?2>=100 THEN 'stale' WHEN ?2 < CASE WHEN ?1 THEN 100 ELSE ?3 END THEN 'grace' ELSE 'unreached' END AS state").get(Number(row.stale),row.ageMs,grace) as {state:string};
  expect<string|undefined>(result.get("unit")?.state).toBe(row.expected);expect(oracle.state).toBe(row.expected);
 }}finally{db.close();}
});

test("a published unconsumed entry survives transit and retires when aged",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-transit-")),key=sha("unit"),directory=join(root,"e",key.slice(0,2),key),grace=UNIT_CACHE_POLICY_V1.gc.staleness.unreachedGraceMilliseconds;
 try{
  mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"entry.json"),JSON.stringify({version:1,key,createdMs:1000,retention:declareV1({kind:"rust-unit",toolchain:sha("tool"),sources:[],externs:[]}),outputs:[]}));
  const during=await retireStaleUnitsV1(root,{workspace:root,mode:"enforce",nowMs:1000+600000});
  expect(during.removedKeys).toBe(0);expect(existsSync(directory)).toBe(true);
  const after=await retireStaleUnitsV1(root,{workspace:root,mode:"enforce",nowMs:1000+grace});
  expect(after.unreached).toBe(1);expect(after.removedKeys).toBe(1);expect(existsSync(directory)).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});
