import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {spawnSync} from "node:child_process";
import {closeSync,mkdtempSync,openSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {deflateRawSync} from "node:zlib";
import policy from "../../../🧬️schema/🔣️.json" with {type:"json"};
import {sourceClosureLoaderV1} from "../../🟦️.ts";
import {capturedLoaderArgumentsV1} from "../🟨️.mjs";
import fixture from "./🔣️.json" with {type:"json"};

const sha=(text:string)=>createHash("sha256").update(text).digest("hex"),buildSourceClosureStreamLoaderV1=sourceClosureLoaderV1(true),loader=sha(buildSourceClosureStreamLoaderV1);

test("the portable bootstrap authenticates the evaluated loader and retains stdin, Original and exact operands",()=>{
 const workspace=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"closure-launch-"));
 const stdin=fixture.stdin,source='import {readFileSync} from "node:fs";export async function runCapturedBuildSourceV1(args,proof){proof.recheck();console.log(JSON.stringify({args,stdin:readFileSync(0,"utf8"),loader:proof.loaderSha256,original:JSON.parse(process.env.SEMIO_SCRIPT_PROCESS_INVOCATION).policy.owner}));}';
 const snapshot=JSON.stringify({version:1,root:workspace,entry:"entry.ts",files:[{path:"entry.ts",sha256:sha(source),base64:Buffer.from(source).toString("base64"),imports:{}}]});
 const args=[...fixture.arguments,fixture.longArgument.unit.repeat(fixture.longArgument.repeat)],argv=capturedLoaderArgumentsV1(buildSourceClosureStreamLoaderV1,[sha(snapshot),...args]);
 const snapshotFile=join(workspace,"snapshot.json");
 writeFileSync(join(workspace,"entry.ts"),source,{flag:"wx",mode:0o600});
 writeFileSync(snapshotFile,snapshot,{flag:"wx",mode:0o600});
 const run=(argv:readonly string[],deadline:number)=>{
  const descriptor=openSync(snapshotFile,"r");
  try{return spawnSync(process.execPath,argv,{cwd:workspace,input:stdin,encoding:"utf8",stdio:["pipe","pipe","pipe",descriptor],env:{...process.env,BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0",SEMIO_SCRIPT_PROCESS_INVOCATION:JSON.stringify({policy:{owner:fixture.owner},deadlineEpochMilliseconds:deadline})}});}
  finally{closeSync(descriptor);}
 };
 try{
  const success=run(argv,Date.now()+10000);
  expect(success.status,success.stderr).toBe(0);
  expect(JSON.parse(success.stdout)).toEqual({args,stdin,loader,original:fixture.owner});
  const tampered=[...argv];
  tampered[1]=tampered[1]!.replace(loader,"0".repeat(64));
  const refused=run(tampered,Date.now()+10000);
  expect(refused.status).not.toBe(0);
  expect(refused.stdout).toBe("");
  expect(refused.stderr).toContain("Captured loader digest changed");
  const expired=run(argv,Date.now()-1);
  expect(expired.status).not.toBe(0);
  expect(expired.stdout).toBe("");
  expect(expired.stderr).toContain("Original immutable implementation deadline exhausted");
  const oversized="x".repeat(policy.definitions.Policy.const.maximumLoaderBytes+1);
  const inflated=[...argv];
  inflated[1]=inflated[1]!.replace(/Buffer\.from\('[^']+','base64'\)/u,`Buffer.from('${deflateRawSync(oversized).toString("base64")}','base64')`);
  const beyondBound=run(inflated,Date.now()+10000);
  expect(beyondBound.status).not.toBe(0);
  expect(beyondBound.stdout).toBe("");
  expect(beyondBound.stderr).not.toContain("Captured loader digest changed");
  expect(()=>capturedLoaderArgumentsV1(oversized,[])).toThrow("Bounded UTF-8 captured loader required");
 }finally{rmSync(workspace,{recursive:true,force:true});}
});
