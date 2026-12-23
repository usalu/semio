/** 🧪️ Contract: a nested `repo` command of the native unit-hash collection runs in the checkout it is given (a worker service's own directory is no checkout), always has a language, and a failure names what the command said on its error output.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {chmodSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import cases from "./environment.json" with {type:"json"};
import tails from "./failure-tail.json" with {type:"json"};
import {collectNativeCargoV1,collectNativeOnceV1,nativeChildEnvironmentV1} from "../🟦️.ts";

test("the environment cases have the declared shape",()=>{
 expect(new Ajv().validate({type:"object",required:["cases"],properties:{cases:{type:"array",minItems:4,items:{type:"object",required:["name","environment","workspace","expected"]}}}},cases)).toBe(true);
});

for(const row of cases.cases)test(row.name,()=>expect(nativeChildEnvironmentV1(row.environment as NodeJS.ProcessEnv,row.workspace??undefined)).toEqual(row.expected));

test("a failing collection names the reason, not the stack trace behind it",async()=>{
 await expect(collectNativeCargoV1("/cache",{dryRun:true,needBytes:0,run:async()=>({code:75,stdout:"",stderr:"refused: installed drift\n    at /x/y.ts:1:2\n    at /x/z.ts:3:4\n"})})).rejects.toThrow(/installed drift(?![\s\S]*at \/x)/u);
});

test("a failing collection names the error output of the command",async()=>{
 await expect(collectNativeCargoV1("/cache",{dryRun:true,needBytes:0,run:async()=>({code:1,stdout:"",stderr:"No repository found: / lacks a package.json\n"})})).rejects.toThrow("No repository found");
});

const passing=new Ajv().compile({type:"object",required:["owner","command","stage"],properties:{stage:{enum:["running","complete"]}}});
const progressRow=(line:string):boolean=>line.startsWith("[script] {")&&passing(JSON.parse(line.slice("[script] ".length)));

for(const row of tails.cases)test(row.name,async()=>{
 const cargo=collectNativeCargoV1("/cache",{dryRun:true,needBytes:0,run:async()=>({code:1,stdout:row.stdout.join("\n"),stderr:row.stderr.join("\n")})});
 const once=collectNativeOnceV1("/cache",1,{run:async request=>{for(const line of row.stdout)request.onOutput(line,()=>{});for(const line of row.stderr)request.onReport(line);return{code:1};}});
 for(const message of await Promise.all([cargo,once].map(run=>run.then(()=>"",error=>String((error as Error).message))))){
  for(const said of row.said)expect(message).toContain(said);
  for(const line of row.silent)expect(message).not.toContain(line);
  expect(message.split(" | ").filter(progressRow)).toEqual([]);
  expect(message.length).toBeLessThanOrEqual(480);
 }
});

test.skipIf(process.platform==="win32")("the command runs in the given workspace with its language",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"native-env-")),binary=join(directory,"repo"),previous={binary:process.env.SEMIO_REPO_BINARY,language:process.env.SEMIO_LANGUAGE};
 try{
  writeFileSync(binary,'#!/bin/sh\necho "pwd=$(pwd -P)"\necho "language=$SEMIO_LANGUAGE"\necho "root=$SEMIO_WORKSPACE_ROOT"\necho "bytes=7"\n');chmodSync(binary,0o755);
  process.env.SEMIO_REPO_BINARY=binary;delete process.env.SEMIO_LANGUAGE;
  const lines:string[]=[];
  expect(await collectNativeCargoV1("/cache",{dryRun:true,needBytes:0,workspace:directory,write:line=>lines.push(line)})).toBe(7);
  expect(lines.some(line=>line.startsWith("pwd=")&&line.endsWith(directory.replace(/^\/private/u,"")))||lines.some(line=>line.startsWith("pwd=")&&line.includes("native-env-"))).toBe(true);
  expect(lines).toContain("language=en");
  expect(lines.some(line=>line.startsWith("root=")&&line.includes("native-env-"))).toBe(true);
 }finally{
  if(previous.binary===undefined)delete process.env.SEMIO_REPO_BINARY;else process.env.SEMIO_REPO_BINARY=previous.binary;
  if(previous.language===undefined)delete process.env.SEMIO_LANGUAGE;else process.env.SEMIO_LANGUAGE=previous.language;
  rmSync(directory,{recursive:true,force:true});
 }
});
