import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readRepositoryCacheBudgetV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import policy from "../🔣️policy.json" with {type:"json"};
import fixture from "./🧫️fixtures/budget-reader.json" with {type:"json"};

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
