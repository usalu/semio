import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import buildPolicy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import {chargedHostMegabytesV1,readHostCapacityPolicyV1,type HostGrantV1} from "../../📏️decision/🟦️.ts";
import schema from "./pin-schema.json" with {type:"json"};
import cases from "./pin-cases.json" with {type:"json"};

test("a held parent funding child capacity stays fully charged",()=>{
 const policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity),now=1000000000,db=new Database(":memory:");
 const base:HostGrantV1={id:"parenttest",operation:"command",jobs:1,cpu:1,reservedMegabytes:4096,observedMegabytes:300,admittedAtMs:now-3600000,priority:"batch",pid:1,startMs:1,bootAtMs:0,retainReservation:true,peakMegabytes:500,observations:100,riseMegabytes:0};
 try {expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);for(const row of cases){
  const grant={...base,...row.pinned?{rebuildBookedAtMs:now-1000000}:{}},charge=chargedHostMegabytesV1(policy,grant,now);
  const oracle=db.query("select case when ?1 then ?2 else ?3 end booked").get(row.pinned?1:0,1,0) as {booked:number};
  expect(charge===base.reservedMegabytes,row.name).toBe(row.full);expect(Boolean(oracle.booked)).toBe(row.full);
 }}finally{db.close();}
});
