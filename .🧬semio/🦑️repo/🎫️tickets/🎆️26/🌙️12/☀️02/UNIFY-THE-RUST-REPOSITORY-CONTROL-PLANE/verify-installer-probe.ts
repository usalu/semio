/** 🧪️ Verifies the actual nonpublishing installer dispatch and real process refusal cases. */
import assert from "node:assert/strict";
import { createHash, randomBytes } from "node:crypto";
import { readlinkSync } from "node:fs";
import { chmod, copyFile, mkdir, mkdtemp, readFile, realpath, rm } from "node:fs/promises";
import { delimiter, dirname, join, relative, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const root=await realpath(process.cwd());
const here=dirname(fileURLToPath(import.meta.url));
const generated=join(here,"🗑️generated");
const args=process.argv.slice(2);
const targetRows: {label:string;path:string;sha:string;accepted:boolean}[]=[];
while(args.length){
 const [label,path,sha,expected]=args.splice(0,4);
 assert(label&&/^[a-z][a-z0-9-]*$/u.test(label)&&path&&sha&&/^[a-f0-9]{64}$/u.test(sha)&&(expected==="pass"||expected==="refuse"),"Expected label, exact executable, SHA-256, pass|refuse");
 targetRows.push({label,path:await realpath(resolve(path)),sha,accepted:expected==="pass"});
}
assert(targetRows.length&&new Set(targetRows.map(row=>row.label)).size===targetRows.length,"Distinct real executable cases required");

const product="🧰️framework/🛍️products/🦑️repo/🔨️modules",framework="🧰️framework/🔨️modules/🏃️process";
const from=(path:string)=>import(pathToFileURL(join(root,path)).href);
const installer=product+"/💻️client/🔌️mcp/📥️installation";
const {probeNativeRepoToolDispatchV1}=await from(installer+"/🟦️.ts");
const {toolProbe}=JSON.parse(await readFile(join(root,installer,"🧬️schema/🔣️.json"),"utf8")).$defs.Protocol.const;
const {createBuildBootstrapCapabilitiesV1}=await from(product+"/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts");
const routing=await from(framework+"/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const {captureOwnedCommandResultV1,captureOwnedCommandV1}=await from(framework+"/🎛️owned-execution/🟦️.ts");
const {processPidExistsV1}=await from(framework+"/🔖️identity/🟦️.ts");
const ffi=process.platform==="darwin"?await import("bun:ffi"):undefined;
const proc=ffi?.dlopen("/usr/lib/libproc.dylib",{proc_pidpath:{args:["i32","ptr","u32"],returns:"i32"}});
function processImage(pid:number):string|undefined{
 if(proc&&ffi){
  const buffer=Buffer.alloc(4096);
  const length=proc.symbols.proc_pidpath(pid,ffi.ptr(buffer),buffer.length);
  assert(length>0,"macOS process image required");
  return buffer.subarray(0,length).toString();
 }
 if(process.platform==="linux")return readlinkSync("/proc/"+pid+"/exe");
}
const hash=async(path:string)=>createHash("sha256").update(await readFile(path)).digest("hex");
const executableSuffix=process.platform==="win32"?".exe":"";
const base={...process.env,SEMIO_LANGUAGE:"en",SEMIO_WORKSPACE_ROOT:root};
const pathKey=Object.keys(base).find(key=>key.toLowerCase()==="path")??"PATH";
const limits={maximumBytes:4096,maximumLines:16};
const issuer=await createBuildBootstrapCapabilitiesV1(root,toolProbe,base);
const envelope=routing.createScriptProcessEnvelope({version:1,owner:"repository:build",maximumElapsedMilliseconds:30000},issuer,Date.now());
const labelError=(error:unknown)=>error instanceof Error?error.message:String(error);
const log=(row:unknown)=>console.log(JSON.stringify(row));
const passed=(result:{status:number|null;signal:string|null;stdout:string},challenge:string)=>result.status===0&&result.signal===null&&result.stdout===challenge;
const tryProbe=async(probe:()=>Promise<void>)=>{try{await probe();return {accepted:true};}catch(error){return {accepted:false,error:labelError(error)};}};
const exists=async(path:string)=>{try{return await readFile(path,"utf8");}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error;}};
async function eventually<T>(read:()=>Promise<T|undefined>,label:string):Promise<T>{
 const end=performance.now()+4000;
 while(performance.now()<end){const value=await read();if(value!==undefined)return value;await Bun.sleep(20);}
 throw Error("No settlement witness for "+label);
}

await mkdir(generated,{recursive:true});
const scratch=await mkdtemp(join(generated,"ip-"));
try{
 await routing.withScriptProcessEnvelope(envelope,async original=>{
  for(const row of targetRows){
   assert.equal(await hash(row.path),row.sha,row.label);
   const folder=join(scratch,row.label),entry=join(folder,"repo"+executableSuffix);
   await mkdir(folder);
   await copyFile(row.path,entry);
   if(process.platform!=="win32")await chmod(entry,0o700);
   assert.equal(await hash(entry),row.sha);
   const environment={...base,[pathKey]:folder+delimiter+(base[pathKey]??"")};
   for(const [form,program] of [["absolute",row.path],["path","repo"]]){
    await routing.withIssuedResourceControlV1(original,"verify:installer-probe:"+row.label+":"+form,5000,async control=>{
     const observed=await tryProbe(()=>probeNativeRepoToolDispatchV1(program,root,environment,original,control));
     const challenge=randomBytes(16).toString("hex");
     let executed:string|undefined,imageError:unknown;
     const capture=await captureOwnedCommandResultV1(program,[...toolProbe,challenge],root,{
      control,signal:control.signal,env:routing.scriptResourceProcessEnvironmentV1(control,routing.scriptInvocationEnvironment(original,environment)),output:limits,
      onSpawn(pid:number){try{executed=processImage(pid);}catch(error){imageError=error;}},
     });
     if(imageError!==undefined)throw imageError;
     if(executed)assert.equal(await realpath(executed),form==="absolute"?row.path:entry);
     log({target:row.label,form,sha256:row.sha,observed,status:capture.status,signal:capture.signal,stdoutBytes:Buffer.byteLength(capture.stdout),stdoutMatches:capture.stdout===challenge,stderr:capture.stderr,executed});
     assert.equal(observed.accepted,row.accepted);
     assert.equal(passed(capture,challenge),row.accepted);
    });
   }
   assert.equal(await hash(row.path),row.sha);
   assert.equal(await hash(entry),row.sha);
  }
  const child=join(scratch,"fixture"+executableSuffix);
  await routing.withIssuedResourceControlV1(original,"verify:installer-probe:fixture-compile",6000,async control=>{
   const compiler=await captureOwnedCommandResultV1("rustc",["--edition=2024","--crate-name=installer_probe_child",join(here,"installer-probe-child.rs"),"-o",child],root,{
    control,signal:control.signal,env:routing.scriptResourceProcessEnvironmentV1(control,routing.scriptInvocationEnvironment(original,base)),output:limits,
   });
   assert.equal(compiler.status,0,compiler.stderr);
   assert.equal(compiler.signal,null);
  });
  for(const mode of ["warning","stderr-only","nonzero","invalid-utf8","byte-limit","line-limit","cancel","deadline"]){
   const marker=join(scratch,mode),environment={...base,SEMIO_INSTALL_PROOF_CASE:mode,SEMIO_INSTALL_PROOF_MARKER:marker};
   const controller=new AbortController(),cancelled=Error("Installer proof cancelled after verifying the live child tree");
   let childDeadline:number|null|undefined;
   const pids=async()=>{
    const [parent,descendant]=await Promise.all([exists(marker),exists(marker+".grandchild")]);
    return parent&&descendant?[Number(parent),Number(descendant)]:undefined;
   };
   const probe=routing.withContainedScriptInvocationV1(original,invocation=>routing.withIssuedResourceControlV1(invocation,"verify:installer-probe:"+mode,mode==="deadline"?1400:5000,async control=>{
    const carried=routing.scriptResourceProcessEnvironmentV1(control,routing.scriptInvocationEnvironment(invocation,environment));
    childDeadline=JSON.parse(carried[routing.SCRIPT_PROCESS_INVOCATION_ENV]!).deadlineEpochMilliseconds;
    await probeNativeRepoToolDispatchV1(child,root,environment,invocation,control);
   },controller.signal));
   const tree=mode==="cancel"||mode==="deadline"?await eventually(pids,mode+" live tree"):undefined;
   if(tree)assert(tree.every(processPidExistsV1));
   if(mode==="cancel")controller.abort(cancelled);
   const result=await probe;
   const accepted=result.status==="completed",error=accepted?"":labelError(result.error);
   assert.equal(accepted,mode==="warning",error);
   const wire=await exists(marker+".wire");
   assert(wire,mode+" child must inherit its Original envelope");
   const actual=routing.readScriptProcessEnvelope(JSON.parse(wire),Number(await readFile(marker+".clock","utf8")));
   assert.equal(actual.policy.owner,envelope.policy.owner);
   assert(actual.deadlineEpochMilliseconds!==null&&childDeadline!==null&&childDeadline!==undefined&&actual.deadlineEpochMilliseconds<=childDeadline!+20);
   if(tree)await eventually(async()=>tree.every(pid=>!processPidExistsV1(pid))?true:undefined,mode+" retired tree");
   if(mode==="byte-limit"||mode==="line-limit"){
    const cause=(result.error as Error).cause as {kind:string;observedBytes:number;observedLines:number};
    assert.equal(cause.kind,"output-limit");
    if(mode==="byte-limit")assert.equal(cause.observedBytes,4097);
    else assert.equal(cause.observedLines,17);
   }
   if(mode==="invalid-utf8")assert.match(error,/utf-8/iu);
   if(mode==="cancel")assert.equal(result.error,cancelled);
   if(mode==="deadline")assert(result.error instanceof routing.ResourceLoanDeadlineExhaustedV1,error);
   let mergedChallengeMatches:boolean|undefined;
   if(mode==="warning"||mode==="stderr-only"){
    const challenge=randomBytes(16).toString("hex");
    const combined=await routing.withIssuedResourceControlV1(original,"verify:installer-merged-control:"+mode,5000,control=>
     captureOwnedCommandV1(child,[...toolProbe,challenge],root,{
      control,signal:control.signal,env:routing.scriptResourceProcessEnvironmentV1(control,routing.scriptInvocationEnvironment(original,{...environment,SEMIO_INSTALL_PROOF_MARKER:marker+"-merged"})),output:limits,
     }));
    mergedChallengeMatches=combined===challenge;
    assert.equal(mergedChallengeMatches,mode==="stderr-only");
   }
   log({fixture:mode,accepted,error,mergedChallengeMatches,issuedOwner:actual.policy.owner,childDeadline:actual.deadlineEpochMilliseconds,settledTree:tree!==undefined});
  }
 });
}finally{
 proc?.close();
 const inside=relative(generated,scratch);
 assert(inside.startsWith("ip-")&&!inside.includes("/")&&!inside.includes("\\"),"Private fixture cleanup boundary");
 await rm(scratch,{recursive:true,force:true});
}
