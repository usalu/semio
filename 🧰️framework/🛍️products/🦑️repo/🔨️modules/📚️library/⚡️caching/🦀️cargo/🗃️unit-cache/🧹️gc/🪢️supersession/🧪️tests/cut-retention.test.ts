import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,writeFileSync,rmSync,existsSync,mkdtempSync} from "node:fs";
import {join} from "node:path";
import {tmpdir} from "node:os";
import Ajv from "ajv";
import cacheSchema from "../../../🧬️schema/🔣️.json" with {type:"json"};
import {publishUnitV1} from "../../../💾️store/🟦️.ts";
import {retireStaleUnitsV1} from "../🟦️.ts";
import {declareV1} from "../../../../../../🏗️build/🌐️remote-cache/🏷️retention/🍂️staleness/🟦️.ts";
import {checkoutSnapshotBaseV1,checkoutSnapshotProtocolV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import cases from "./cut-retention.json" with {type:"json"};
const sha=(s:string)=>createHash("sha256").update(s).digest("hex");
test("only valid unexpired source cuts retain their dependency graph within the key budget",async()=>{
 const scratch=process.env.SEMIO_TEST_SCRATCH??tmpdir();mkdirSync(scratch,{recursive:true});const temp=mkdtempSync(join(scratch,"cut-test-")),old=process.env.SEMIO_LAND_CACHE;process.env.SEMIO_LAND_CACHE=temp;
 try{for(const scenario of cases){
  const workspace=join(temp,scenario.name),cache=join(workspace,"cache"),protocol=checkoutSnapshotProtocolV1(),ledger="cut ledger",digest=sha(ledger),root=join(checkoutSnapshotBaseV1(workspace),digest.slice(0,protocol.idCharacters));mkdirSync(root,{recursive:true});mkdirSync(workspace,{recursive:true});writeFileSync(join(workspace,"source"),"changed");writeFileSync(join(root,"source"),"cut");writeFileSync(join(root,protocol.rowsName),ledger);writeFileSync(join(root,protocol.receiptName),JSON.stringify({version:1,origin:workspace,digest:scenario.valid?digest:sha("other"),files:1,links:0,bytes:3}));if("oversized" in scenario&&scenario.oversized)writeFileSync(join(root,protocol.receiptName),"x".repeat(65537));
  for(const name of ["root","dependency","unrelated"]){const key=sha(name),directory=join(cache,"e",key.slice(0,2),key);mkdirSync(directory,{recursive:true});const retention=declareV1({kind:"rust-unit",self:key,toolchain:sha("tool"),sources:name==="root"?[{path:"source",sha256:sha("cut")}]:[],externs:[],units:name==="root"?[sha("dependency")]:[]});writeFileSync(join(directory,"entry.json"),JSON.stringify({key,createdMs:("claimed" in scenario&&scenario.claimed)?1+scenario.age:1,retention,outputs:[],...name==="root"?{cut:{root,digest,publishedMs:1}}:{}}));}
  await retireStaleUnitsV1(cache,{workspace,mode:"enforce",nowMs:1+scenario.age,graceMilliseconds:0,unreachedGraceMilliseconds:0,maximumKeys:scenario.maximumKeys});
  const remaining=["root","dependency","unrelated"].filter(name=>existsSync(join(cache,"e",sha(name).slice(0,2),sha(name)))).sort();expect(remaining).toEqual(scenario.remaining);
 }}finally{if(old===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=old;rmSync(temp,{recursive:true,force:true});}
});

test("publication records the cut and snapshot-relative source",()=>{
 const scratch=process.env.SEMIO_TEST_SCRATCH??tmpdir();mkdirSync(scratch,{recursive:true});const temp=mkdtempSync(join(scratch,"cut-publish-")),old=process.env.SEMIO_CAS_ROOT;process.env.SEMIO_CAS_ROOT=join(temp,"cas");
 try{const cut=join(temp,"snapshot"),source=join(cut,"pkg","lib.rs"),out=join(temp,"out"),dep=join(out,"unit.d"),lib=join(out,"unit.rlib"),key=sha("unit");mkdirSync(join(cut,"pkg"),{recursive:true});mkdirSync(out,{recursive:true});writeFileSync(source,"source");writeFileSync(lib,"object");writeFileSync(dep,lib+": "+source+"\n");
  const entry=publishUnitV1(join(temp,"cache"),{key,crate:"unit",cwd:join(cut,"pkg"),outDir:out,laneRoot:undefined,outputs:[lib,dep],stdout:"",stderr:"",stampDirectory:undefined,cut:{root:cut,digest:sha("cut")},retention:{workspace:cut,externs:[],toolchain:sha("tool")}});
  expect(entry?.cut).toMatchObject({root:cut,digest:sha("cut")});expect(entry?.cut?.publishedMs).toBeGreaterThan(0);expect(entry?.retention?.sources).toEqual([{path:"pkg/lib.rs",sha256:sha("source")}]);const ajv=new Ajv({strict:true});ajv.addSchema(cacheSchema);expect(ajv.getSchema(cacheSchema.$id+"#/definitions/Entry")!(entry)).toBe(true);
 }finally{if(old===undefined)delete process.env.SEMIO_CAS_ROOT;else process.env.SEMIO_CAS_ROOT=old;rmSync(temp,{recursive:true,force:true});}
});

test("only the four most recently published authenticated cuts are retained",async()=>{
 const scratch=process.env.SEMIO_TEST_SCRATCH??tmpdir();mkdirSync(scratch,{recursive:true});const temp=mkdtempSync(join(scratch,"cut-limit-")),old=process.env.SEMIO_LAND_CACHE;process.env.SEMIO_LAND_CACHE=temp;
 try{const workspace=join(temp,"workspace"),cache=join(temp,"cache"),protocol=checkoutSnapshotProtocolV1();mkdirSync(workspace,{recursive:true});
  for(let n=1;n<=5;n++){const ledger="cut "+n,digest=sha(ledger),root=join(checkoutSnapshotBaseV1(workspace),digest.slice(0,protocol.idCharacters)),key=sha(String(n)),directory=join(cache,"e",key.slice(0,2),key);mkdirSync(root,{recursive:true});mkdirSync(directory,{recursive:true});writeFileSync(join(root,protocol.rowsName),ledger);writeFileSync(join(root,protocol.receiptName),JSON.stringify({version:1,origin:workspace,digest,files:0,links:0,bytes:0}));writeFileSync(join(directory,"entry.json"),JSON.stringify({key,createdMs:n,cut:{root,digest,publishedMs:n},retention:declareV1({kind:"rust-unit",self:key,toolchain:sha("tool"),sources:[],externs:[]}),outputs:[]}));}
  await retireStaleUnitsV1(cache,{workspace,mode:"enforce",nowMs:1000,graceMilliseconds:0,unreachedGraceMilliseconds:0,maximumKeys:10});expect([1,2,3,4,5].filter(n=>existsSync(join(cache,"e",sha(String(n)).slice(0,2),sha(String(n)))))).toEqual([2,3,4,5]);
 }finally{if(old===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=old;rmSync(temp,{recursive:true,force:true});}
});
