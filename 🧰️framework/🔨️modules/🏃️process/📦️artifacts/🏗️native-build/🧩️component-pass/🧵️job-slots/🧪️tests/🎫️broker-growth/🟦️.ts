import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {createConnection} from "node:net";
import * as jobs from "../../🟦️.ts";
import {startAdmissionBrokerV1,unitKeyV1,type AdmitRequestV1} from "../../../../🎟️admission/🟦️.ts";
import requests from "../../../../🎟️admission/🧪️tests/🧫️fixtures/🔣️.json" with {type:"json"};
import corpus from "./🔣️.json" with {type:"json"};
import serialFinals from "./serial-finals.json" with {type:"json"};

test("the live broker sees only the component pass's held growth",async()=>{
 const db=new Database(":memory:"),MiB=1048576;
 try{for(const row of corpus.cases){
  let releases=0;
  const memory=new jobs.ParentComponentMemoryV1(row.parent,0,{ceilingMegabytes:10000,waitMilliseconds:100,refresh:()=>row.parent,declare:()=>{},acquire:async()=>({release:()=>{releases++;}})});
  if(row.growth)expect(await memory.acquire(row.expected)).toBe(true);
  const oracle=db.query("select ?1 + ?2 as allowance").get(row.parent,row.growth) as {allowance:number};
  expect(oracle.allowance).toBe(row.expected);
  expect(memory.brokerAllowanceBytes(row.parent*MiB)).toBe(oracle.allowance*MiB);
  expect(memory.brokerAllowanceBytes(0)).toBe(0);expect(memory.brokerAllowanceBytes(undefined)).toBeUndefined();
  memory.releaseGrowth();expect(releases).toBe(Number(row.growth>0));
 }}finally{db.close();}
 const source=readFileSync(new URL("../../../🟦️.ts",import.meta.url),"utf8");
 expect(source).toContain("componentMemory?.brokerAllowanceBytes(");
 expect(source.indexOf("await broker.close()" )).toBeLessThan(source.indexOf("componentMemory?.releaseGrowth()"));
});

test("the actual broker admits a unit inside held component growth without a second booking",async()=>{
 const MiB=1048576,pass={id:"component",profile:"release",target:"host"};
 const request={...requests.requests.valid[0],pass:pass.id,crate:"component_growth",package:"component_growth",crateTypes:["lib"],target:"host",externs:[],pid:1} as unknown as AdmitRequestV1;
 const key=unitKeyV1(request,pass.profile),history=new Map([[key,[{v:1 as const,key,peakRssBytes:3000*MiB,outputBytes:0,wallMs:1000,cpuMs:1000,remainingMs:0,atMs:1,lines:0}]]]);
 let asks=0,released=0;
 const memory=new jobs.ParentComponentMemoryV1(2048,0,{ceilingMegabytes:10000,waitMilliseconds:100,refresh:()=>2048,declare:()=>{},acquire:async()=>({release:()=>{released++;}})});
 const broker=await startAdmissionBrokerV1({physicalBytes:8192*MiB,reserveBytes:0,parentMemoryAllowanceBytes:2048*MiB,liveParentMemoryAllowanceBytes:()=>memory.brokerAllowanceBytes(2048*MiB),history,available:()=>undefined,warden:()=>"calm",cancels:()=>[],growth:{local:()=>undefined,fleet:()=>[],acquire:async()=>{asks++;return {granted:false,reason:"timeout"};}}});
 broker.registerPass(pass);
 await memory.acquire(4636);
 const socket=createConnection(broker.endpoint);
 try{
  const reply=await new Promise<Record<string,unknown>>((resolve,reject)=>{
   let partial="";socket.setTimeout(4000);socket.on("timeout",()=>reject(Error("broker timeout")));socket.on("error",reject);socket.on("connect",()=>socket.write(JSON.stringify(request)+"\n"));socket.on("data",data=>{partial+=data;const end=partial.indexOf("\n");if(end>=0)resolve(JSON.parse(partial.slice(0,end)));});
  });
  expect(reply).toMatchObject({op:"verdict",admitted:true});expect(asks).toBe(0);expect(released).toBe(0);
 }finally{socket.destroy();await broker.close();memory.releaseGrowth();}
 expect(released).toBe(1);
});

test("single final-only pass growth selection follows the neutral matrix and independent SQLite predicate",()=>{
 const db=new Database(":memory:");try{for(const row of serialFinals.cases){
  const oracle=db.query("select (?1 IN ('finals','never') and ?2 = 1 and ?3 = 1 and ?4 = 0 and ?5 = 0 and ?6 = 0 and ?7 = 1) as eligible").get(row.mode,row.tokens,row.passes,row.jobs,row.dependencies,row.remote,Number(row.parent)) as {eligible:number};
  expect(Boolean(oracle.eligible),row.name).toBe(row.eligible);expect(jobs.serialFinalUnitGrowthV1(row),row.name).toBe(row.eligible);
  expect(jobs.componentFleetRemoteV1(row.mode,row.remote),row.name).toBe(row.mode==="finals"?0:row.remote);
 }}finally{db.close();}
});
