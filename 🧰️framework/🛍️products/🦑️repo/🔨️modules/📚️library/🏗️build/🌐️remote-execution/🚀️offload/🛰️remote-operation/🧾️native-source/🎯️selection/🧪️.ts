import {expect,test} from "bun:test";
import Ajv from "ajv";
import {chmodSync,closeSync,mkdirSync,mkdtempSync,openSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {tmpdir} from "node:os";
import {spawnSync} from "node:child_process";
import {requireTestToolV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {selectedNativeSourceWorkerV1} from "./🧵️.ts";
import {refuseBuildV1} from "../../../../../📖️texts/🟦️.ts";
import {snapshotCaptureV1,snapshotRunV1} from "../../../../../📸️snapshot/🟦️.ts";
import {snapshotTestRepoV1} from "../../../../../📸️snapshot/🧪️tests/🚪️gate/🟦️.ts";
import {withSnapshotSourceFileReaderV1} from "../../../../../📸️snapshot/🧮️digest/📁️files/🟦️.ts";
import {readTestFilePolicyV1,TEST_FILE_TOOL_FILES_V1} from "../../../../../🔬️test-file/🟦️.ts";
import fixture from "./🧫️.json" with {type:"json"};
import law from "./🧬️observation.json" with {type:"json"};
import suiteTable from "../../../../../🗂️suites/🔣️.json" with {type:"json"};

test("held manifest worker is responsive, checked, and cancellable",async()=>{
 const dir=mkdtempSync(join(tmpdir(),"source-thread-")),path=join(dir,"manifest"),worker=join(import.meta.dir,"🧪️worker.ts");writeFileSync(path,fixture.input);const manifest=openSync(path,"r");
 const input={root:dir,cwd:dir,file:"ok",manifest,receipt:{} as never};
 try{
  let ticks=0;const timer=setInterval(()=>ticks++,10);const value=await selectedNativeSourceWorkerV1(input,undefined,worker);clearInterval(timer);
  const oracle=spawnSync(requireTestToolV1("python"),["-I","-c","import hashlib,sys;print(hashlib.sha256(open(sys.argv[1],\"rb\").read()).hexdigest())",path],{encoding:"utf8"});expect(oracle.status).toBe(0);expect(value.digest).toBe(oracle.stdout.trim());expect(ticks).toBeGreaterThan(1);
  await expect(selectedNativeSourceWorkerV1(input)).rejects.toThrow();
  await expect(selectedNativeSourceWorkerV1({...input,file:"invalid"},undefined,worker)).rejects.toThrow();
  await expect(selectedNativeSourceWorkerV1({...input,file:"error"},undefined,worker)).rejects.toThrow();
  const controller=new AbortController(),pending=selectedNativeSourceWorkerV1(input,controller.signal,worker);setTimeout(()=>controller.abort(),20);await expect(pending).rejects.toThrow();
 }finally{closeSync(manifest);rmSync(dir,{recursive:true,force:true});}
});


test("held Cargo observation borrows one bounded batch and stops without a verdict",async()=>{
 const dir=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"source-observe-")),path=join(dir,"manifest"),worker=join(import.meta.dir,"🧪️worker.ts");
 writeFileSync(path,fixture.input);const manifest=openSync(path,"r"),validate=new Ajv().compile(law);
 const input={root:dir,cwd:dir,file:"observe-physical",manifest,receipt:{} as never},digest="b".repeat(64);
 try{
  for(const vector of fixture.observations){
   expect(validate({version:1,paths:vector.paths}),vector.id).toBe(vector.valid);
   let calls=0;
   const pending=selectedNativeSourceWorkerV1({...input,file:"observe-"+vector.id},undefined,worker,async(root,paths)=>{
    calls++;expect(root).toBe(dir);expect(paths).toEqual(vector.paths);
    return paths.map(()=>({sha256:digest,executable:false}));
   });
   if(vector.valid)expect((await pending).digest).toBe(digest);
   else await expect(pending).rejects.toThrow();
   expect(calls).toBe(Number(vector.valid));
  }
  expect((await selectedNativeSourceWorkerV1(input,undefined,worker,async()=>undefined)).digest).toBe("a".repeat(64));
  const controller=new AbortController();let retired=false;
  const pending=selectedNativeSourceWorkerV1(input,controller.signal,worker,async(_,__,signal)=>{
   queueMicrotask(()=>controller.abort(refuseBuildV1("failed","remote-execution.cancel-held-batch")));
   await new Promise<void>(resolve=>signal.addEventListener("abort",()=>setTimeout(resolve,10),{once:true}));
   retired=true;signal.throwIfAborted();return undefined;
  });
  await expect(pending).rejects.toThrow("cancel held batch");expect(retired).toBe(true);
 }finally{closeSync(manifest);rmSync(dir,{recursive:true,force:true});}
});


test.skipIf(!process.env.SEMIO_TEST_INVENTORY_REPO)("physical held Cargo package uses the admitted Rust observation without changing the portable receipt",async()=>{
 const dir=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"source-batch-physical-")),root=join(dir,"root"),base=join(dir,"snapshot"),{crate,test:fileName,contents,helper,helperContents}=fixture.native;
 try{
  const file=crate+"/"+fileName,tool=crate+"/"+helper;
  const files={
   "Cargo.toml":`[workspace]\nresolver = "2"\nmembers = [${JSON.stringify(crate)}]\n`,
   [crate+"/Cargo.toml"]:'[package]\nname="native-probe"\nversion="0.1.0"\nedition="2021"\n',
   [crate+"/src/lib.rs"]:"pub fn witness() {}\n",[file]:contents,[tool]:helperContents,
  };
  const rules=readTestFilePolicyV1(),table=rules.tables[0]!;
  const authored={...files,[TEST_FILE_TOOL_FILES_V1.policy]:JSON.stringify({...rules,tables:[table]}),[table.table]:JSON.stringify({version:1,suites:[suiteTable.suites[0]],codeSuites:[],helpers:[]})};
  for(const [name,value] of Object.entries(authored)){
   const path=join(root,name);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,value);
  }
  if(process.platform!=="win32")chmodSync(join(root,tool),0o755);
  const receipt=await snapshotCaptureV1({root,lane:"fixture"},{base,heavyMembers:[],link:async()=>{},sleep:async()=>{}});
  const manifest=openSync(join(base,"fixture.manifest.json"),"r");
  try{
   const input={root:receipt.snapshotRoot,cwd:receipt.snapshotRoot,file,manifest,receipt};
   const retained=await selectedNativeSourceWorkerV1(input);
   const python=spawnSync(requireTestToolV1("python"),["-I","-c",`import hashlib,json,sys
from pathlib import Path
v=json.load(sys.stdin)
base=Path(v["root"])
rows=[[p,hashlib.sha256((base/p).read_bytes()).hexdigest()] for p in sorted(v["paths"],key=str.encode)]
print(hashlib.sha256(json.dumps(rows,ensure_ascii=False,separators=(",",":")).encode()).hexdigest())`],{input:JSON.stringify({root,paths:Object.keys(files)}),encoding:"utf8"});
   expect(python.status,python.stderr).toBe(0);expect(retained.digest).toBe(python.stdout.trim());
   const environment={...process.env,SEMIO_TOOL_SOURCE_SNAPSHOT:process.env.SEMIO_TEST_INVENTORY_REPO,SEMIO_ADMITTED_SOURCE_FILE_OBSERVATION_V2:"1"};
   await withSnapshotSourceFileReaderV1(environment,"snapshot:held-cargo-source",async read=>{
    expect(read).toBeDefined();let count=0;
    const observe:NonNullable<typeof read>=async(...args)=>{count++;const observed=await read!(...args);expect(observed?.filter(Boolean)).toHaveLength(retained.files);return observed;};
    expect(await selectedNativeSourceWorkerV1(input,undefined,undefined,observe)).toEqual(retained);expect(count).toBe(1);
    if(process.platform!=="win32"){
     chmodSync(join(receipt.snapshotRoot,tool),0o644);
     await expect(selectedNativeSourceWorkerV1(input,undefined,undefined,observe)).rejects.toThrow("Cargo source mode differs from held cut");
     expect(count).toBe(2);
     chmodSync(join(receipt.snapshotRoot,tool),0o755);
    }
   });
   const entry=join(root,"entry.mjs"),artifacts=join(dir,"artifacts"),token="c".repeat(32);
   mkdirSync(artifacts);
   writeFileSync(entry,`import {writeFileSync} from "node:fs";
import {join} from "node:path";
import {createHash} from "node:crypto";
import { refuseBuildV1 } from "../../../../../📖️texts/🟦️.ts";
const {token}=JSON.parse(process.env.SEMIO_SNAPSHOT_TERMINAL_REQUEST);
const result=JSON.stringify({status:"passed",files:[{file:${JSON.stringify(file)},mode:"cargo",status:"passed",pass:1,fail:0}]});
writeFileSync(process.env.SEMIO_TEST_FILE_RESULT,result);
writeFileSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR,"snapshot-child-"+token+".json"),JSON.stringify({version:1,token,snapshotDigest:process.env.SEMIO_SOURCE_SNAPSHOT,resultSha256:createHash("sha256").update(result).digest("hex")}));`);
   const request={root,cwd:root,operation:["test-file"],mode:"root" as const,entry,arguments:["repo","test-file","--json",file],lane:"owner",
    environment:{...environment,SEMIO_LANGUAGE:"en",SEMIO_SOURCE_SNAPSHOT:undefined,SEMIO_TEST_ARTIFACT_DIR:artifacts,SEMIO_TEST_FILE_RESULT:join(artifacts,"result.json"),
     SEMIO_SNAPSHOT_TERMINAL_REQUEST:JSON.stringify({version:1,token,scope:"held"}),
     SEMIO_NATIVE_SOURCE_REQUEST:JSON.stringify({version:1,source:retained,platform:process.platform,arch:process.arch})}};
   expect((await snapshotRunV1(request,{base,heavyMembers:[],repoCommand:snapshotTestRepoV1,link:async()=>{},sleep:async()=>{},notice:()=>{}})).kind).toBe("spawned");
   const evidence=JSON.parse(readFileSync(join(artifacts,"snapshot-native-"+token+".json"),"utf8"));
   expect(evidence.source).toEqual(retained);expect(evidence.terminal.token).toBe(token);
  }finally{closeSync(manifest);}
 }finally{rmSync(dir,{recursive:true,force:true});}
});
