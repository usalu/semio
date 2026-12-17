/** 🧪️ Contract: a shard fits down to the room, the cap, the budget and the commitment and refuses only below its working set; the vectors equal an independent SQL computation.
 * @see ./capacity.json */
import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./capacity.json" with {type:"json"};
import {nativeImageHostFloorBytesV1,nativeImageShardCapBytesV1,nativeImageShardCapacityV1} from "../../🟦️.ts";

type Row={name:string;platform:string;rule:{volumeBytes:number;maximumImageBytes?:number;headroomPercent:number};facts:{needBytes:number;hostFreeBytes:number;budgetRoomBytes?:number;hostRoomBytes?:number};derived:{capBytes:number;floorBytes:number};expected:{capacityBytes:number}|{refused:string}};

test("shard capacity fits down and refuses only below the working set, equal to the vectors and an independent SQL computation",()=>{
 const db=new Database(":memory:"),p=schema.definitions.Protocol.const,none=Number.MAX_SAFE_INTEGER;
 try{
  const query=db.query(`with f as (select ?1 as need, ?2 as cap, ?3 as free, ?4 as floor, ?5 as budget, ?6 as host, ?7 as unit, ?8 as minimum),
   a as (select max(minimum,((need+unit-1)/unit)*unit) as n, (cap/unit)*unit as c, (max(0,free-floor)/unit)*unit as r, (budget/unit)*unit as b, (host/unit)*unit as h from f)
   select case when n>c then 'cap' when r<n then 'host-free' when b<n then 'budget' when h<n then 'commitment' end as refused, min(c,r,b,h) as capacity from a`);
  for(const row of fixture.cases as Row[]){
   const cap=nativeImageShardCapBytesV1(row.platform,row.rule),floor=nativeImageHostFloorBytesV1(row.rule.volumeBytes);
   expect(row.derived,row.name).toEqual({capBytes:cap,floorBytes:floor});
   expect(nativeImageShardCapacityV1(row.platform,row.rule,row.facts),row.name).toEqual(row.expected);
   const oracle=query.get(row.facts.needBytes,row.derived.capBytes,row.facts.hostFreeBytes,row.derived.floorBytes,row.facts.budgetRoomBytes??none,row.facts.hostRoomBytes??none,p.alignBytes,p.minimumImageBytes) as {refused:string|null;capacity:number};
   expect(oracle.refused===null?{capacityBytes:oracle.capacity}:{refused:oracle.refused},row.name).toEqual(row.expected);
  }
  expect(new Set((fixture.cases as Row[]).map(row=>"refused"in row.expected?row.expected.refused:"capacity"))).toEqual(new Set(["capacity","cap","host-free","budget","commitment"]));
 }finally{db.close();}
});
