import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {existsSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import buildPolicy from "../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import {readHostCapacityPolicyV1} from "../../../📏️decision/🟦️.ts";
import {runHostWardenLoopV1,type HostWardenPortsV1} from "../../🔁️loop/🟦️.ts";
import {HOST_WARDEN_POLICY_V1,type HostWardenHostV1,type HostWardenRowV1} from "../../🟦️.ts";
import {TEST_WARDEN_INPUT_V1} from "../../🧪️tests/🎛️policy/🟦️.ts";
import {untakenHostGrantV1} from "../🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

const hostPolicy=readHostCapacityPolicyV1((buildPolicy as unknown as {hostCapacity:unknown}).hostCapacity);
const row=(entry:(typeof cases)[number])=>({id:"e773d0f8b4d06ba02ecb9ec03fbf12da",pid:32283,reservedMegabytes:1963,...entry.grant});

test("the judgement matches an independent SQL oracle on every case",()=>{
 const db=new Database(":memory:");
 try{
  for(const entry of cases){
   const facts={grant:row(entry),silentMilliseconds:entry.silentMs,children:entry.children??0,stopped:entry.stopped??false,attached:entry.attached??false};
   const answer=db.query("SELECT json_extract(?1,'$.observedMegabytes') IS NULL AND coalesce(json_extract(?1,'$.revision'),1)=1 AND ?2>=300000 AND ?3=0 AND ?4=0 AND ?5=0 AND coalesce(json_extract(?1,'$.retainReservation'),0)=0 AND json_extract(?1,'$.operation') NOT IN ('graph-plan','interactive-service','unadmitted-run') AS untaken")
    .get(JSON.stringify(facts.grant),facts.silentMilliseconds,facts.children,Number(facts.stopped),Number(facts.attached)) as {untaken:number};
   expect(untakenHostGrantV1(facts),entry.name).toBe(Boolean(answer.untaken));
   expect(untakenHostGrantV1(facts),entry.name).toBe(entry.released);
  }
 }finally{db.close();}
});

const host:HostWardenHostV1={totalMegabytes:16384,availableMegabytes:9000,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,compressedMegabytes:0,pressure:"normal",swapFreeMegabytes:null,swapVolumeFreeMegabytes:null};

test("the warden releases the grant of a frozen launcher after the confirmation window and never signals it",async()=>{
 const base=mkdtempSync(join(tmpdir(),"warden-untaken-")),grants=join(base,"grants"),written:string[]=[];
 try{
  mkdirSync(grants,{recursive:true});
  let now=Date.now(),ticks=0;
  const path=(name:string)=>join(grants,name),grant=row(cases[0]!),admitted=new Date(now-960000);
  writeFileSync(path(`${grant.id}.json`),JSON.stringify(grant));utimesSync(path(`${grant.id}.json`),admitted,admitted);
  writeFileSync(path(`${grant.id}.ladder`),"{}");
  const owner:HostWardenRowV1={pid:grant.pid,parent:1,group:grant.pid,memoryKilobytes:4096,stopped:false,elapsedSeconds:3900,cpuSeconds:22,start:"earlier",command:"repo cargo -- check"};
  const kept:boolean[]=[];
  const ports:HostWardenPortsV1={directory:join(base,"warden"),now:()=>now,write:line=>written.push(line),mode:()=>"enforce",sample:async()=>host,table:async()=>[owner],
   signal:()=>{throw Error("unexpected signal");},sleep:async()=>{kept.push(existsSync(path(`${grant.id}.json`)));ticks++;now+=20000;}};
  await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,ports,hostPolicy,policy:{...HOST_WARDEN_POLICY_V1,idleMilliseconds:600000},tables:{roots:["^/never"],never:[],kinds:[]},maxTicks:3});
  expect(kept.slice(0,2)).toEqual([true,true]);
  expect(existsSync(path(`${grant.id}.json`))).toBe(false);
  expect(existsSync(path(`${grant.id}.ladder`))).toBe(false);
  expect(existsSync(join(base,"lock"))).toBe(false);
  expect(written.filter(line=>line.includes(grant.id)&&line.includes("32283")).length).toBe(2);
 }finally{rmSync(base,{recursive:true,force:true});}
});
