import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {mkdtempSync,mkdirSync,writeFileSync,existsSync,rmSync,utimesSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {retireLocalStaleUnitsV1,retireStaleUnitsV1} from "../🟦️.ts";
import {declareV1,judgeStalenessV1} from "../../../../../../🏗️build/🌐️remote-cache/🏷️retention/🍂️staleness/🟦️.ts";
import {createCasStoreV1} from "../../../../../../🏗️build/🗄️cas/🗃️store/🟦️.ts";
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

test("under a squeeze entries unused for 12 hours go, live ones and those nobody consumes; a younger one and one read meanwhile stay",async()=>{
 const hour=3600000,now=1000*hour,limit=12*hour;
 const place=(root:string,name:string,ageHours:number,live:boolean,record="1.json")=>{const key=sha(name),directory=join(root,"e",key.slice(0,2),key);mkdirSync(directory,{recursive:true});const file=join(directory,record),at=now-ageHours*hour;writeFileSync(file,JSON.stringify({version:1,key,createdMs:at,retention:declareV1({kind:"rust-unit",toolchain:sha("tool"),sources:live?[{path:"source",sha256:sha("text")}]:[],externs:[]}),outputs:[]}));utimesSync(file,at/1000,at/1000);return directory;};
 const run=async(unusedMilliseconds?:number):Promise<string[]>=>{
  const root=mkdtempSync(join(tmpdir(),"semio-squeeze-"));
  try{
   writeFileSync(join(root,"source"),"text");
   const names=[["live 13",13,true],["live 11",11,true],["alone 13",13,false],["alone 11",11,false],["alone 25",25,false]] as const,rows=names.map(([name,age,live])=>[name,place(root,name,age,live)] as const);
   const read=place(root,"live read",13,true);rmSync(join(read,"1.json"));place(root,"live read",0,true,"2.json");
   await retireLocalStaleUnitsV1(root,now,undefined,{workspace:root,mode:"enforce",intervalMilliseconds:0,host:createCasStoreV1({root:join(root,"store")}),...unusedMilliseconds===undefined?{}:{unusedMilliseconds}});
   return [...rows,["live read",read] as const].filter(([,directory])=>existsSync(directory)).map(([name])=>name);
  }finally{rmSync(root,{recursive:true,force:true});}
 };
 const oracle=new Database(":memory:");
 try{
  const expected=(squeezed:boolean)=>(oracle.query("WITH unit(position,name,age,live) AS (VALUES (1,'live 13',13,1),(2,'live 11',11,1),(3,'alone 13',13,0),(4,'alone 11',11,0),(5,'alone 25',25,0),(6,'live read',0,1)) SELECT name FROM unit WHERE age<CASE WHEN ?1 THEN 12 WHEN live THEN 168 ELSE 24 END ORDER BY position").all(Number(squeezed)) as {name:string}[]).map(row=>row.name);
  expect(await run(limit)).toEqual(expected(true));
  expect(await run()).toEqual(expected(false));
  expect(await run(400*hour),"it never lengthens a period").toEqual(expected(false));
 }finally{oracle.close();}
});

test("an entry read between the scan of a squeezed pass and its removal stays",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-squeeze-read-")),hour=3600000,now=1000*hour,at=now-13*hour;
 const write=(name:string,record:string,createdMs:number)=>{const key=sha(name),directory=join(root,"e",key.slice(0,2),key);mkdirSync(directory,{recursive:true});writeFileSync(join(directory,record),JSON.stringify({version:1,key,createdMs,retention:declareV1({kind:"rust-unit",toolchain:sha("tool"),sources:[],externs:[]}),outputs:[]}));return directory;};
 try{
  const directories=["one","two"].map(name=>[name,write(name,"1.json",at)] as const);let read:string|undefined;
  const result=await retireStaleUnitsV1(root,{workspace:root,mode:"enforce",nowMs:now,unreachedGraceMilliseconds:12*hour,onStep:point=>{
   if(point!=="after-directory"||read!==undefined)return;
   read=directories.find(([,directory])=>existsSync(directory))![0];rmSync(join(write(read,"2.json",now),"1.json"));
  }});
  expect(result.removedKeys).toBe(1);expect(directories.filter(([,directory])=>existsSync(directory)).map(([name])=>name)).toEqual([read!]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
