/** 🧪️ Tests for the stale target directory collector: the plan against an independent Python model, and a throwaway image root with idle, held, young and unmarked directories. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {TARGET_POLICY_V1 as policy,collectStaleTargetsV1,planStaleTargetsV1,stalePrefixedTargetsV1,targetTextV1,type StaleTargetV1} from "../🟦️.ts";

const hour=3600000,ORACLE="import json,sys\nd=json.load(sys.stdin)\nrows=sorted(d['targets'],key=lambda t:(t['lastUsedMs'],t['path']))\nout=[];freed=0\nfor t in rows:\n    if freed>=d['needBytes']:break\n    if t['held'] or d['nowMs']-t['lastUsedMs']<d['idle']:continue\n    out.append([t['path'],t['bytes']]);freed+=t['bytes']\nprint(json.dumps(out))";

test("the plan removes the least recently used idle unheld target directories until the need is met, equal to the independent Python model on 60 seeded states",()=>{
 let seed=20261128;const next=(limit:number)=>{seed=(seed*1103515245+12345)%2147483648;return seed%limit;},now=2000*hour;
 for(let index=0;index<60;index++){
  const targets:StaleTargetV1[]=Array.from({length:next(9)},(_,at)=>({path:`/s/.ticket-${at}/t`,bytes:next(50)*1048576,lastUsedMs:now-next(96)*hour,held:next(4)===0})),input={needBytes:next(200)*1048576,nowMs:now,targets};
  const run=spawnSync("python3",["-I","-c",ORACLE],{input:JSON.stringify({...input,idle:policy.idleMilliseconds}),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
  expect(planStaleTargetsV1(input).map(row=>[row.path,row.bytes])).toEqual(JSON.parse(run.stdout));
 }
});

function target(store:string,ticket:string,name:string,ageHours:number,bytes:number):string{
 const path=join(store,".ticket-"+ticket,name);mkdirSync(join(path,"debug",".fingerprint"),{recursive:true});mkdirSync(join(path,"debug","deps"),{recursive:true});
 writeFileSync(join(path,".rustc_info.json"),"{}");writeFileSync(join(path,"debug","deps","lib.rlib"),Buffer.alloc(bytes,1));
 const when=(Date.now()-ageHours*hour)/1000;for(const entry of[join(path,"debug","deps","lib.rlib"),join(path,"debug","deps"),join(path,"debug",".fingerprint"),join(path,"debug"),join(path,".rustc_info.json"),path,join(store,".ticket-"+ticket)])utimesSync(entry,when,when);
 return path;
}

test("a collection removes the idle target directories of tickets, oldest first and only as far as needed, and keeps a held, a recently written, an unmarked one and every unit directory; a dry run removes nothing and both languages exist",async()=>{
 const root=mkdtempSync(join(realpathSync(tmpdir()),"targets-")),store=join(root,"m");
 try{
  const old=target(store,"a","host",200,65536),older=target(store,"b","host",300,65536),young=target(store,"c","host",2,65536),held=target(store,"d","host",400,65536),mixed=target(store,"a","mcp",150,65536);
  mkdirSync(join(store,".ticket-e","plain"),{recursive:true});mkdirSync(join(store,"u","l"),{recursive:true});writeFileSync(join(store,"debug-marker.json"),"");
  writeFileSync(join(held,"debug",policy.lockNames[0]!),"");
  const lock=(path:string)=>path.startsWith(held)?"held" as const:"missing" as const,lines:string[]=[],report={language:"en" as const,write:(line:string)=>{lines.push(line);}};
  expect(stalePrefixedTargetsV1(store).sort()).toEqual([old,mixed,older,young,held].sort());
  const dry=await collectStaleTargetsV1(store,{dryRun:true,needBytes:()=>1e12,lock,report});
  expect(dry.removed.map(row=>row.path).sort()).toEqual([old,mixed,older].sort());expect(dry.held).toBe(1);expect(existsSync(old)).toBe(true);
  expect(lines.some(line=>line.includes("would remove target directory"))).toBe(true);
  const small=await collectStaleTargetsV1(store,{dryRun:false,needBytes:()=>1,lock});expect(small.removed.map(row=>row.path)).toEqual([older]);expect(existsSync(older)).toBe(false);expect(existsSync(join(store,".ticket-b"))).toBe(false);
  const all=await collectStaleTargetsV1(store,{dryRun:false,needBytes:()=>1e12,lock,report:{language:"de",write:line=>lines.push(line)}});
  expect(all.removed.map(row=>row.path).sort()).toEqual([old,mixed].sort());expect(existsSync(young)&&existsSync(held)&&existsSync(join(store,".ticket-e","plain"))&&existsSync(join(store,"u","l"))).toBe(true);
  expect(lines.some(line=>line.includes("Target-Verzeichnis")&&line.includes("entfernt"))).toBe(true);
  expect(all.freedBytes).toBeGreaterThan(0);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a target directory a build writes to between measuring and removing stays",async()=>{
 const root=mkdtempSync(join(realpathSync(tmpdir()),"targets-")),store=join(root,"m");
 try{
  const path=target(store,"a","host",200,65536),lines:string[]=[];
  const lock=(probe:string)=>{if(probe.startsWith(path)){const now=new Date();utimesSync(join(path,"debug",".fingerprint"),now,now);}return "missing" as const;};
  const result=await collectStaleTargetsV1(store,{dryRun:false,needBytes:()=>1e12,lock:path=>lock(path),report:{language:"en",write:line=>lines.push(line)}});
  expect(existsSync(path)).toBe(true);expect(result.removed).toEqual([]);
  for(const key of["scan","would","removed","held","changed","summaryPlan","summaryApply"] as const)expect(targetTextV1(key,"de",{path:"p"})).not.toBe(targetTextV1(key,"en",{path:"p"}));
 }finally{rmSync(root,{recursive:true,force:true});}
});
