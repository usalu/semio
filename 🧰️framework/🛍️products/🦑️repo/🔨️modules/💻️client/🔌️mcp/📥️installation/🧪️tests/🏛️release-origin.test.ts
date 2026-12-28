import {expect,test} from "bun:test";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {nativeReleaseOriginV1,publishNativeAfterInstallV1,stageNativeDaemonAfterInstallV1} from "../🟦️.ts";
import vectors from "./🏛️release-origin.json" with {type:"json"};
import {writeReleasedHoldsV1} from "../../../../📚️library/🏗️build/✋️holds/📤️publication/🧪️tests/🧫️released.ts";

for(const row of vectors)test(`native release: ${row.name}`,()=>{expect(nativeReleaseOriginV1(row.machine??undefined)).toBe(row.releases);});

test("an install on a worker neither publishes its native nor puts it under its fleet daemon, the same install on the server publishes it and still leaves its own daemon untouched",async()=>{
 const base=mkdtempSync(join(tmpdir(),"native-release-")),binary=join(base,"repo"),digest="a".repeat(64);
 try{
  writeFileSync(binary,`#!/bin/sh\necho '{"version":1,"ok":true,"digest":"${digest}","modules":0,"schemas":0,"texts":0,"error":null}'\n`);chmodSync(binary,0o755);
  for(const [origin,releases] of [["g1-m12",false],["g1-server",true]] as const){
   const worktree=join(base,origin),entry=join(base,`${origin}-entry`),store=join(base,`${origin}-store`),lines:string[]=[],environment={SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_WORKSPACE_ROOT:worktree};
   mkdirSync(join(worktree,".cache","f"),{recursive:true});mkdirSync(entry,{recursive:true});mkdirSync(join(store,"v1"),{recursive:true});
   writeFileSync(join(worktree,".cache","f","machine.json"),JSON.stringify({version:1,originId:origin,groupId:"g1",storeRoot:store,key:"k"}));
   writeReleasedHoldsV1(worktree,[origin]);
   writeFileSync(join(entry,"entry.json"),JSON.stringify({worktree}));
   expect(await stageNativeDaemonAfterInstallV1(binary,worktree,environment,line=>lines.push(line)),lines.join("\n")).toBe(false);
   expect(existsSync(join(entry,"native","repo"))).toBe(false);
   expect(await publishNativeAfterInstallV1(binary,"b".repeat(64),worktree,environment,line=>lines.push(line)),lines.join("\n")).toBe(releases);
   expect(existsSync(join(store,"v1","native"))&&readdirSync(join(store,"v1","native")).length>0).toBe(releases);
   if(!releases)expect(lines.filter(line=>line.includes(" / ")&&line.includes("Server der Gruppe"))).toHaveLength(1);
  }
 }finally{rmSync(base,{recursive:true,force:true});}
},120_000);
