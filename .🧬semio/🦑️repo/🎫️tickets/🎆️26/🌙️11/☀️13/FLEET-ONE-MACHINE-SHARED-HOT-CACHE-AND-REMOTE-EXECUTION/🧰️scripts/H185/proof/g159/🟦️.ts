/** ⌨️ Contract: `repo scheduler run <operation…>` runs one repo operation through the real file store: the key is the canonical operation (a second identical call shares the run), the command is `repo <operation…>`, the answer is one verdict line in the chosen language, a failing operation is answered once (never retried) and an empty operation is refused in both languages.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createFileSchedulerStoreV1} from "../g156/🟦️.ts";
import {runSchedulerCliV1} from "../g154/🟦️.ts";
import {SCHEDULER_POLICY_V1} from "../g163/🟦️.ts";

const open=()=>{const directory=mkdtempSync(join(tmpdir(),"queue-run-")),policy={...SCHEDULER_POLICY_V1,pollMs:5,heartbeatTimeoutMs:60000,maxConcurrent:1};return{directory,store:createFileSchedulerStoreV1(directory,policy as never,{host:()=>({budgetMegabytes:100000})}),dispose:()=>rmSync(directory,{recursive:true,force:true})};};
const limited=(kind:"ok"|"failed",seen:string[])=>(async(job:{command:string;args:readonly string[];job:string})=>{seen.push([job.command,...job.args].join(" "));return{kind,enforcement:"fake" as const,limitMegabytes:2048,peakMegabytes:10,exitCode:kind==="ok"?0:3,signal:null,durationMilliseconds:5};}) as never;

test("an operation runs as `repo <operation>` under its canonical key and ends in one verdict line",async()=>{
 const t=open(),seen:string[]=[],lines:string[]=[];
 try{
  expect(await runSchedulerCliV1("/w",["run","test","  core:build","--lang=en"],{...process.env,SEMIO_LANGUAGE:"en"},line=>lines.push(line),{store:t.store,limited:limited("ok",seen)})).toBe(0);
  expect(seen).toEqual(["repo test core:build"]);
  expect(lines.at(-1)).toMatch(/^OK repo test core:build: waited \d+ s, ran \d+ s, 1 attempt\(s\)$/u);
  expect((await t.store.snapshot()).finished.at(-1)!.key).toBe("repo test core:build");
 }finally{t.dispose();}
});

test("a failing operation is answered once, in German on request, and an empty operation is refused in both languages",async()=>{
 const t=open(),seen:string[]=[],lines:string[]=[];
 try{
  expect(await runSchedulerCliV1("/w",["run","typecheck","--lang=de"],{...process.env,SEMIO_LANGUAGE:"de"},line=>lines.push(line),{store:t.store,limited:limited("failed",seen)})).toBe(1);
  expect(seen.length).toBe(1);expect(lines.at(-1)).toMatch(/^FAILED repo typecheck: gewartet \d+ s, gelaufen \d+ s, 1 Versuch\(e\)$/u);
  await expect(runSchedulerCliV1("/w",["run","--lang=en"],{SEMIO_LANGUAGE:"en"},()=>undefined,{store:t.store})).rejects.toThrow(/needs an operation[\s\S]*braucht eine Operation/u);
 }finally{t.dispose();}
});
