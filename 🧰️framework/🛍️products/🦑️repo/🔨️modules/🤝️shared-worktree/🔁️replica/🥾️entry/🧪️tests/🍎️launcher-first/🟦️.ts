/** 🍎️ The service entry shim on macOS: a worktree below Documents, Desktop or Downloads is always run by the launcher at its install location (the one identity that holds the file access consent) with the worktree as root, even when the launcher ends quickly, and never by a cached runtime of another path (a runtime update would silently lose the consent); every other machine keeps the former order of runtimes. The shim is run for real with a fake `uname`, launcher and runtime. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {chmodSync,copyFileSync,existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {extname,join} from "node:path";
import {identityDigestV1} from "../../../../../📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🟨️.mjs";
import identity from "../../../../../📚️library/🏗️build/🏡️resident/🧪️tests/🔏️identity/🔣️.json" with {type:"json"};

const sourceDirectory=join(import.meta.dirname,"..","..");

const shimDirectory=(name:string):{home:string;entry:string;worktree:string;launcherLog:string;bunLog:string;run:(launcherBody:string|null,milliseconds?:number,marker?:"good"|"stale"|"none"|"identity",options?:{environment?:Record<string,string>;version?:string})=>Promise<{code:number|null;output:string;launcherCalls:string[];bunCalls:string[]}>}=>{
 const home=mkdtempSync(join(tmpdir(),`shim-${name}-`)),entry=join(home,"entry"),worktree=join(home,"Documents","semio"),bin=join(home,".local","bin"),launcherPath=join(home,".local","share","semio","launcher","bin","repo"),cache=join(home,"Library","Caches","semio","runtimes","bun","aa");
 for(const directory of [entry,worktree,bin,join(home,".local","share","semio","launcher","bin"),cache])mkdirSync(directory,{recursive:true});
 const launcherLog=join(home,"launcher.log"),bunLog=join(home,"bun.log");
 writeFileSync(join(bin,"uname"),"#!/bin/sh\necho Darwin\n",{mode:0o755});
 writeFileSync(join(bin,"repo"),"#!/bin/sh\nexit 1\n",{mode:0o755});
 writeFileSync(join(cache,"bun"),`#!/bin/sh\necho "$@" >> ${bunLog}\nexit 1\n`,{mode:0o755});
 writeFileSync(join(entry,"boot.mjs"),"// boot\n");writeFileSync(join(entry,"worktree"),worktree+"\n");
 copyFileSync(join(sourceDirectory,readdirSync(sourceDirectory).find(file=>extname(file)===".sh")!),join(entry,"boot.sh"));
 const run=async(launcherBody:string|null,milliseconds=3500,marker:"good"|"stale"|"none"|"identity"="good",options:{environment?:Record<string,string>;version?:string}={})=>{
  rmSync(launcherLog,{force:true});rmSync(bunLog,{force:true});
  if(launcherBody===null)rmSync(launcherPath,{force:true});else writeFileSync(launcherPath,`#!/bin/sh\nif [ "$1" = --version ]; then echo ${JSON.stringify(options.version??"")}; exit 0; fi\necho "root=$SEMIO_WORKSPACE_ROOT $@" >> ${launcherLog}\n${launcherBody}\n`,{mode:0o755});
  const access=join(home,"Library","Application Support","semio","access",createHash("sha256").update(readFileSync(join(entry,"worktree"),"utf8").trim()).digest("hex").slice(0,12));
  rmSync(access,{recursive:true,force:true});
  if(marker!=="none"&&launcherBody!==null){mkdirSync(access,{recursive:true});writeFileSync(join(access,"launcher.json"),JSON.stringify({version:1,sha256:marker==="good"?createHash("sha256").update(readFileSync(launcherPath)).digest("hex"):marker==="identity"?identityDigestV1(launcherPath,{platform:"darwin",run:()=>({status:0,output:identity.classify[0]!.text})}):"0".repeat(64)}));}
  const proc=Bun.spawn(["sh",join(entry,"boot.sh"),"run"],{stdout:"pipe",stderr:"pipe",cwd:"/",env:{PATH:"/usr/bin:/bin",HOME:home,SEMIO_BOOT_WATCHDOG_SECONDS:"2",...options.environment}});
  await Bun.sleep(milliseconds);
  proc.kill("SIGTERM");const code=await Promise.race([proc.exited,Bun.sleep(8000).then(()=>null)]);
  const read=(file:string):string[]=>existsSync(file)?readFileSync(file,"utf8").split("\n").filter(Boolean):[];
  const output=await new Response(proc.stdout).text();
  return{code,output,launcherCalls:read(launcherLog),bunCalls:read(bunLog)};
 };
 return{home,entry,worktree,launcherLog,bunLog,run};
};

test("on macOS a worktree below Documents is run by the launcher at its install location with the worktree as root once the marker proves that the launcher holds the consent, even when the launcher fails quickly, and never by a runtime of another path",async()=>{
 const box=shimDirectory("protected");
 try{
  const result=await box.run("exit 1");
  expect(result.launcherCalls.length).toBeGreaterThanOrEqual(2);
  for(const call of result.launcherCalls){expect(call).toContain(`root=${box.worktree}`);expect(call).toContain(join(box.entry,"boot.mjs"));}
  expect(result.bunCalls).toEqual([]);
  const clean=await box.run("exit 0",1500);
  expect(clean.code).toBe(0);
 }finally{rmSync(box.home,{recursive:true,force:true});}
},15_000);

test("without the marker, or with the marker of a launcher that was rebuilt to other bytes, the former order of runtimes stays: the launcher is not started, so no consent dialog can stop the replica",async()=>{
 const box=shimDirectory("unproved");
 try{
  for(const marker of ["none","stale"] as const){
   const result=await box.run("exit 1",3500,marker);
   expect(result.launcherCalls,marker).toEqual([]);expect(result.bunCalls.length,marker).toBeGreaterThanOrEqual(1);
  }
 }finally{rmSync(box.home,{recursive:true,force:true});}
},15_000);

test("a worktree outside the protected folders, or a machine without the launcher at its install location, keeps the former order of runtimes",async()=>{
 const box=shimDirectory("free");
 try{
  writeFileSync(join(box.entry,"worktree"),join(box.home,"semio")+"\n");mkdirSync(join(box.home,"semio"));
  const outside=await box.run("exit 1");
  expect(outside.bunCalls.length).toBeGreaterThanOrEqual(1);
  writeFileSync(join(box.entry,"worktree"),box.worktree+"\n");
  const missing=await box.run(null);
  expect(missing.launcherCalls).toEqual([]);expect(missing.bunCalls.length).toBeGreaterThanOrEqual(1);
 }finally{rmSync(box.home,{recursive:true,force:true});}
},15_000);

test("a cache disk image that a reboot detached is attached by the one opener before the start, through the launcher at its install location when it holds the consent; attached or absent images start no opener",async()=>{
 const box=shimDirectory("images");
 try{
  const opener=join(box.worktree,"🧰️framework","🛍️products","🦑️repo","🔨️modules","🤝️shared-worktree","🖼️fixed-images","🟨️.mjs");
  mkdirSync(join(opener,".."),{recursive:true});writeFileSync(opener,"// opener\n");
  const none=await box.run("exit 1");
  expect(none.launcherCalls.filter(call=>call.includes("fixed-images"))).toEqual([]);
  mkdirSync(join(box.worktree,".cache","b","x","m"),{recursive:true});writeFileSync(join(box.worktree,".cache","b","x","fixed.dmg"),"");
  const detached=await box.run("exit 1");
  const opened=detached.launcherCalls.filter(call=>call.includes("fixed-images"));
  expect(opened.length).toBeGreaterThanOrEqual(1);
  expect(opened[0]).toContain(`root=${box.worktree}`);expect(opened[0]).toContain(opener);expect(opened[0]).toContain(box.worktree);
  expect(detached.launcherCalls.some(call=>call.includes(join(box.entry,"boot.mjs")))).toBe(true);
 }finally{rmSync(box.home,{recursive:true,force:true});}
},20_000);

test("a worktree folder the service shell may stat but not list (macOS Documents access of launchd sh) still gets the opener, with the blind listing and a skipped or failed attach logged in en and de",async()=>{
 const box=shimDirectory("blind");
 try{
  const opener=join(box.worktree,"🧰️framework","🛍️products","🦑️repo","🔨️modules","🤝️shared-worktree","🖼️fixed-images","🟨️.mjs");
  const images=join(box.worktree,".cache","b");
  mkdirSync(join(images,"x","m"),{recursive:true});writeFileSync(join(images,"x","fixed.dmg"),"");chmodSync(images,0o000);
  const missing=await box.run("exit 1");
  chmodSync(images,0o755);
  expect(missing.launcherCalls.filter(call=>call.includes("fixed-images"))).toEqual([]);
  expect(missing.output).toContain("cannot list");expect(missing.output).toContain("nicht aufgelistet");
  expect(missing.output).toContain("image opener is missing");expect(missing.output).toContain("Abbilder-Öffner fehlt");
  mkdirSync(join(opener,".."),{recursive:true});writeFileSync(opener,"// opener\n");chmodSync(images,0o000);
  const blind=await box.run("exit 1");
  chmodSync(images,0o755);
  const opened=blind.launcherCalls.filter(call=>call.includes("fixed-images"));
  expect(opened.length).toBeGreaterThanOrEqual(1);expect(opened[0]).toContain(opener);
  expect(blind.output).toContain("cannot list");expect(blind.output).toContain("running the image opener anyway");
  const listed=await box.run("exit 1");
  expect(listed.output).not.toContain("cannot list");expect(listed.launcherCalls.filter(call=>call.includes("fixed-images")).length).toBeGreaterThanOrEqual(1);
 }finally{try{chmodSync(join(box.worktree,".cache","b"),0o755);}catch{}rmSync(box.home,{recursive:true,force:true});}
},30_000);

test("a launcher below Documents that shows no sign of life (no state.json write) is stopped by the watchdog and waits for the consent with a bilingual reason, no other runtime is tried",async()=>{
 const box=shimDirectory("watchdog");
 try{
  const result=await box.run("exec sleep 60",9000);
  expect(result.launcherCalls.length).toBeGreaterThanOrEqual(1);
  expect(result.bunCalls).toEqual([]);
  expect(result.output).toContain("showed no sign of life");expect(result.output).toContain("kein Lebenszeichen");expect(result.output).toContain("(consent-pending)");
 }finally{rmSync(box.home,{recursive:true,force:true});}
},30_000);

test("a boot program that ends with 75 is started again by the shim itself with a bounded backoff, the shim keeps its process and never ends, while 0 still stops it",async()=>{
 const box=shimDirectory("restart75");
 try{
  const result=await box.run("exit 75",9000);
  expect(result.launcherCalls.length).toBeGreaterThanOrEqual(2);
  expect(result.output).toContain("asked to be started again");expect(result.output).toContain("startet");
  const stopped=await box.run("exit 0",1500);
  expect(stopped.code).toBe(0);expect(stopped.launcherCalls.length).toBe(1);
 }finally{rmSync(box.home,{recursive:true,force:true});}
},30_000);

test("a seed launcher whose runtime path vanished with a rebuilt cache partition gets the runtime back from the user runtime cache before the start, only when the receipt of the cache names the same digest",async()=>{
 const box=shimDirectory("reseed");
 try{
  const digest="b".repeat(64),seeded=join(box.worktree,".cache","b","t","m","bun",digest,"bun"),version=`repo launcher 1.1.0 (contract 1), seed, runtime ${seeded}, root ${box.worktree}`,cached=join(box.home,"Library","Caches","semio","runtimes","bun",digest);
  mkdirSync(cached,{recursive:true});writeFileSync(join(cached,"bun"),"#!/bin/sh\nexit 0\n",{mode:0o755});
  const unproved=await box.run("exit 1",1500,"good",{version});
  expect(existsSync(seeded)).toBe(false);expect(unproved.output).not.toContain("was restored");
  writeFileSync(join(cached,".toolchain.json"),JSON.stringify({archive:digest}));
  const restored=await box.run("exit 1",1500,"good",{version});
  expect(existsSync(seeded)).toBe(true);expect(readFileSync(seeded,"utf8")).toBe(readFileSync(join(cached,"bun"),"utf8"));
  expect(restored.output).toContain("was missing at");expect(restored.output).toContain("wurde aus");expect(restored.output).toContain("wiederhergestellt");
  rmSync(seeded);writeFileSync(join(cached,".toolchain.json"),JSON.stringify({archive:"c".repeat(64)}));
  const other=await box.run("exit 1",1500,"good",{version});
  expect(existsSync(seeded)).toBe(false);expect(other.output).not.toContain("was restored");
 }finally{rmSync(box.home,{recursive:true,force:true});}
},30_000);

test("the shim names the launcher identity the consent probe wrote into the marker, for every class of designated requirement of the shared vectors, and a rebuilt launcher with the same certificate keeps the consent",async()=>{
 const box=shimDirectory("identity");
 try{
  const codesign=join(box.home,".local","bin","codesign"),answer=join(box.home,"codesign.txt"),file=join(box.home,"binary");
  writeFileSync(codesign,`#!/bin/sh\ncat ${answer}\n`,{mode:0o755});
  for(const [index,row] of identity.classify.entries()){
   writeFileSync(answer,row.text);writeFileSync(file,`bytes ${index}`);
   const shim=Bun.spawnSync(["sh",join(box.entry,"boot.sh"),"identity-digest",file],{env:{PATH:"/usr/bin:/bin",HOME:box.home}});
   const probe=identityDigestV1(file,{platform:"darwin",run:()=>({status:0,output:row.text})});
   expect(shim.stdout.toString().trim(),row.name).toBe(probe!);
   expect(probe===createHash("sha256").update(`bytes ${index}`).digest("hex"),row.name).toBe(row.expected!=="stable"&&row.expected!=="certificate");
  }
  writeFileSync(answer,identity.classify[0]!.text);
  const launcher=join(box.home,".local","share","semio","launcher","bin","repo"),result=await box.run("exit 1",3500,"identity");
  expect(identityDigestV1(launcher,{platform:"darwin",run:()=>({status:0,output:identity.classify[0]!.text})})).not.toBe(createHash("sha256").update(readFileSync(launcher)).digest("hex"));
  expect(result.launcherCalls.length).toBeGreaterThanOrEqual(1);expect(result.bunCalls).toEqual([]);
 }finally{rmSync(box.home,{recursive:true,force:true});}
},20_000);
