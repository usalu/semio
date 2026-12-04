import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {appendFile,chmod,cp,mkdir,mkdtemp,readFile,rm,stat,writeFile} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const ticket=process.env.SEMIO_PROOF_TICKET??dirname(fileURLToPath(import.meta.url)),workspace=resolve(ticket,"../../../../../../..");
const owner=resolve(process.argv[2]??join(workspace,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot"));
const load=path=>import(pathToFileURL(join(owner,path)).href);
const {snapshotCaptureV1,snapshotObservedFilesV1,readSnapshotPolicyV1}=await load("🟦️.ts");
const {snapshotCutV1,snapshotHoldCutV1,snapshotJudgeV1,snapshotRecordUsedV1}=await load("🧊️frozen/🟦️.ts");
const {snapshotAcquireV1}=await load("⏩️advance/🟦️.ts");
const {storeGateV1}=await import(pathToFileURL(join(owner,"../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts")).href);
const limits=readSnapshotPolicyV1(),reports=[];
const observation=JSON.parse(await readFile(join(owner,"../📥️source/🔬️observation/🔣️.json"),"utf8")).definitions.Worker.const.environment;
const baseline=process.argv.includes("--baseline");
const scratch=await mkdtemp(join(ticket,"🗑️generated","p-"));
try{
 for(const [name,binary] of [["typescript",undefined],...(process.argv[3]&&!process.argv[3].startsWith("--")?[["native",resolve(process.argv[3])]]:[])]){
  if(binary){process.env.SEMIO_TOOL_SOURCE_SNAPSHOT=binary;process.env[observation]="1";}
  else{delete process.env.SEMIO_TOOL_SOURCE_SNAPSHOT;delete process.env[observation];}
  const place=join(scratch,name==="native"?"n":"t"),root=join(place,"w"),base=join(place,"m","s"),file="run.sh",source=join(root,file),wholeUsed=join(place,"none"),used=join(place,"used");
  const options={base,heavyMembers:[],link:async()=>{},sleep:async()=>{},clone:(from,to)=>cp(from,to,{recursive:true,dereference:false,verbatimSymlinks:true,preserveTimestamps:true})};
  await mkdir(root,{recursive:true});await writeFile(source,"#!/bin/sh\nexit 0\n");await chmod(source,0o644);
  const first=await snapshotCaptureV1({root,lane:"listing"},options);
  const journalOptions={...options,base:join(place,"j","s"),store:join(place,"store")},journalRequest={root,lane:"journal",mode:"root",base:journalOptions.base,build:true};
  const segment=join(journalOptions.store,"v1","origins","g1-test","segments","000000000001.jsonl");
  await mkdir(dirname(segment),{recursive:true});
  assert.equal(await storeGateV1.settle(journalOptions.store),"ok");
  await writeFile(segment,JSON.stringify({version:1,hlc:"1-000000-g1-test",operation:"delete",path:"seed"})+"\n");
  const start=await snapshotAcquireV1(journalRequest,journalOptions,limits);
  const before=await stat(source,{bigint:true});
  await chmod(source,0o645);
  const after=await stat(source,{bigint:true});
  assert.deepEqual([after.ino,after.size,after.mtimeNs],[before.ino,before.size,before.mtimeNs]);
  const observed=await snapshotObservedFilesV1(root,[],limits);
  if(binary)assert.equal(typeof observed.get(file),"string");
  snapshotRecordUsedV1({SEMIO_SOURCE_SNAPSHOT_USED:used},[file]);
  const reference=snapshotHoldCutV1(join(base,"listing."+limits.storage.manifestFile));
  const verdict={liveRoot:root,snapshotRoot:first.snapshotRoot,adopted:new Map(),readCut:()=>snapshotCutV1(base,"listing",limits),reference,heavyMembers:[]};
  let whole,recorded;
  try{
   whole=await snapshotJudgeV1({...verdict,usedFile:wholeUsed},limits);
   recorded=await snapshotJudgeV1({...verdict,usedFile:used},limits);
  }finally{reference.close();}
  const second=await snapshotCaptureV1({root,lane:"listing"},options);
  const payload=await readFile(source);
  await appendFile(segment,JSON.stringify({version:1,hlc:Date.now()+"-000000-g1-test",operation:"put",path:file,sha256:createHash("sha256").update(payload).digest("hex"),bytes:payload.length,executable:true})+"\n");
  const advanced=await snapshotAcquireV1(journalRequest,journalOptions,limits);
  const executable=async path=>process.platform!=="win32"&&((await stat(path)).mode&0o111)!==0;
  const report={name,whole:whole.kind,recorded:recorded.kind,listingCopied:second.copied,listingChangedDigest:first.digest!==second.digest,listingExecutable:await executable(join(second.snapshotRoot,file)),journalVia:advanced.via,journalAdvanced:start.generation!==advanced.generation,journalChangedDigest:start.digest!==advanced.digest,journalExecutable:await executable(join(advanced.snapshotRoot,file))};
  reports.push(report);console.log(JSON.stringify(report));
 }
 if(process.platform!=="win32")for(const report of reports)assert.deepEqual(report,baseline
  ?{name:report.name,whole:"valid",recorded:"valid",listingCopied:0,listingChangedDigest:false,listingExecutable:false,journalVia:"journal",journalAdvanced:false,journalChangedDigest:false,journalExecutable:false}
  :{name:report.name,whole:"void",recorded:"void",listingCopied:1,listingChangedDigest:true,listingExecutable:true,journalVia:"journal",journalAdvanced:true,journalChangedDigest:true,journalExecutable:true});
}finally{await rm(scratch,{recursive:true,force:true});}
