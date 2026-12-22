import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {spawnSync} from "node:child_process";
import {chmodSync,closeSync,mkdtempSync,openSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import policy from "../../../🧬️schema/🔣️.json" with {type:"json"};
import {sourceClosureLoaderV1} from "../../🟦️.ts";
import {capturedCommandLineFitsV1,capturedLoaderArgumentsV1,capturedLoaderTransportHoldsV1} from "../🟨️.mjs";
import fixture from "./🔣️.json" with {type:"json"};
import{manifestOfFilesV1}from"../../../🧪️tests/🗃️contents/🟦️.ts";

const sha=(text:string)=>createHash("sha256").update(text).digest("hex"),buildSourceClosureStreamLoaderV1=sourceClosureLoaderV1(true),loader=sha(buildSourceClosureStreamLoaderV1);

test("the loader file authenticates itself by its name and retains stdin, Original and exact operands and retains stdin, Original and exact operands",()=>{
 const workspace=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"closure-launch-"));
 const stdin=fixture.stdin,source='import {readFileSync} from "node:fs";export async function runCapturedBuildSourceV1(args,proof){proof.recheck();console.log(JSON.stringify({args,stdin:readFileSync(0,"utf8"),loader:proof.loaderSha256,original:JSON.parse(process.env.SEMIO_SCRIPT_PROCESS_INVOCATION).policy.owner}));}';
 const made=manifestOfFilesV1(join(workspace,"contents"),workspace,"entry.ts",{"entry.ts":source}),snapshot=made.text;
 const args=[...fixture.arguments,fixture.longArgument.unit.repeat(fixture.longArgument.repeat)],argv=capturedLoaderArgumentsV1(buildSourceClosureStreamLoaderV1,[sha(snapshot),...args],join(workspace,"loaders"));
 const snapshotFile=join(workspace,"snapshot.json");
 writeFileSync(join(workspace,"entry.ts"),source,{flag:"wx",mode:0o600});
 writeFileSync(snapshotFile,snapshot,{flag:"wx",mode:0o600});
 const run=(argv:readonly string[],deadline:number)=>{
  const descriptor=openSync(snapshotFile,"r");
  try{return spawnSync(process.execPath,argv,{cwd:workspace,input:stdin,encoding:"utf8",stdio:["pipe","pipe","pipe",descriptor],env:{...process.env,...made.environment,BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0",SEMIO_SCRIPT_PROCESS_INVOCATION:JSON.stringify({policy:{owner:fixture.owner},deadlineEpochMilliseconds:deadline})}});}
  finally{closeSync(descriptor);}
 };
 try{
  const success=run(argv,Date.now()+10000);
  expect(success.status,success.stderr).toBe(0);
  expect(JSON.parse(success.stdout)).toEqual({args,stdin,loader,original:fixture.owner});
  const file=argv[0]!;
  expect(readFileSync(file,"utf8")).toBe(buildSourceClosureStreamLoaderV1);
  expect(file.endsWith(loader+".loader.js")).toBe(true);
  chmodSync(file,0o600);
  writeFileSync(file,buildSourceClosureStreamLoaderV1+"\n//");
  const refused=run(argv,Date.now()+10000);
  expect(refused.status).not.toBe(0);
  expect(refused.stdout).toBe("");
  expect(refused.stderr).toContain("Captured loader digest changed");
  const regenerated=capturedLoaderArgumentsV1(buildSourceClosureStreamLoaderV1,[sha(snapshot),...args],join(workspace,"loaders"));
  expect(regenerated).toEqual(argv);
  const expired=run(regenerated,Date.now()-1);
  expect(expired.status).not.toBe(0);
  expect(expired.stdout).toBe("");
  expect(expired.stderr).toContain("Original immutable implementation deadline exhausted");
 }finally{rmSync(workspace,{recursive:true,force:true});}
});

test("a loader beyond the command line bound still launches within it",()=>{
 const workspace=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"closure-launch-large-")),bound=32767,large=buildSourceClosureStreamLoaderV1+"\n//"+"x".repeat(bound*2);
 try{
  const argv=capturedLoaderArgumentsV1(large,[sha("snapshot"),"operand"],join(workspace,"loaders"));
  expect(Buffer.byteLength(large)).toBeGreaterThan(bound);
  expect(capturedCommandLineFitsV1(process.execPath,argv,bound)).toBe(true);
  expect(argv.slice(1)).toEqual([sha("snapshot"),"operand"]);
  expect(readFileSync(argv[0]!,"utf8")).toBe(large);
  const run=spawnSync(process.execPath,argv,{cwd:workspace,encoding:"utf8"});
  expect(run.stderr.split("\n").filter(line=>line.startsWith("error:")).join("\n")).not.toMatch(/Captured loader digest changed|Actual immutable loader file required/u);
 }finally{rmSync(workspace,{recursive:true,force:true});}
});

test("only a loader of the file transport is launched",()=>{
 expect(capturedLoaderTransportHoldsV1(buildSourceClosureStreamLoaderV1)).toBe(true);
 expect(capturedLoaderTransportHoldsV1(fixture.evaluatedTransportLoader)).toBe(false);
 expect(capturedLoaderTransportHoldsV1(undefined)).toBe(false);
});
