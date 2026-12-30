import assert from "node:assert/strict";
import {readFile,lstat,realpath,writeFile} from "node:fs/promises";
import {join,relative,resolve} from "node:path";
import {preparePersistentPhysicalLockV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {admitBeforeSiteRecoveryV1} from "./before-site-recovery-core";
import {readCompletedRepoRunV1,runRecordedRepoV1} from "./repo-recorded-child";
import {releaseRunId} from "./release-run-cut";

const [newLock,targetArgument,newCancellation,newEditor,selector,...extra]=process.argv.slice(2);
assert(newLock&&targetArgument&&newCancellation&&newEditor&&extra.length===0);
const runIds=[newLock,newCancellation,newEditor,...(selector?[selector]:[])];
for(const id of runIds)assert.match(id,releaseRunId);
assert.equal(new Set(runIds).size,runIds.length);
const root=await realpath(process.cwd()),ticket=await realpath(import.meta.dirname),generated=join(ticket,"🗑️generated"),target=await realpath(resolve(targetArgument)),scoped=relative(root,ticket);
assert(scoped&&!scoped.startsWith(".."));
const script=(name:string,...args:string[])=>["tools","exec","--light","bun","--",join(scoped,name),...args];
const compact=(args:readonly string[])=>new TextDecoder().decode(Buffer.from(["repo",...args].join(" ")).subarray(0,200),{stream:true});
const oldNative="20261229T172043198Z-23424-tuxxb7",oldPub="20261229T173708836Z-69015-exwg8d",oldSite="20261229T173944714Z-75099-boweyj",oldLock="20261229T170027467Z-79614-g16ilb";
const cancellation="20261229T170640824Z-94541-7tq3mu",editor="20261229T170539009Z-92612-7ovp9r",preparation="20261229T150327867Z-74312-shonnq",managed="20261229T152337311Z-21619-ydzyy9",tool="20261229T173232321Z-56557-uptq3e";
assert(![oldNative,oldPub,oldSite,oldLock,cancellation,editor,preparation,managed,tool].includes(newLock));
const oldSpecs=[
 [oldNative,script("wait-for-native-jack-release.ts",cancellation,editor,oldLock,preparation,managed),oldLock],
 [oldPub,script("wait-for-native-publication.ts",oldNative,tool,cancellation,editor,oldLock,preparation),oldNative],
 [oldSite,script("wait-for-native-site.ts",oldPub,target),"run.state"],
] as const;
const read=async(id:string,name:string)=>readFile(join(root,".cache/f/runs",id,name));
const previous=await Promise.all(oldSpecs.map(async([id,args,cause])=>{
 const recordBytes=await read(id,"run.json"),logBytes=await read(id,"output.log"),record=JSON.parse(recordBytes.toString()),log=logBytes.toString();
 assert.equal(record.id,id);assert.equal(record.command,compact(args));assert.equal(record.state,"failed");assert(Number.isSafeInteger(record.exitCode)&&record.exitCode>0);assert(log.includes(cause));assert(!/^Run \S+: output and log /mu.test(log),"Old chain launched a child");return {record,recordBytes,logBytes};
}));
const lockArgs=["stage","lock",join(scoped,"🗑️generated/lz")];
const oldLockBytes=await read(oldLock,"run.json"),oldLockRecord=JSON.parse(oldLockBytes.toString());
assert.equal(oldLockRecord.id,oldLock);assert.equal(oldLockRecord.command,compact(lockArgs));assert.equal(oldLockRecord.state,"failed");assert(Number.isSafeInteger(oldLockRecord.exitCode)&&oldLockRecord.exitCode>0);
const locked=await readCompletedRepoRunV1(root,newLock,lockArgs);
admitBeforeSiteRecoveryV1(previous.map(x=>x.record.state),locked.record.state,locked.record.exitCode);
const hold=preparePersistentPhysicalLockV1(join(generated,"jack-before-site-recovery.l")),stop=new AbortController(),interrupt=()=>stop.abort();
try{
 assert(hold.tryLock("exclusive"),"A recovery owner is active");process.once("SIGINT",interrupt);process.once("SIGTERM",interrupt);
 for(let i=0;i<oldSpecs.length;i++){assert((await read(oldSpecs[i]![0],"run.json")).equals(previous[i]!.recordBytes));assert((await read(oldSpecs[i]![0],"output.log")).equals(previous[i]!.logBytes))}
 assert((await read(oldLock,"run.json")).equals(oldLockBytes));
 assert.deepEqual(await readCompletedRepoRunV1(root,newLock,lockArgs),locked);
 const request=JSON.parse((await readFile(join(ticket,"jack-fresh-native-site-request.json"))).toString());const name=request.siteName;assert(typeof name==="string"&&/^[a-z][a-z0-9-]{0,15}$/u.test(name));
 for(const suffix of ["","-native-request.json","-observer.json","-handoff.json","-terminal.json","-observer.log","-export.json","-promotion"]){const path=join(generated,name+suffix);assert.equal(await lstat(path).catch((e:any)=>{if(e.code==="ENOENT")return null;throw e}),null,"Previous site output exists: "+path)}
 const receipt=join(generated,"jack-before-site-recovery.json");
 await assert.rejects(lstat(receipt),{code:"ENOENT"});
 hold.verify();
 const result=await runRecordedRepoV1(root,script("run-r2-release.ts",newLock,target,newCancellation,newEditor,...(selector?[selector]:[])),stop.signal);
 hold.verify();
 await writeFile(receipt,JSON.stringify({version:2,oldNative,oldPub,oldSite,oldLock,newLock,newCancellation,newEditor,selector,releaseRun:result.record.id,target})+"\n",{flag:"wx",mode:0o600});
 console.log(JSON.stringify({oldNative,oldPub,oldSite,newLock,releaseRun:result.record.id,target}));
}finally{process.removeListener("SIGINT",interrupt);process.removeListener("SIGTERM",interrupt);hold.close()}
