/** 🧟️ Contract: a state root of a gone checkout, not written for the declared age, not referenced and not held, has its images detached and is removed; a young, referenced, held, own or unreadable one is never touched.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import{existsSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{newestWriteV1,orphanStateRootVerdictV1,realOrphanStateRootPortsV1,sweepOrphanStateRootsV1,ORPHAN_STATE_ROOT_POLICY_V1 as P,type OrphanStateRootPortsV1}from"../🟦️.ts";

import stateBase from "./state-base.json" with {type:"json"};

const DAY=86400000;

test("the real collector resolves the authoritative protected state base",()=>{
 const home=join(tmpdir(),"orphan-home-fixture");
 const run=Bun.spawnSync(["python3","-I","-c","import json,os,sys; row=json.load(sys.stdin); print(os.path.join(row['home'],*row['segments']))"],{stdin:new TextEncoder().encode(JSON.stringify({home,segments:stateBase.segments}))});
 expect(run.exitCode).toBe(0);
 expect(realOrphanStateRootPortsV1({home}).base()).toBe(run.stdout.toString().trim());
});

test("law: the verdict follows the decision table, as an independent model says",()=>{
 const cases:{own:boolean;table:boolean;referenced:boolean;holders:number|null;ageMs:number}[]=[];
 for(const own of[true,false])for(const table of[true,false])for(const referenced of[true,false])for(const holders of[null,0,3])for(const ageMs of[0,P.minimumAgeMilliseconds-1,P.minimumAgeMilliseconds,5*DAY])cases.push({own,table,referenced,holders,ageMs});
 const run=Bun.spawnSync(["python3","-I","-c",`import json,sys
d=json.loads(sys.stdin.read());out=[]
for c in d["cases"]:
    if c["own"]: r="keep:own"
    elif not c["table"]: r="keep:table-unknown"
    elif c["referenced"]: r="keep:referenced"
    elif c["holders"] is None: r="keep:holders-unknown"
    elif c["holders"]>0: r="keep:held"
    elif c["ageMs"]<d["age"]: r="keep:young"
    else: r="remove:stale"
    out.append(r)
print(json.dumps(out))`],{stdin:new TextEncoder().encode(JSON.stringify({cases,age:P.minimumAgeMilliseconds}))});
 expect(cases.map(row=>{const v=orphanStateRootVerdictV1(row);return`${v.action}:${v.reason}`;})).toEqual(JSON.parse(run.stdout.toString()));
});

const fixture=()=>{
 const home=mkdtempSync(join(tmpdir(),"state-roots-")),base=join(home,"state"),now=Date.now();
 const make=(id:string,ageMs:number)=>{
  const root=join(base,id),images=join(root,"b","r");mkdirSync(images,{recursive:true});
  for(const file of[join(images,"fixed.dmg"),join(images,"image.json")]){writeFileSync(file,"x");const at=new Date(now-ageMs);utimesSync(file,at,at);}
  for(const dir of[images,join(root,"b"),root]){const at=new Date(now-ageMs);utimesSync(dir,at,at);}
  return root;
 };
 return{home,base,now,make,cleanup:()=>rmSync(home,{recursive:true,force:true})};
};
const ports=(f:ReturnType<typeof fixture>,table:Record<string,{device:string;mounts?:string[]}[]>,options:{commands?:string[]|null;holders?:Record<string,number|null>;polite?:boolean;force?:boolean;own?:string}={})=>{
 const calls:string[]=[],detached=new Set<string>();
 const impl:OrphanStateRootPortsV1={
  base:()=>f.base,roots:base=>{try{return require("node:fs").readdirSync(base);}catch{return[];}},
  attached:async()=>Object.entries(table).flatMap(([id,rows])=>rows.filter(row=>!detached.has(row.device)).map(row=>({image:join(f.base,id,"b","r","fixed.dmg"),device:row.device,mounts:row.mounts??[join(f.base,id,"b","r","m")]}))),
  commands:async()=>options.commands===undefined?["/bin/zsh","bun repo test"]:options.commands,
  holders:async mounts=>mounts[0]!.includes("/held/")?3:(options.holders&&mounts[0]! in options.holders?options.holders[mounts[0]!]!:0),
  newestWrite:(root,skip)=>newestWriteV1(root,skip),
  detach:async(device,force)=>{calls.push((force?"force ":"polite ")+device);const ok=force?options.force??true:options.polite??true;if(ok)detached.add(device);return ok;},
  remove:root=>rmSync(root,{recursive:true,force:true}),
  own:()=>options.own,now:()=>f.now,
 };
 return{impl,calls};
};

test("a stale root with attached images is detached and removed; young, referenced, held, own and foreign-named directories stay",async()=>{
 const f=fixture();
 try{
  const stale=f.make("3f08bbea",3*DAY),young=f.make("aaaaaaaa",DAY/2),referenced=f.make("bbbbbbbb",3*DAY),held=f.make("cccccccc",3*DAY),own=f.make("dddddddd",3*DAY);
  mkdirSync(join(f.base,"not-an-id"),{recursive:true});
  const w=ports(f,{"3f08bbea":[{device:"/dev/disk10"},{device:"/dev/disk12"}],aaaaaaaa:[{device:"/dev/disk20"}],bbbbbbbb:[{device:"/dev/disk30"}],cccccccc:[{device:"/dev/disk40",mounts:[join(f.base,"cccccccc","held","m")]}],dddddddd:[{device:"/dev/disk50"}]},{commands:["/bin/zsh",`bun --eval x ${referenced}/b`],own});
  const rows=await sweepOrphanStateRootsV1(w.impl,{dryRun:false});
  expect(Object.fromEntries(rows.map(row=>[row.root.split("/").pop(),`${row.result}:${row.reason}`]))).toEqual({"3f08bbea":"removed:stale",aaaaaaaa:"kept:young",bbbbbbbb:"kept:referenced",cccccccc:"kept:held",dddddddd:"kept:own"});
  expect(w.calls).toEqual(["polite /dev/disk10","polite /dev/disk12"]);
  expect(existsSync(stale)).toBe(false);for(const stays of[young,referenced,held,own,join(f.base,"not-an-id")])expect(existsSync(stays)).toBe(true);
 }finally{f.cleanup();}
});

test("a failed polite detach is forced when no holder appeared; a failed force keeps the root; a dry run and the limit touch nothing; an unreadable table keeps everything",async()=>{
 const f=fixture();
 try{
  const root=f.make("eeeeeeee",3*DAY);
  const forced=ports(f,{eeeeeeee:[{device:"/dev/disk60"}]},{polite:false});
  expect((await sweepOrphanStateRootsV1(forced.impl,{dryRun:false})).map(row=>row.result)).toEqual(["removed"]);expect(forced.calls).toEqual(["polite /dev/disk60","force /dev/disk60"]);expect(existsSync(root)).toBe(false);
  const again=f.make("eeeeeeee",3*DAY),stuck=ports(f,{eeeeeeee:[{device:"/dev/disk61"}]},{polite:false,force:false});
  expect((await sweepOrphanStateRootsV1(stuck.impl,{dryRun:false})).map(row=>`${row.result}:${row.reason}`)).toEqual(["failed:detach-failed"]);expect(existsSync(again)).toBe(true);
  const dry=ports(f,{eeeeeeee:[{device:"/dev/disk62"}]});
  expect((await sweepOrphanStateRootsV1(dry.impl,{dryRun:true})).map(row=>row.result)).toEqual(["would-remove"]);expect(dry.calls).toEqual([]);expect(existsSync(again)).toBe(true);
  const blind=ports(f,{eeeeeeee:[{device:"/dev/disk63"}]},{commands:null});
  expect((await sweepOrphanStateRootsV1(blind.impl,{dryRun:false})).map(row=>row.reason)).toEqual(["table-unknown"]);
  for(let index=0;index<P.maximumRoots+2;index++)f.make("1000000"+index,3*DAY);
  const many=ports(f,{});const rows=await sweepOrphanStateRootsV1(many.impl,{dryRun:false});
  expect(rows.filter(row=>row.result==="removed")).toHaveLength(P.maximumRoots);expect(rows.filter(row=>row.reason==="limit")).toHaveLength(3);
 }finally{f.cleanup();}
});

test("the newest write ignores the mount points of the images and respects the entry budget",()=>{
 const f=fixture();
 try{
  const root=f.make("ffffffff",5*DAY),mount=join(root,"b","r","m");mkdirSync(mount,{recursive:true});writeFileSync(join(mount,"new.txt"),"y");
  const old=new Date(f.now-5*DAY);utimesSync(mount,old,old);utimesSync(join(root,"b","r"),old,old);
  expect(f.now-newestWriteV1(root,new Set([mount]))).toBeGreaterThanOrEqual(5*DAY-1000);
  expect(f.now-newestWriteV1(root,new Set())).toBeLessThan(DAY);
  expect(newestWriteV1(root,new Set(),0)).toBe(0);
 }finally{f.cleanup();}
});
