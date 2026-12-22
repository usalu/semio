/** ⏳️ The start watch of the service shim (`StartWatch` of the entry schema), run for real with a fake `uname`, launcher and runtime: a start that writes nothing on macOS below Documents becomes `consent-pending` once and is looked at again quietly without trying another runtime; elsewhere the next runtime is tried until `hangLimit` hangs in a row make it `start-hung`, reported once; a slow start that writes its state survives; the verdicts of the language-agnostic fixture and the policy defaults of the shim agree with the schema.
 * @see ../../🧬️schema/🔣️.json `StartWatch`, `StartWatchCase`
 * @see ../🐍️.py the oracle that plays the same vectors */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {copyFileSync,existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {extname,join} from "node:path";
import {requireEntryShapeV1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "../🧫️fixtures/🔣️.json" with {type:"json"};

const sourceDirectory=join(import.meta.dirname,"..",".."),shim=join(sourceDirectory,readdirSync(sourceDirectory).find(file=>extname(file)===".sh")!),policy=schema.definitions.StartWatch.const;

type Box=Readonly<{home:string;entry:string;worktree:string;calls:string}>;

const box=(name:string,system:"Darwin"|"Linux",protectedWorktree:boolean):Box=>{
 const home=mkdtempSync(join(tmpdir(),`start-watch-${name}-`)),entry=join(home,"entry"),worktree=protectedWorktree?join(home,"Documents","semio"):join(home,"semio"),bin=join(home,".local","bin"),calls=join(home,"calls.log");
 for(const directory of [entry,worktree,bin])mkdirSync(directory,{recursive:true});
 writeFileSync(join(bin,"uname"),`#!/bin/sh\necho ${system}\n`,{mode:0o755});
 writeFileSync(join(entry,"boot.mjs"),"// boot\n");writeFileSync(join(entry,"boot.prev.mjs"),"// previous boot\n");writeFileSync(join(entry,"worktree"),worktree+"\n");
 writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,bootVersion:7}));
 copyFileSync(shim,join(entry,"boot.sh"));
 return {home,entry,worktree,calls};
};

const launcher=(b:Box,body:string):void=>{
 const file=join(b.home,".local","share","semio","launcher","bin","repo");
 mkdirSync(join(file,".."),{recursive:true});
 writeFileSync(file,`#!/bin/sh\nif [ "$1" = --version ]; then exit 0; fi\necho "launcher $@" >> ${b.calls}\n${body}\n`,{mode:0o755});
 const access=join(b.home,"Library","Application Support","semio","access",createHash("sha256").update(b.worktree).digest("hex").slice(0,12));
 mkdirSync(access,{recursive:true});writeFileSync(join(access,"launcher.json"),JSON.stringify({version:1,sha256:createHash("sha256").update(readFileSync(file)).digest("hex")}));
};

const runtime=(b:Box,body:string):void=>{
 const directory=join(b.home,"Library","Caches","semio","runtimes","bun","aa");
 mkdirSync(directory,{recursive:true});
 for(const [file,name] of [[join(directory,"bun"),"bun"],[join(b.home,".local","bin","repo"),"repo"]] as const)writeFileSync(file,`#!/bin/sh\necho "${name} $@" >> ${b.calls}\n${body}\n`,{mode:0o755});
};

const run=async(b:Box,milliseconds:number,environment:Record<string,string>):Promise<{output:string;calls:string[];pid:number}>=>{
 const proc=Bun.spawn(["sh",join(b.entry,"boot.sh"),"run"],{stdout:"pipe",stderr:"pipe",cwd:"/",env:{PATH:"/usr/bin:/bin",HOME:b.home,...environment}});
 await Bun.sleep(milliseconds);
 proc.kill("SIGTERM");await Promise.race([proc.exited,Bun.sleep(8000)]);
 const output=await new Response(proc.stdout).text();
 return {output,calls:existsSync(b.calls)?readFileSync(b.calls,"utf8").split("\n").filter(Boolean):[],pid:proc.pid};
};

const count=(text:string,needle:string):number=>text.split(needle).length-1;

test("the verdicts of the fixture come from the shim itself and its defaults are the start watch policy",()=>{
 expect(fixture.startWatch.length).toBeGreaterThanOrEqual(8);
 for(const row of fixture.startWatch){
  const result=spawnSync("sh",[shim,"start-verdict",row.darwin?"1":"0",row.protected?"1":"0",String(row.hangs)],{encoding:"utf8",env:{PATH:"/usr/bin:/bin",HOME:tmpdir()}});
  expect(result.stdout.trim(),row.name).toBe(row.expected);
 }
 const text=readFileSync(shim,"utf8");
 for(const [variable,value] of [["SEMIO_BOOT_WATCHDOG_SECONDS",policy.watchdogSeconds],["SEMIO_BOOT_CONSENT_RECHECK_SECONDS",policy.consentRecheckSeconds],["SEMIO_BOOT_HUNG_RECHECK_SECONDS",policy.hungRecheckSeconds],["SEMIO_BOOT_HANG_LIMIT",policy.hangLimit]] as const)expect(new Set([...text.matchAll(new RegExp(`\\$\\{${variable}:-(\\d+)\\}`,"gu"))].map(match=>Number(match[1]))),variable).toEqual(new Set([value]));
 expect(policy.consentRecheckSeconds).toBe(300);expect(policy.consentRecheckSeconds).toBeLessThan(policy.hungRecheckSeconds);
});

test("a start that writes nothing on macOS below Documents becomes consent-pending once, tries no other runtime and is looked at again quietly instead of looping",async()=>{
 const b=box("consent","Darwin",true);
 try{
  launcher(b,"exec sleep 60");runtime(b,"exit 1");
  const result=await run(b,9000,{SEMIO_BOOT_WATCHDOG_SECONDS:"1",SEMIO_BOOT_CONSENT_RECHECK_SECONDS:"3",SEMIO_BOOT_HUNG_RECHECK_SECONDS:"600"});
  const launched=result.calls.filter(line=>line.startsWith("launcher "));
  expect(launched.length,result.output).toBeGreaterThanOrEqual(2);
  expect(launched.length,result.output).toBeLessThanOrEqual(3);
  expect(result.calls.filter(line=>!line.startsWith("launcher ")),result.output).toEqual([]);
  expect(count(result.output,"(consent-pending)"),result.output).toBe(2);
  expect(count(result.output,"\n"),result.output).toBe(2);
  expect(result.output).toContain("Zustimmung zu Dateien und Ordnern");
  const binary=join(b.home,".local","share","semio","launcher","bin","repo"),folder=join(b.home,"Documents");
  expect(result.output).toContain(`allow ${binary} access to the folder ${folder} in System Settings`);
  expect(result.output).toContain(`${binary} den Zugriff auf den Ordner ${folder} in den Systemeinstellungen`);
  expect(result.output).not.toContain("the next runtime is tried");
  const state=JSON.parse(readFileSync(join(b.entry,"state.json"),"utf8"));
  requireEntryShapeV1("EntryState",state,"state.json");
  expect(state).toMatchObject({phase:"consent-pending",pid:result.pid,bootVersion:7,child:null,attempts:[]});
  expect(state.nextMs-state.wallMs).toBe(3000);expect(state.startedMs).toBeLessThanOrEqual(state.wallMs);
  expect(state.reason).toContain("consent-pending");
 }finally{rmSync(b.home,{recursive:true,force:true});}
},30_000);

test("a start hang outside the consent case tries the next runtime until the hang limit, then stops as start-hung reported once and only looks again quietly",async()=>{
 const b=box("hung","Linux",false);
 try{
  runtime(b,"exec sleep 60");
  const result=await run(b,16_000,{SEMIO_BOOT_WATCHDOG_SECONDS:"1",SEMIO_BOOT_HUNG_RECHECK_SECONDS:"3",SEMIO_BOOT_CONSENT_RECHECK_SECONDS:"600",SEMIO_BOOT_HANG_LIMIT:"3"});
  expect(count(result.output,"the next runtime is tried"),result.output).toBe(2);
  expect(count(result.output,"hang 1 of 3"),result.output).toBe(1);expect(count(result.output,"hang 2 of 3"),result.output).toBe(1);
  expect(count(result.output,"stops trying (start-hung)"),result.output).toBe(1);
  expect(count(result.output,"hört auf zu versuchen"),result.output).toBe(1);
  expect(result.calls.length,result.output).toBeGreaterThanOrEqual(4);expect(result.calls.filter(line=>line.startsWith("bun ")).length,result.output).toBeGreaterThanOrEqual(1);
  expect(count(result.output,"starting "),result.output).toBe(3);
  const state=JSON.parse(readFileSync(join(b.entry,"state.json"),"utf8"));
  requireEntryShapeV1("EntryState",state,"state.json");
  expect(state).toMatchObject({phase:"start-hung",pid:result.pid});
 }finally{rmSync(b.home,{recursive:true,force:true});}
},40_000);

test("a slow start that writes its own state survives the watchdog, and a start that shows life ends a consent episode so the next hang is reported again",async()=>{
 const b=box("slow","Linux",false);
 try{
  runtime(b,`sleep 1\nprintf '{"version":1,"pid":%s,"phase":"running"}' $$ > ${join(b.entry,"state.json")}\nexec sleep 60`);
  const result=await run(b,5000,{SEMIO_BOOT_WATCHDOG_SECONDS:"2"});
  expect(result.output).not.toContain("no sign of life");
  expect(result.calls).toHaveLength(1);
  expect(JSON.parse(readFileSync(join(b.entry,"state.json"),"utf8")).phase).toBe("running");
 }finally{rmSync(b.home,{recursive:true,force:true});}
 const c=box("episode","Darwin",true),flag=join(tmpdir(),`start-watch-alive-${process.pid}`);
 try{
  launcher(c,`if [ -f ${flag} ]; then rm -f ${flag}; printf '{"version":1,"pid":%s,"phase":"running"}' $$ > ${join(c.entry,"state.json")}; sleep 1; exit 1; fi\nexec sleep 60`);runtime(c,"exit 1");
  const first=run(c,12_000,{SEMIO_BOOT_WATCHDOG_SECONDS:"1",SEMIO_BOOT_CONSENT_RECHECK_SECONDS:"2"});
  await Bun.sleep(2500);writeFileSync(flag,"");
  const result=await first;
  expect(count(result.output,"(consent-pending)"),result.output).toBe(4);
 }finally{rmSync(flag,{force:true});rmSync(c.home,{recursive:true,force:true});}
},40_000);

test("a consent granted while the shim waits leads to a normal start at the next quiet look, reported once and never looked at again",async()=>{
 const b=box("granted","Darwin",true),granted=join(b.home,"granted");
 try{
  launcher(b,`if [ -f ${granted} ]; then printf '{"version":1,"pid":%s,"phase":"running"}' $$ > ${join(b.entry,"state.json")}; exec sleep 60; fi\nexec sleep 60`);runtime(b,"exit 1");
  const pending=run(b,10_000,{SEMIO_BOOT_WATCHDOG_SECONDS:"1",SEMIO_BOOT_CONSENT_RECHECK_SECONDS:"3",SEMIO_BOOT_HUNG_RECHECK_SECONDS:"600"});
  await Bun.sleep(2500);
  expect(JSON.parse(readFileSync(join(b.entry,"state.json"),"utf8")).phase).toBe("consent-pending");
  writeFileSync(granted,"");
  const result=await pending;
  expect(count(result.output,"(consent-pending)"),result.output).toBe(2);
  expect(result.output).not.toContain("start-hung");
  expect(result.calls.filter(line=>line.startsWith("launcher ")),result.output).toHaveLength(2);
  expect(result.calls.filter(line=>!line.startsWith("launcher ")),result.output).toEqual([]);
  const state=JSON.parse(readFileSync(join(b.entry,"state.json"),"utf8"));
  expect(state.phase).toBe("running");expect(state.pid).not.toBe(result.pid);
 }finally{rmSync(b.home,{recursive:true,force:true});}
},30_000);
