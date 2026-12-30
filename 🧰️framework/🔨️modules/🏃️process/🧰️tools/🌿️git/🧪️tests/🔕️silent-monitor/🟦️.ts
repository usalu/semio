/** 🔕️ Law by behaviour alone, so the same bytes are red on a text without the rule: with a file monitor that takes every question and never answers, the tools still get their answer from git and never ask it.
 * @see ../../🔕️monitor/🟦️.ts */
import {afterAll,beforeAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {devNull,tmpdir} from "node:os";
import {join} from "node:path";
import {routeRegisteredCommandV1} from "../../../🔌️funnel/🟦️.ts";
import {runToolSyncV1,runToolV1,startToolV1} from "../../../🏃️run/🟦️.ts";
import {gitOutputSyncV1} from "../../🟦️.ts";
import {testFileIncludingCratesV1} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🟦️.ts";
import {stageCloneIndexV1} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🐑️clone/🟦️.ts";
import {trackedFilesV1} from "../../../../📦️artifacts/🏗️native-build/📏️path-envelope/📐️budget/🟦️.ts";

for(const name of Object.keys(process.env))if(/^GIT_(?:CONFIG_|OPTIONAL_LOCKS|DIR$|WORK_TREE$)/u.test(name))delete process.env[name];
const LIMIT=4000,scratch=realpathSync(mkdtempSync(join(tmpdir(),"silent-monitor-"))),root=join(scratch,"w"),asked=join(scratch,"asked"),outer={...process.env,GIT_CONFIG_GLOBAL:devNull,GIT_CONFIG_NOSYSTEM:"1"};
beforeAll(()=>{
 mkdirSync(join(root,"c/src"),{recursive:true});writeFileSync(join(root,"c/Cargo.toml"),'[package]\nname="c"\n');writeFileSync(join(root,"c/src/lib.rs"),'const X:&str=include_str!("../data/x.json");\n');
 const hook=join(scratch,"hook.sh");writeFileSync(hook,'#!/bin/sh\necho asked >> "'+asked+'"\nexec sleep 15\n');chmodSync(hook,0o755);
 for(const args of [["init","-q","."],["add","."],["-c","user.name=t","-c","user.email=t@t.invalid","commit","-qm","t"],["config","core.fsmonitor",hook]]){const run=spawnSync("git",args,{cwd:root,env:outer,encoding:"utf8"});expect(run.status,run.stderr).toBe(0);}
});
afterAll(()=>rmSync(scratch,{recursive:true,force:true}));
const FILES=["c/Cargo.toml","c/src/lib.rs"],list=["ls-files","-z"],split=(text:string|undefined)=>(text??"").split("\0").filter(Boolean);
/** 🧭️ Every way our code starts git on a checkout, each with a limit so that a hang is a red and not a hang. */
const ways:Readonly<Record<string,()=>Promise<unknown>|unknown>>={
 "the synchronous tool run":()=>split(runToolSyncV1("git",list,{cwd:root,encoding:"utf8",timeout:LIMIT}).stdout),
 "the one-line question":()=>split(gitOutputSyncV1(list,{cwd:root,timeout:LIMIT})),
 "the asynchronous tool run":async()=>split((await runToolV1("git",list,{cwd:root,capture:true,check:false,timeout:LIMIT})).stdout),
 "the started process":()=>new Promise(done=>{const child=startToolV1("git",list,{cwd:root,timeout:LIMIT,stdio:["ignore","pipe","ignore"]}),chunks:Buffer[]=[];child.stdout.on("data",(chunk:Buffer)=>chunks.push(chunk));child.on("close",()=>done(split(Buffer.concat(chunks).toString("utf8"))));}),
 "the funnel of owned commands":()=>{const routed=routeRegisteredCommandV1("git",list,root);return split(spawnSync(routed.command,[...routed.arguments],{cwd:root,env:routed.environment as NodeJS.ProcessEnv,encoding:"utf8",timeout:LIMIT}).stdout);},
};
for(const [name,ask] of Object.entries(ways))test(name+" gets its answer and asks no monitor",async()=>{rmSync(asked,{force:true});expect(await ask()).toEqual(FILES);expect(existsSync(asked)).toBe(false);},20_000);

test("the files a new test copy is cloned from are listed without the monitor",async()=>{rmSync(asked,{force:true});const index=await stageCloneIndexV1(root,["c"],["node_modules"],[],AbortSignal.timeout(LIMIT));expect(index?.tracked).toEqual(FILES);expect(existsSync(asked)).toBe(false);},20_000);
test("the search for crates that take a file in asks no monitor",()=>{rmSync(asked,{force:true});const live=process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;delete process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;try{testFileIncludingCratesV1(root,"c/data/x.json");}finally{if(live!==undefined)process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT=live;}expect(existsSync(asked)).toBe(false);},45_000);
test("the tracked files of a path budget are listed without the monitor",()=>{rmSync(asked,{force:true});expect([...trackedFilesV1(root)].sort()).toEqual(FILES);expect(existsSync(asked)).toBe(false);},60_000);
