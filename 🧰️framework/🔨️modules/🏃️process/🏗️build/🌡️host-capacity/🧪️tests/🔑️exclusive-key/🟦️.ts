import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import base from "../🧫️fixtures/🔣️.json";
import fixture from "./🔣️.json";

const policy=readHostCapacityPolicyV1({...base.policy,memory:{...base.policy.memory,maximumQuiet:16}}),now=1000000;
const host:HostSampleV1={version:1,atMs:now,platform:"darwin",cores:32,totalMegabytes:65536,availableMegabytes:60000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:1,openFilesMaximum:100000,attachedImages:null};

test("exclusive staging keys constrain only competing work and do not block owner growth",()=>{
 for(const row of fixture.cases as {id:string;grants:{id:string;key?:string;reserved?:number;observed?:number;admitted?:number}[];waiters:{id:string;key?:string;grow?:boolean;priority?:string;holder?:string;elastic?:boolean}[];expected:Partial<Record<string,string[]>>}[]){
  const grants=row.grants.map(item=>({id:item.id,operation:"run",jobs:1,cpu:1,reservedMegabytes:item.reserved??256,admittedAtMs:item.admitted??0,observedMegabytes:item.observed??256,priority:"interactive",pid:1,bootAtMs:1,...item.key?{exclusiveKey:item.key}:{}} as HostGrantV1));
  const waiters=row.waiters.map((item,index)=>({request:{id:item.id,operation:"run",priority:item.priority??"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:256,perJobMegabytes:0,cpuPerJob:1,...item.key?{exclusiveKey:item.key}:{},...item.holder?{holder:item.holder,elastic:item.elastic}:{}},arrivedAtMs:now-1000+index,pid:1,...item.grow?{grow:true,upgrade:true}:{}} as HostWaiterV1));
  const db=new Database(":memory:");db.run("CREATE TABLE active (id TEXT NOT NULL, key TEXT NOT NULL)");
  const oracle:Record<string,string[]>={},expectations=Object.entries(row.expected).flatMap(([id,expected])=>expected===undefined?[]:[[id,expected] as const]);
  try{
   for(const grant of row.grants)if(grant.key!==undefined)db.run("INSERT INTO active VALUES (?,?)",[grant.id,grant.key]);
   for(const item of row.waiters){
    const occupied=item.key!==undefined&&Boolean(db.query("SELECT 1 FROM active WHERE key=? AND (?=0 OR id<>?) LIMIT 1").get(item.key,item.grow?1:0,item.id));
    oracle[item.id]=occupied?["wait","occupied"]:["admit",item.holder?"lent":"fits"];
    if(!occupied&&item.key!==undefined&&!item.grow)db.run("INSERT INTO active VALUES (?,?)",[item.id,item.key]);
   }
  }finally{db.close();}
  expect(oracle,row.id).toEqual(Object.fromEntries(expectations));
  const result=evaluateHostCapacityV1(policy,host,grants,waiters,now);
  for(const [id,expected] of expectations){
   const actual=result.decisions.find(decision=>decision.id===id);
   expect(actual,`${row.id}:${id}`).toBeDefined();
   expect<string[]>([actual!.verdict,actual!.reason],`${row.id}:${id}`).toEqual(expected);
  }
 }
});
