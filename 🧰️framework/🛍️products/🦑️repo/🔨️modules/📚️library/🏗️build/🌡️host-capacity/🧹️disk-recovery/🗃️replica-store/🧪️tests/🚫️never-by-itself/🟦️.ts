/** 🚫️ Contract: a full disk never clears the replica store. On an invented store and with an invented `repo` in place of the real one, every way through the recovery (a command that needs room, a stage that waits, a sweep) measures the store, names the command for a person and starts nothing; the bounds of `repo cache gc` leave it alone too, files set aside in its `tmp` included; the store stays byte for byte the same.
 * @see ../../../🔌️real/🟦️.ts */
import {afterAll,beforeAll,expect,setDefaultTimeout,test} from "bun:test";
import {createHash} from "node:crypto";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {delimiter,join} from "node:path";
import {spawnSync} from "node:child_process";
import {appendEventsV1,blobPathV1,formatHlcV1,storeBlobV1,type FleetEventV1} from "../../../../../../../🤝️shared-worktree/📒️journal/🟦️.ts";
import {snapshotV1} from "../../../../../../../🤝️shared-worktree/🔁️replica/🟦️.ts";
import {DISK_WRITERS_V1,recoverDiskV1,recoverNeedV1,requireDiskWritersV1,sweepDiskV1,type DiskFactsV1} from "../../../🟦️.ts";
import {collectMachineBoundsV1,realDiskWritersV1} from "../../../🔌️real/🟦️.ts";

setDefaultTimeout(60_000);
const root=mkdtempSync(join(tmpdir(),"store-never-")),store=join(root,"store"),workspace=join(root,"ws"),bin=join(root,"bin"),called=join(root,"called.txt"),kept={path:process.env.PATH,binary:process.env.SEMIO_REPO_BINARY};
const digest=():string=>{const hash=createHash("sha256");for(const name of (readdirSync(store,{recursive:true}) as string[]).sort()){hash.update(name+"\0");const path=join(store,name);if(statSync(path).isFile())hash.update(readFileSync(path));}return hash.digest("hex");};
const context=()=>({workspace,home:join(root,"home"),tmp:join(root,"tmp"),uid:1,environment:process.env,language:"en" as const});
const writers=(origin:string)=>{writeFileSync(join(workspace,".cache/f/machine.json"),JSON.stringify({version:1,originId:origin,groupId:"g1",storeRoot:store,key:"k"}));return realDiskWritersV1(context());};
const inStore=(item:Readonly<{root:string}>)=>item.root===store||item.root.startsWith(store+"/");
beforeAll(async()=>{
 for(const path of [store,bin,join(root,"home"),join(root,"tmp"),join(workspace,".cache/f")])mkdirSync(path,{recursive:true});
 const events:FleetEventV1[]=[],source=join(root,"source"),past=Date.now()-5*86_400_000;
 for(let index=0;index<16;index++){const live=index<4,text=((live?"live-":"garbage-")+index).repeat(2500);writeFileSync(source,text);const {sha256}=await storeBlobV1(store,"g1-server",source),old=new Date(past);utimesSync(blobPathV1(store,sha256),old,old);if(live)events.push({version:1,hlc:formatHlcV1({ms:past+index+1,counter:index+1},"g1-server"),operation:"put",path:"p/"+index,sha256,bytes:text.length,executable:false,base:null});}
 await appendEventsV1(store,"g1-server",events);
 await snapshotV1(store,"g1-server");
 const aside=join(store,"v1","tmp"),old=new Date(Date.now()-60*86_400_000);mkdirSync(join(aside,"g1-m05-1-1-aa.tree"),{recursive:true});
 for(const name of ["g1-m05-81910-1798383417489-bdf28be726659c4a-displaced","._g1-m11-81910-1798383417489-bdf28be726659c4a","g1-m05-1-1-aa.tree/work"]){writeFileSync(join(aside,name),name.repeat(9000));utimesSync(join(aside,name),old,old);}utimesSync(join(aside,"g1-m05-1-1-aa.tree"),old,old);
 writeFileSync(join(bin,"repo"),`#!/bin/sh\necho "$@" >> "${called}"\necho \'{"skipped":null,"blobBytes":1,"segmentBytes":0}\'\n`);chmodSync(join(bin,"repo"),0o755);
 process.env.SEMIO_REPO_BINARY=join(bin,"repo");process.env.PATH=bin+delimiter+kept.path;
});
afterAll(()=>{process.env.PATH=kept.path;if(kept.binary===undefined)delete process.env.SEMIO_REPO_BINARY;else process.env.SEMIO_REPO_BINARY=kept.binary;rmSync(root,{recursive:true,force:true});});

test("the invented repo is the one a child would find, and it leaves a mark when it is called",()=>{
 expect(spawnSync("repo",["probe"],{env:process.env}).status).toBe(0);expect(readFileSync(called,"utf8")).toBe("probe\n");rmSync(called);
});

test("every writer whose place lies in the store is cleared by a person only",()=>{
 requireDiskWritersV1(DISK_WRITERS_V1);const rows=DISK_WRITERS_V1.filter(item=>item.root.startsWith("{store}"));
 expect(rows.map(item=>item.id).sort()).toEqual(["fleet-store-staging","replica-store"]);expect(new Set(rows.map(item=>item.collector))).toEqual(new Set(["manual"]));
 for(const origin of ["g1-server","g1-m01"])expect(writers(origin).filter(inStore).map(item=>[item.row.id,item.collect]).sort()).toEqual([["fleet-store-staging",undefined],["replica-store",undefined]]);
});

test.each([["g1-server",true],["g1-m01",false]] as const)("on %s no way through the recovery starts a compaction or changes the store",async(origin,server)=>{
 const items=writers(origin).filter(inStore),before=digest(),gib=1024**3,facts=():DiskFactsV1=>({partition:"/invented",totalBytes:256*gib,freeBytes:gib} as DiskFactsV1),input={facts,needBytes:40*gib,writers:items,language:"en" as const,report:()=>undefined};
 const measured=Object.fromEntries(await Promise.all(items.map(async item=>[item.row.id,await item.measure()])));
 expect(measured["fleet-store-staging"]).toBeGreaterThan(400_000);if(server)expect(measured["replica-store"]).toBeGreaterThan(200_000);else expect(measured["replica-store"]).toBe(0);
 for(const outcome of [await recoverDiskV1(input),await recoverNeedV1(input),await sweepDiskV1(input)]){expect(outcome.verdict).toBe("refuse");expect(outcome.steps).toEqual([]);if(server)expect(outcome.consumers.find(row=>row.id==="replica-store")?.command).toContain("compaction --apply");}
 const bounds=await collectMachineBoundsV1(context(),"en");expect(Object.keys(bounds.freed)).not.toContain("fleet-store-staging");
 expect(existsSync(called)).toBe(false);expect(digest()).toBe(before);
});
