import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {resolve,sep} from "node:path";
import {readRepositoryCacheBudgetV1,repositoryCacheControlDirectoryV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import policy from "../🔣️policy.json" with {type:"json"};
import fixture from "./🧫️fixtures/budget-reader.json" with {type:"json"};

test("bootstrap control directory follows the declared machine state and snapshot origin",()=>{
 using database=new Database(":memory:");
 const path=database.query("SELECT ?1 || ?2 || (SELECT group_concat(value, ?2) FROM json_each(?3)) AS path");
 const roots={workspace:resolve("control-workspace"),live:resolve("control-live"),state:resolve("control-state")};
 const state="SEMIO_MACHINE_STATE_DIRECTORY",live="SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT",previous=[process.env[state],process.env[live]];
 try{
  for(const row of fixture.controlDirectories){
   if(row.state)process.env[state]=roots.state;else delete process.env[state];
   if(row.snapshot)process.env[live]=roots.live;else delete process.env[live];
   const expected=path.get(roots[row.base as keyof typeof roots],sep,JSON.stringify(row.segments)) as {path:string};
   expect(repositoryCacheControlDirectoryV1(roots.workspace)).toBe(expected.path);
  }
 }finally{
  for(const [index,name] of [state,live].entries())if(previous[index]===undefined)delete process.env[name];else process.env[name]=previous[index];
 }
});

test("directory declarations agree with the portable ledger vectors",()=>{
 const valid=new Ajv({strict:true}).compile(schema);
 using sqlite=new Database(":memory:");
 const totals=sqlite.query("select sum(json_extract(value,'$.capacityBytes')) bytes from json_each(?1,'$.partitions')");
 for(const row of fixture.cases){
  const value=JSON.parse(JSON.stringify(policy)) as Record<string,unknown>;
  for(const [path,replacement] of row.set){
   const parts=String(path).split("."),field=parts.pop()!;
   const owner=parts.reduce((object,key)=>object[key] as Record<string,unknown>,value);
   owner[field]=replacement;
  }
  if(!row.accepted){
   if(["invalid-host-floor-percent","invalid-budget-meter","invalid-lane-count"].includes(row.id))expect(valid(value),row.id).toBe(false);
   expect(()=>readRepositoryCacheBudgetV1(value),row.id).toThrow();
   continue;
  }
  expect(valid(value),row.id).toBe(true);
  const ledger=readRepositoryCacheBudgetV1(value);
  const oracle=totals.get(JSON.stringify(value)) as {bytes:number};
  expect(ledger.partitionBytes,row.id).toBe(oracle.bytes);
  expect(ledger.headroomBytes,row.id).toBe(ledger.maximumBytes-ledger.maximumControlBytes-oracle.bytes);
  const actual:Record<string,string|number>={maximumBytes:ledger.maximumBytes,maximumControlBytes:ledger.maximumControlBytes,partitionBytes:ledger.partitionBytes,headroomBytes:ledger.headroomBytes};
  for(const [id,part] of Object.entries(ledger.partitions))for(const field of ["directory","capacityBytes","filesystemBytes","maximumLogicalBytes","maximumArtifactBytes"] as const)actual[id+"."+field]=part[field];
  const expected=Object.fromEntries(Object.entries({...fixture.base,...row.expectedChanges}).filter(([field])=>!field.endsWith(".usableBytes")));
  expect(actual,row.id).toEqual(expected);
 }
});
