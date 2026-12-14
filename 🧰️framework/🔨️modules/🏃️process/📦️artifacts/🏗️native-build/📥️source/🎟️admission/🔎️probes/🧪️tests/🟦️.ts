import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {cargoSourceDiscoveryProbeV1,retainCargoSourceDiscoveryProbesV1,type CargoSourceDiscoveryProbeV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

test("Cargo source discovery records exact bytes and refuses contradictory facts",()=>{
 const db=new Database(":memory:"),validator=new Ajv({strict:true}).compile(schema);
 try {
  const oracle=db.query<{refuses:number;kind:string},[string|null,string|null]>(
   "select ?1 is not ?2 as refuses, case when ?1 is null then 'absent' else 'file' end as kind",
  );
  for(const row of fixture.cases){
   const [first,second]=row.contents as [string|null,string|null];
   expect(oracle.get(first,second)).toEqual({refuses:Number(row.refuses),kind:row.kind});
   const probes=new Map<string,CargoSourceDiscoveryProbeV1>(),path="/workspace/src/optional.rs";
   const observations=[first,second].map(value=>cargoSourceDiscoveryProbeV1(path,value===null?null:new TextEncoder().encode(value)));
   expect(observations.every(observation=>validator(observation)),row.id).toBe(true);
   const retain=()=>retainCargoSourceDiscoveryProbesV1(probes,observations);
   if(row.refuses)expect(retain,row.id).toThrow();else retain();
   expect([...probes.values()],row.id).toEqual([observations[0]]);
  }
 } finally {db.close();}
});
