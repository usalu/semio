import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { SCRIPT_PROCESS_INVOCATION_ENV, createScriptProcessEnvelope, receiveOrOpenScriptProcessInvocationV1, receiveScriptProcessInvocation, readScriptProcessEnvelope, scriptInvocationEnvironment, withScriptProcessEnvelope } from "../../🟦️.ts";
import { readScriptPolicy } from "../../../🟦️.ts";

const bare=():Record<string,string|undefined>=>{const {[SCRIPT_PROCESS_INVOCATION_ENV]:_,...rest}=process.env;return rest;};

test("a script launched by path without any parent opens a root birth that hands the envelope on to its children",async()=>{
 const handed=await receiveOrOpenScriptProcessInvocationV1({},"launched-by-path",async invocation=>scriptInvocationEnvironment(invocation,{}));
 const envelope=readScriptProcessEnvelope(JSON.parse(handed[SCRIPT_PROCESS_INVOCATION_ENV]!),Date.now());
 expect(envelope.policy.owner).toBe("launched-by-path");
 expect(envelope.policy.maximumElapsedMilliseconds).toBe(0);
 expect(envelope.deadlineEpochMilliseconds).toBeNull();
});

test("a script launched under a parent still receives that parent's envelope and refuses a missing one when received directly",async()=>{
 const parent=createScriptProcessEnvelope(readScriptPolicy({version:1,owner:"official-parent",maximumElapsedMilliseconds:0}),{},Date.now());
 const prior=process.env[SCRIPT_PROCESS_INVOCATION_ENV];
 try{
  const environment={...process.env,[SCRIPT_PROCESS_INVOCATION_ENV]:JSON.stringify(parent)};
  process.env[SCRIPT_PROCESS_INVOCATION_ENV]=environment[SCRIPT_PROCESS_INVOCATION_ENV];
  const owner=await withScriptProcessEnvelope(parent,async()=>receiveOrOpenScriptProcessInvocationV1(environment,"ignored",async invocation=>JSON.parse(scriptInvocationEnvironment(invocation,{})[SCRIPT_PROCESS_INVOCATION_ENV]!).policy.owner));
  expect(owner).toBe("official-parent");
 }finally{if(prior===undefined)delete process.env[SCRIPT_PROCESS_INVOCATION_ENV];else process.env[SCRIPT_PROCESS_INVOCATION_ENV]=prior;}
 await expect(receiveScriptProcessInvocation({},async()=>true)).rejects.toThrow("Original parent");
});

test("a real bare process started on a script path runs through the opened birth instead of refusing",()=>{
 const module=fileURLToPath(new URL("../../🟦️.ts",import.meta.url)),source=`import {SCRIPT_PROCESS_INVOCATION_ENV as E,receiveOrOpenScriptProcessInvocationV1 as open,scriptInvocationEnvironment as hand} from ${JSON.stringify(module)};await open(process.env,"bare-launch",async invocation=>{process.stdout.write(JSON.parse(hand(invocation,{})[E]!).policy.owner);});`;
 const run=spawnSync(process.execPath,["--eval",source],{env:bare(),encoding:"utf8"});
 expect(run.stderr).toBe("");
 expect(run.stdout).toBe("bare-launch");
 expect(run.status).toBe(0);
});
