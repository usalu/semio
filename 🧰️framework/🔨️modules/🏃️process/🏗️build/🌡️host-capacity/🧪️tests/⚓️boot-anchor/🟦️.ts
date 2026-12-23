/** 🕰️ Contract: the boot instant a grant carries does not move when the wall clock is stepped. A grant written before a step and read after it is still a grant of this boot; a grant of an earlier boot (the uptime has run backwards since the anchor was taken) is not. The instant is anchored once per boot in the gate directory, so every process of the boot agrees on it; the old formula `now - uptime` follows the wall clock and judges every running grant foreign after a step, which removed them from the ledger. The oracle is the old formula's drift and a second process reading the anchor. */
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {hostBootAnchorV1,isCurrentHostGrantV1} from "../../📏️decision/🟦️.ts";
import {hostBootAtV1} from "../../🎫️gate/🟦️.ts";
import {hostGrantBootAtV1,readGrants} from "../../🎫️gate/📖️status/🟦️.ts";
import {readBootSessionV1,readDarwinBootTimeV1,readProcessStartV1} from "../../../../🔖️identity/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import reconcile from "./reconcile.json";

const protocol=schema.definitions.Protocol.const,HOUR=3600000;
const wallFormula=(wall:number,uptime:number)=>Math.round((wall-uptime)/1000)*1000;

test("a stepped wall clock leaves the anchor of the boot where it was, an uptime that ran backwards makes a new one",()=>{
 const first=hostBootAnchorV1(undefined,1_700_000_000_000,600_000);
 expect(first).toEqual({bootAtMs:wallFormula(1_700_000_000_000,600_000),uptimeMs:600_000});
 for(const step of[3*HOUR,-2*HOUR,48*HOUR,-90*24*HOUR]){
  const wall=1_700_000_000_000+step+1_000_000,uptime=1_600_000;
  expect(wallFormula(wall,uptime),"the old formula follows the step").not.toBe(first.bootAtMs);
  expect(hostBootAnchorV1(first,wall,uptime)).toBe(first);
 }
 const rebooted=hostBootAnchorV1(first,1_700_000_600_000,30_000);
 expect(rebooted).toEqual({bootAtMs:wallFormula(1_700_000_600_000,30_000),uptimeMs:30_000});
});

test("the grant of an earlier boot is not current and the grant of this boot is, across a step",()=>{
 const policy={wait:{staleMilliseconds:60_000}} as never,anchor=hostBootAnchorV1(undefined,1_700_000_000_000,600_000);
 const facts=(grantBoot:number,boot:number)=>({grant:{id:"a".repeat(22),operation:"run",jobs:1,cpu:1,reservedMegabytes:1,admittedAtMs:1,observedMegabytes:null,priority:"interactive",pid:1,startMs:1,bootAtMs:grantBoot},expectedId:"a".repeat(22),pidAlive:true,nowMs:1000,bootAtMs:boot,modifiedAtMs:900});
 const after=hostBootAnchorV1(anchor,1_700_000_000_000+5*HOUR,700_000);
 expect(isCurrentHostGrantV1(facts(anchor.bootAtMs,after.bootAtMs),policy)).toBe(true);
 expect(isCurrentHostGrantV1(facts(anchor.bootAtMs,wallFormula(1_700_000_000_000+5*HOUR,700_000)),policy),"what the old formula said after the same step").toBe(false);
 expect(isCurrentHostGrantV1(facts(anchor.bootAtMs,anchor.bootAtMs+10*protocol.bootToleranceMilliseconds),policy)).toBe(false);
});

test("a second process of the same boot reads the anchor of the first, however far the wall clock has been stepped; an anchor from the future is an earlier boot",()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"boot-anchor-")));
 try{
  const now=Date.now(),first=hostBootAtV1(directory,now);
  expect(Math.abs(first-wallFormula(now,require("node:os").uptime()*1000))).toBeLessThanOrEqual(2000);
  const stored=JSON.parse(readFileSync(join(directory,protocol.bootFile),"utf8")) as {bootAtMs:number;uptimeMs:number};
  expect(stored.bootAtMs).toBe(first);
  const child=Bun.spawnSync([process.execPath,"-e",`const{hostBootAtV1}=await import(${JSON.stringify(fileURLToPath(new URL("../../🎫️gate/🟦️.ts",import.meta.url)))});console.log(hostBootAtV1(${JSON.stringify(directory)},${now+7*HOUR}));`],{stdout:"pipe",stderr:"pipe"});
  expect(child.stderr.toString()).toBe("");expect(Number(child.stdout.toString())).toBe(first);
  writeFileSync(join(directory,protocol.bootFile),JSON.stringify({bootAtMs:first-HOUR,uptimeMs:stored.uptimeMs+10*HOUR}));
  const fresh=Bun.spawnSync([process.execPath,"-e",`const{hostBootAtV1}=await import(${JSON.stringify(fileURLToPath(new URL("../../🎫️gate/🟦️.ts",import.meta.url)))});console.log(hostBootAtV1(${JSON.stringify(directory)},${now}));`],{stdout:"pipe"});
  expect(Math.abs(Number(fresh.stdout.toString())-first)).toBeLessThanOrEqual(2000);
  expect(JSON.parse(readFileSync(join(directory,protocol.bootFile),"utf8")).uptimeMs).toBeLessThan(stored.uptimeMs+HOUR);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the shared reconciliation vector: a grant of the physical boot is current under the anchor the native gate publishes and not under an earlier boot's anchor",()=>{
 const policy={wait:{staleMilliseconds:60_000}} as never,id="a".repeat(22);
 expect(reconcile.toleranceMilliseconds).toBe(protocol.bootToleranceMilliseconds);
 for(const row of reconcile.current){
  const facts={grant:{id,operation:"run",jobs:1,cpu:1,reservedMegabytes:1,admittedAtMs:1,observedMegabytes:null,priority:"interactive",pid:1,startMs:1,bootAtMs:row.grantBootAtMs},expectedId:id,pidAlive:true,nowMs:1000,bootAtMs:row.anchorBootAtMs,modifiedAtMs:900,..."startSeen" in row?{startSeen:row.startSeen}:{}};
  expect(isCurrentHostGrantV1(facts,policy),row.name).toBe(row.current);
 }
 for(const row of reconcile.reconcile){
  if(row.expected===null)continue;
  expect(Math.abs(row.expected.bootAtMs-row.bootAtMs),row.name).toBeLessThanOrEqual(500);
  expect(row.expected.bootAtMs%1000,row.name).toBe(0);
 }
});

test("the shared vector with a boot session identity: the TypeScript anchor keeps and replaces exactly what the native one does",()=>{
 let judged=0;
 for(const row of reconcile.reconcile){
  if(!("session" in row))continue;
  const stored=row.stored===null?undefined:row.stored,next=hostBootAnchorV1(stored,row.bootAtMs+row.uptimeMs,row.uptimeMs,row.session);
  if(row.expected===null)expect(next,row.name).toBe(stored!);else expect(next,row.name).toEqual(row.expected);
  judged++;
 }
 expect(judged).toBeGreaterThanOrEqual(5);
});

test.skipIf(process.platform==="win32")("the boot session identity is the one the operating system's own tool prints",()=>{
 const oracle=Bun.spawnSync(process.platform==="darwin"?["/usr/sbin/sysctl","-n","kern.bootsessionuuid"]:["cat","/proc/sys/kernel/random/boot_id"]).stdout.toString().trim().toLowerCase();
 expect(readBootSessionV1()).toBe(oracle);
});

test("a live holder keeps its grant under an anchor of another boot; a dead or reused one does not",()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"boot-anchor-live-")));
 try{
  mkdirSync(join(directory,"grants"));
  const now=Date.now(),start=readProcessStartV1(process.pid) as number,session=readBootSessionV1();
  writeFileSync(join(directory,protocol.bootFile),JSON.stringify({bootAtMs:1_000_000_000_000,uptimeMs:1,...session===undefined?{}:{bootSession:session}}));
  const write=(id:string,startMs:number)=>{writeFileSync(join(directory,"grants",`${id}.json`),JSON.stringify({id,operation:"command",jobs:1,cpu:1,reservedMegabytes:64,admittedAtMs:now,observedMegabytes:null,pid:process.pid,startMs,bootAtMs:now-60_000}));writeFileSync(join(directory,"grants",`${id}${protocol.formatSuffix}`),JSON.stringify({format:protocol.grantFormat}));};
  write("a".repeat(22),start);write("b".repeat(22),start-HOUR);
  const policy={wait:{staleMilliseconds:60_000,heartbeatMilliseconds:15_000}} as never;
  expect(readGrants(directory,now,policy).map(grant=>grant.id)).toEqual(["a".repeat(22)]);
  expect(existsSync(join(directory,"grants",`${"a".repeat(22)}.json`))).toBe(true);
  expect(existsSync(join(directory,"grants",`${"b".repeat(22)}.json`))).toBe(false);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a long-lived process follows a repaired anchor file instead of keeping the boot it first read",()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"boot-anchor-follow-")));
 try{
  const path=join(directory,protocol.bootFile),now=Date.now();
  const session=readBootSessionV1(),named=session===undefined?{}:{bootSession:session};
  writeFileSync(path,JSON.stringify({bootAtMs:1_795_358_027_000,uptimeMs:115_000,...named}));
  expect(hostBootAtV1(directory,now,1_000_000)).toBe(1_795_358_027_000);
  const later=new Date(Date.now()+5000);
  writeFileSync(path,JSON.stringify({bootAtMs:1_796_345_071_000,uptimeMs:239_841_000,...named}));utimesSync(path,later,later);
  expect(hostBootAtV1(directory,now,300_000_000)).toBe(1_796_345_071_000);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test.skipIf(process.platform!=="darwin"||!process.versions.bun)("new Darwin grants use the exact physical boot rather than the rounded ledger anchor",()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"boot-grant-")));
 try{const exact=readDarwinBootTimeV1();expect(exact).toBeDefined();expect(hostGrantBootAtV1(directory,Date.now()) as unknown).toBe(exact);}
 finally{rmSync(directory,{recursive:true,force:true});}
});
