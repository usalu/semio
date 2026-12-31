import {afterEach,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {chmodSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join,sep,win32} from "node:path";
import {decodeProtobufV1,encodeProtobufV1,REAPI_V1} from "../../📡️wire/📦️protobuf/🟦️.ts";
import {RemoteExecutionContentErrorV1,type RemoteExecutionContentV1} from "../../🗄️content/🟦️.ts";
import type {RemoteExecutionDigestV1} from "../../🟦️.ts";
import {OFFLOAD_POLICY_V1} from "../../🚀️offload/📐️policy/🟦️.ts";
import {placeRemoteExecutionLinkV1,remoteExecutionLinkEscapesV1,selectRemoteExecutionSandboxV1} from "../../🔒️sandbox/🟦️.ts";
import {testScratchRootV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎛️execution/🟦️.ts";
import {remoteExecutionThreadsOfMetadataV1} from "../../🟦️.ts";
import {executeRemoteExecutionActionV1,RemoteExecutionBlobCacheV1,REMOTE_EXECUTION_INPUT_ROOT_ENV_V1,remoteExecutionBlobBoundBytesV1,remoteExecutionInputFetchOfV1,remoteExecutionWardenCancelledV1,remoteExecutionWorkNameV1,runRemoteExecutionWorkerV1,type RemoteExecutionReserveV1} from "../🟦️.ts";
import {casObjectPathV1} from "../../../🗄️cas/🗃️store/🟦️.ts";
import bounds from "./📐️blob-bound/🔣️.json";
import blobTransfer from "./blob-transfer.json";
import reportShutdown from "./report-shutdown.json";
import reportOrder from "./report-order.json";

import {generateKeyPairSync,sign} from "node:crypto";
import {closeSync,openSync} from "node:fs";
import {Database} from "bun:sqlite";
import {commandProgramV1} from "../../🚀️offload/🧰️command/📐️policy/🟦️.ts";
import {shipOffloadActionV1} from "../../🚀️offload/📜️action/🟦️.ts";
import type {CheckoutTestBeginV1,RetainedRustWorkerScheduleV1} from "../../🚀️offload/🔬️checkout-test/👷️worker/🟦️.ts";
import type {FleetRegistryV1} from "../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {retainedRustActionSpecV1,RETAINED_RUST_TRANSPORT_POLICY_V1} from "../../../🦀️test-rust/📸️retained/🚚️transport/🟦️.ts";
import {finishRetainedRustTransportV1} from "../../../🦀️test-rust/📸️retained/🚚️transport/👷️worker.ts";
import {retainedRustWorkerRequestTextV1,readSignedRetainedRustWorkerRequestV1,RETAINED_RUST_WORKER_REQUEST_LABEL_V1,type RetainedRustWorkerRequestV1} from "../../../🦀️test-rust/📸️retained/👷️worker/📥️request.ts";
import {retainedRustReceiptTextV1,RETAINED_RUST_EXECUTION_SIGNATURE_LABEL_V1,type RetainedRustExecutionInvocationV1,type RetainedRustHarnessOutcomeV1} from "../../../🦀️test-rust/📸️retained/🧾️receipt/🟦️.ts";
import retainedRustTransport from "./retained-rust-transport.json" with {type:"json"};

const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex"),scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const temporary=():string=>{const path=mkdtempSync(join(testScratchRootV1("rexec-worker"),"s-"));scratch.push(path);return path;};

class Memory implements RemoteExecutionContentV1{
 blobs=new Map<string,Uint8Array>();results=new Map<string,Uint8Array>();
 put(bytes:Uint8Array):RemoteExecutionDigestV1{const digest={hash:sha(bytes),size:bytes.length};this.blobs.set(digest.hash,bytes);return digest;}
 async has(_:string,hash:string){return this.blobs.has(hash);}
 async missing(_:string,digests:readonly RemoteExecutionDigestV1[]){return digests.filter(digest=>!this.blobs.has(digest.hash));}
 async read(_:string,digest:RemoteExecutionDigestV1){return this.blobs.get(digest.hash);}
 async stream(_:string,digest:RemoteExecutionDigestV1,_signal?:AbortSignal){const bytes=this.blobs.get(digest.hash);return bytes?(async function*(){yield bytes;})():undefined;}
 async write(_:string,digest:RemoteExecutionDigestV1,source:Uint8Array|AsyncIterable<Uint8Array>){if(source instanceof Uint8Array)this.blobs.set(digest.hash,source);else{const parts:Uint8Array[]=[];for await(const part of source)parts.push(part);this.blobs.set(digest.hash,Buffer.concat(parts));}}
 async readActionResult(_:string,hash:string){return this.results.get(hash);}
 async writeActionResult(_:string,hash:string,bytes:Uint8Array){this.results.set(hash,bytes);}
}
const wire=(digest:RemoteExecutionDigestV1)=>({hash:digest.hash,size_bytes:digest.size});

test("worker shutdown cancels a held result report before deregistering",async()=>{
 const fixture=reportShutdown,memory=new Memory(),directory=temporary(),owner=new AbortController(),began=Promise.withResolvers<void>(),released=Promise.withResolvers<Response>();
 const digest=action(memory,{},[process.execPath,"-e",""],{},[]),steps:string[]=[];
 const transport=Object.assign(async(input:RequestInfo|URL,init?:RequestInit)=>{
  const path=new URL(String(input)).pathname;
  if(path==="/v1/workers")return Response.json({version:1,id:"worker",heartbeatSeconds:1,pollSeconds:1,leaseSeconds:6,cache:{url:"http://store.invalid",relative:false},language:"none"});
  if(path.endsWith("/poll"))return Response.json({version:1,known:true,cancel:[],task:{id:fixture.task,instance:"main",action:digest,timeoutSeconds:10,attempt:1}});
  if(path.endsWith("/result")){
   const signal=init?.signal;
   steps.push("report");
   began.resolve();
   return new Promise<Response>((resolve,reject)=>{
    const abort=()=>{steps.push("cancel");reject(signal?.reason);};
    signal?.addEventListener("abort",abort,{once:true});
    void released.promise.then(response=>{signal?.removeEventListener("abort",abort);resolve(response);});
   });
  }
  if(init?.method==="DELETE"){steps.push("leave");return Response.json({ok:true});}
  return Response.json({version:1,known:true,cancel:[]});
 },{preconnect:fetch.preconnect});
 const done=runRemoteExecutionWorkerV1({scheduler:"http://scheduler.invalid",fetch:transport,content:memory,concurrency:1,directory,sandbox:"isolated-root",materialize:"copy",maximumBlobBytes:4096,inlineOutputBytes:4096,actions:"any",unconfinedForTests:true,signal:owner.signal});
 try{
  await began.promise;
  owner.abort(Error("worker stopped"));
  const stopped=await Promise.race([done.then(()=>true),Bun.sleep(fixture.responseTimeoutMilliseconds).then(()=>false)]);
  expect(stopped).toBe(true);
  expect(steps).toEqual(fixture.expected);
 }finally{owner.abort();released.resolve(Response.json({accepted:true}));await done;}
});

test("a worker gives the grant of a finished unit back before it reports it, so the unit the scheduler answers with finds the room free, and it names the unit as running until the report arrived",async()=>{
 const fixture=reportOrder,memory=new Memory(),directory=temporary(),owner=new AbortController(),digest=action(memory,{},[process.execPath,"-e",""],{},[]);
 const steps:string[]=[],refusals:string[]=[],waiting=[...fixture.tasks],polls:((task:string|undefined)=>void)[]=[];const listed:number[]=[];let booked=0,running=0,open=1;
 const next=()=>{while(open>0&&waiting.length>0&&polls.length>0){open--;polls.shift()!(waiting.shift());}};
 const transport=Object.assign(async(input:RequestInfo|URL,init?:RequestInit)=>{
  const path=new URL(String(input)).pathname;
  if(path==="/v1/workers")return Response.json({version:1,id:"worker",heartbeatSeconds:1,pollSeconds:1,leaseSeconds:6,cache:{url:"http://store.invalid",relative:false},language:"none"});
  if(path.endsWith("/poll")){
   const task=await new Promise<string|undefined>(resolve=>{polls.push(resolve);init?.signal?.addEventListener("abort",()=>{resolve(undefined);},{once:true});next();});
   return Response.json({version:1,known:true,cancel:[],task:task===undefined?null:{id:task,instance:"main",action:digest,timeoutSeconds:10,attempt:1,peakMegabytes:fixture.unitMegabytes}});
  }
  if(path.endsWith("/result")){
   const body=JSON.parse(String(init?.body)) as {outcome:string;refusal?:string};
   steps.push(`report ${body.outcome} with ${booked} booked`);listed.push(running);if(body.refusal!==undefined)refusals.push(body.refusal);
   open++;next();await Bun.sleep(fixture.answerMilliseconds);
   if(steps.length>=fixture.tasks.length)owner.abort(Error("done"));
   return Response.json({accepted:true});
  }
  return Response.json({version:1,known:true,cancel:[]});
 },{preconnect:fetch.preconnect});
 const reserve:RemoteExecutionReserveV1=async(task,run)=>{
  if(booked+task.megabytes>fixture.roomMegabytes)return {admit:false,reason:"memory"};
  booked+=task.megabytes;
  return {admit:true,finished:run().finally(()=>{booked-=task.megabytes;})};
 };
 await runRemoteExecutionWorkerV1({scheduler:"http://scheduler.invalid",fetch:transport,content:memory,concurrency:4,directory,sandbox:"isolated-root",materialize:"copy",maximumBlobBytes:4096,inlineOutputBytes:4096,actions:"any",unconfinedForTests:true,reserve,observe:state=>{running=state.running;},signal:owner.signal});
 expect(refusals).toEqual([]);
 expect(steps).toEqual(fixture.expected);
 expect(Math.min(...listed),"the unit being reported is still listed as running").toBeGreaterThanOrEqual(1);
});

test("the blob cache releases a failed destination and a retry installs the verified bytes",async()=>{
 const memory=new Memory(),directory=temporary(),bytes=new Uint8Array(blobTransfer.bytes).fill(blobTransfer.fill);
 const digest=memory.put(bytes),shard=join(directory,digest.hash.slice(0,2)),cache=new RemoteExecutionBlobCacheV1(directory,memory,blobTransfer.bytes);
 const read=memory.stream.bind(memory);
 let calls=0,diskFailure:AbortSignal|undefined,closed=false;
 memory.stream=async(...args)=>{
  if(++calls!==1)return read(...args);
  rmSync(shard,{recursive:true});
  diskFailure=args[2]!;
  const transfer=diskFailure;
  return (async function*(){
   try{
    yield bytes;
    if(!transfer.aborted)await new Promise<void>(resolve=>{transfer.addEventListener("abort",()=>resolve(),{once:true});});
   }finally{closed=true;}
  })();
 };
 await expect(cache.path("main",digest)).rejects.toMatchObject({code:blobTransfer.directoryError});
 expect(diskFailure?.aborted).toBe(true);
 expect(closed).toBe(true);
 const file=await cache.path("main",digest);
 expect(new Bun.CryptoHasher("sha256").update(readFileSync(file)).digest("hex")).toBe(digest.hash);
 expect(readdirSync(shard)).toEqual([digest.hash]);
 expect(calls).toBe(2);
});

test("the blob cache closes a source as soon as it exceeds the declared length",async()=>{
 const memory=new Memory(),directory=temporary(),bytes=new Uint8Array(blobTransfer.bytes).fill(blobTransfer.fill);
 const digest=memory.put(bytes),cache=new RemoteExecutionBlobCacheV1(directory,memory,blobTransfer.bytes);
 let closed=false,continued=false;
 memory.stream=async()=> (async function*(){
  try{
   yield bytes;
   yield new Uint8Array(blobTransfer.excessBytes);
   continued=true;
   yield bytes;
  }finally{closed=true;}
 })();
 await expect(cache.path("main",digest)).rejects.toMatchObject({code:15});
 expect(closed).toBe(true);
 expect(continued).toBe(false);
 expect(readdirSync(join(directory,digest.hash.slice(0,2)))).toEqual([]);
});

function action(memory:Memory,files:Record<string,string>,args:readonly string[],environment:Record<string,string>,outputs:readonly string[],links:Record<string,string>={},executable:readonly string[]=[]):RemoteExecutionDigestV1{
 const names=new Set(executable.map(path=>path.slice(path.lastIndexOf("/")+1)));
 const tree=(entries:Record<string,string>,top=false):RemoteExecutionDigestV1=>{
  const direct:Record<string,string>={},nested:Record<string,Record<string,string>>={};
  for(const [path,text] of Object.entries(entries)){const at=path.indexOf("/");if(at<0)direct[path]=text;else(nested[path.slice(0,at)]??={})[path.slice(at+1)]=text;}
  return memory.put(encodeProtobufV1(REAPI_V1.directory,{files:Object.entries(direct).sort().map(([name,text])=>({name,digest:wire(memory.put(new TextEncoder().encode(text))),is_executable:names.has(name)})),directories:Object.entries(nested).sort().map(([name,child])=>({name,digest:wire(tree(child))})),symlinks:top?Object.entries(links).map(([name,target])=>({name,target})):[]}));
 };
 const root=tree(files,true),command=memory.put(encodeProtobufV1(REAPI_V1.command,{arguments:[...args],environment_variables:Object.entries(environment).map(([name,value])=>({name,value})),output_files:[],output_directories:[],output_paths:[...outputs],working_directory:""}));
 return memory.put(encodeProtobufV1(REAPI_V1.action,{command_digest:wire(command),input_root_digest:wire(root)}));
}

const run=(memory:Memory,digest:RemoteExecutionDigestV1,directory:string,extra:object={})=>executeRemoteExecutionActionV1({instance:"main",action:digest,timeoutSeconds:60,content:memory,directory,workerName:"w",sandbox:selectRemoteExecutionSandboxV1("isolated-root"),materialize:"copy",inlineOutputBytes:1024,signal:new AbortController().signal,actions:"any",...extra} as never);
const outputOf=(memory:Memory,bytes:Uint8Array|null,path:string):string=>{const result=decodeProtobufV1(REAPI_V1.actionResult,bytes!) as {output_files:{path:string;digest:{hash:string}}[]};const row=result.output_files.find(item=>item.path===path);return row===undefined?"":Buffer.from(memory.blobs.get(row.digest.hash)??new Uint8Array()).toString("utf8");};

const SCRIPT="const fs=require('fs');fs.mkdirSync('out',{recursive:true});fs.writeFileSync('out/r.json',JSON.stringify({args:process.argv.slice(2),e:process.env.E,cwd:process.cwd(),home:process.env.HOME}));";

test("an argv action runs without a shell on this host: the program and its arguments arrive as separate strings, the root placeholder is expanded to native paths in arguments and environment, outputs are reported as relative POSIX paths and the root report names the private root",async()=>{
 const memory=new Memory(),directory=temporary(),report=OFFLOAD_POLICY_V1.root.report,mark=OFFLOAD_POLICY_V1.root.placeholder;
 const digest=action(memory,{"p.js":SCRIPT,"in/file.txt":"x"},[process.execPath,"p.js",`${mark}/in/file.txt`,"a b;c|d $HOME `x` *",`--k=${mark}/a/b/`,`--m=${mark}=name`],{E:`${mark}/e/f`,HOME:`${mark}/${OFFLOAD_POLICY_V1.root.home}`,[report]:OFFLOAD_POLICY_V1.virtual.root},["out/r.json",OFFLOAD_POLICY_V1.virtual.root]);
 const result=await run(memory,digest,directory);
 expect(result.status.message).toBe("");expect(result.outcome).toBe("completed");
 const seen=JSON.parse(outputOf(memory,result.actionResult,"out/r.json")) as {args:string[];e:string;cwd:string;home:string};
 const rootReport=outputOf(memory,result.actionResult,OFFLOAD_POLICY_V1.virtual.root);
 expect(rootReport.length).toBeGreaterThan(0);expect(rootReport.endsWith(`${sep}r`)).toBe(true);
 expect(seen.args[0]).toBe(join(rootReport,"in","file.txt"));
 expect(seen.args[1],"no shell: metacharacters stay literal").toBe("a b;c|d $HOME `x` *");
 expect(seen.args[2]).toBe(`--k=${join(rootReport,"a","b")}${sep}`);
 expect(seen.args[3]).toBe(`--m=${rootReport}=name`);
 expect(seen.e).toBe(join(rootReport,"e","f"));expect(seen.home).toBe(join(rootReport,".tmp"));
 expect(seen.cwd.endsWith(`${sep}r`)).toBe(true);
});

test("the action learns its real private input root, so a source-reading compiler plug-in never looks above it (the EPERM of an offloaded mutation derive that climbed into the sandbox-hidden worktree)",async()=>{
 const memory=new Memory(),directory=temporary(),probe="require('fs').mkdirSync('out',{recursive:true});require('fs').writeFileSync('out/r.txt',process.env.SEMIO_OFFLOAD_INPUT_ROOT+'|'+require('fs').realpathSync(process.cwd()));";
 const result=await run(memory,action(memory,{"p.js":probe},[process.execPath,"p.js"],{},["out/r.txt"]),directory),[root,cwd]=outputOf(memory,result.actionResult,"out/r.txt").split("|");
 expect(REMOTE_EXECUTION_INPUT_ROOT_ENV_V1).toBe("SEMIO_OFFLOAD_INPUT_ROOT");expect(root!.length).toBeGreaterThan(0);expect(cwd).toBe(root);
});

test("the private root and the worker directory stay short enough for native Windows: a random 12-character task directory below the worker directory, one-letter root, long host names cut and made unique by a hash",async()=>{
 const memory=new Memory(),directory=temporary(),work=join(directory,"work"),digest=action(memory,{"p.js":SCRIPT},[process.execPath,"p.js"],{},["out/r.json"]);
 const result=await run(memory,digest,directory,{work,keepWork:true});
 expect(result.outcome).toBe("completed");
 const tasks=readdirSync(work);expect(tasks.length).toBe(1);expect(tasks[0]).toMatch(/^[0-9a-f]{12}$/u);
 expect(readdirSync(join(work,tasks[0]!))).toEqual(["r"]);
 expect(remoteExecutionWorkNameV1("g1-m05")).toBe("g1-m05");
 const long=remoteExecutionWorkNameV1("a-very-long-host-name.example.internal-12345"),other=remoteExecutionWorkNameV1("a-very-long-host-name.example.internal-12346");
 expect(long.length).toBeLessThanOrEqual(16);expect(long).not.toBe(other);expect(remoteExecutionWorkNameV1("we ird/na:me")).toBe("we_ird_na_me");
});

test("a tool program is resolved by name from the worker's tools, a missing tool is refused as a policy failure and an unknown executable is exit 127",async()=>{
 const memory=new Memory(),directory=temporary();
 const tool=await run(memory,action(memory,{"p.js":SCRIPT},["@tool:bun","p.js"],{},["out/r.json"]),directory,{tools:{bun:{path:process.execPath,readable:[]}}});
 expect(tool.outcome).toBe("completed");expect(outputOf(memory,tool.actionResult,"out/r.json")).toContain("cwd");
 const missing=await run(memory,action(memory,{"p.js":SCRIPT},["@tool:nope","p.js"],{},["out/r.json"]),directory);
 expect(missing.outcome).toBe("failed");expect(missing.status.message).toContain("does not offer the tool nope");
 const unknown=await run(memory,action(memory,{},["definitely-not-a-program-xyz"],{},["out/r.json"]),directory);
 expect(unknown.outcome).toBe("completed");expect((decodeProtobufV1(REAPI_V1.actionResult,unknown.actionResult!) as {exit_code:number}).exit_code).toBe(127);
});

test("an input link is a link where the host allows it and a copy of its target where it does not (no privilege to create symbolic links needed): files and whole directories",async()=>{
 const directory=temporary();mkdirSync(join(directory,"d","sub"),{recursive:true});writeFileSync(join(directory,"d","t.txt"),"content");writeFileSync(join(directory,"d","sub","n.txt"),"nested");
 const refuse={symlink:async()=>{throw Object.assign(Error("operation not permitted"),{code:"EPERM"});},copy:async(from:string,to:string)=>{const {cp}=await import("node:fs/promises");await cp(from,to,{recursive:true,dereference:true});}};
 expect(await placeRemoteExecutionLinkV1("t.txt",join(directory,"d","file-link"),directory,refuse)).toBe("copy");
 expect(lstatSync(join(directory,"d","file-link")).isSymbolicLink()).toBe(false);expect(readFileSync(join(directory,"d","file-link"),"utf8")).toBe("content");
 expect(await placeRemoteExecutionLinkV1("sub",join(directory,"d","dir-link"),directory,refuse)).toBe("copy");
 expect(lstatSync(join(directory,"d","dir-link")).isSymbolicLink()).toBe(false);expect(readFileSync(join(directory,"d","dir-link","n.txt"),"utf8")).toBe("nested");
 if(process.platform!=="win32"){expect(await placeRemoteExecutionLinkV1("t.txt",join(directory,"d","real-link"),directory)).toBe("link");expect(lstatSync(join(directory,"d","real-link")).isSymbolicLink()).toBe(true);}
 await expect(placeRemoteExecutionLinkV1("missing",join(directory,"d","broken"),directory,refuse)).rejects.toThrow();
});

test("an input link that names a host file or leaves the input root is refused before anything is placed, on every host: absolute targets of either spelling, drive and UNC forms, and ..-escapes, with the same answer for win32 path functions",async()=>{
 const escapes=(root:string,path:string,target:string,flavour?:Parameters<typeof remoteExecutionLinkEscapesV1>[3])=>remoteExecutionLinkEscapesV1(root,path,target,flavour);
 for(const target of ["/etc/passwd","C:\\Windows\\win.ini","\\\\host\\share\\x","\\x","../../outside","a/../../../outside",""])expect(escapes("/w/r","/w/r/d/l",target),target).toBe(true);
 for(const target of ["t.txt","sub/n.txt","../d2/x","."])expect(escapes("/w/r","/w/r/d/l",target),target).toBe(false);
 const directory=temporary(),host=join(directory,"host-secret.txt");writeFileSync(host,"secret");
 const refuse={symlink:async()=>{throw Object.assign(Error("operation not permitted"),{code:"EPERM"});},copy:async()=>{throw Error("must not copy");}};
 await expect(placeRemoteExecutionLinkV1(host,join(directory,"l"),directory,refuse)).rejects.toThrow(/leaves the input root/u);
 const memory=new Memory(),digest=action(memory,{"p.js":SCRIPT},[process.execPath,"p.js"],{},["out/r.json"],{leak:host});
 const result=await run(memory,digest,directory,{work:join(directory,"work"),keepWork:true});
 expect(result.outcome).toBe("failed");expect(result.status.code).toBe(3);expect(result.status.message).toContain("leaves the input root");
 for(const task of readdirSync(join(directory,"work")))expect(readdirSync(join(directory,"work",task,"r")).includes("leak")).toBe(false);
});

const STUB=`#!${process.execPath}
const fs=require("fs"),args=process.argv.slice(2),flags=process.env.CARGO_MAKEFLAGS??"",fifo=/--jobserver-auth=fifo:(\\S+)/u.exec(flags)?.[1];
let tokens=-1;
if(fifo!==undefined){const fd=fs.openSync(fifo,fs.constants.O_RDONLY|fs.constants.O_NONBLOCK);tokens=0;const buffer=Buffer.alloc(64);for(;;){try{const n=fs.readSync(fd,buffer,0,64,null);if(n<=0)break;tokens+=n;}catch{break;}}fs.closeSync(fd);}
const at=args.indexOf("--out-dir");
if(at<0)process.exit(0);
fs.mkdirSync(args[at+1],{recursive:true});
fs.writeFileSync(args[at+1]+"/seen.json",JSON.stringify({serial:args.includes("no-parallel-backend"),tokens,front:args.filter(value=>value.startsWith("threads="))}));
`;
const rustcArguments=(type:string,extra:readonly string[]=[])=>["@tool:rustc","--crate-name","t","--edition=2021",".semio-offload/p/src/lib.rs","--crate-type",type,"--emit=dep-info,link","--out-dir",OFFLOAD_POLICY_V1.virtual.out,"-Z","threads=1",...extra];
const rustcEnvironment=()=>({PATH:OFFLOAD_POLICY_V1.environment.path,HOME:`${OFFLOAD_POLICY_V1.root.placeholder}/${OFFLOAD_POLICY_V1.root.home}`,[OFFLOAD_POLICY_V1.root.report]:OFFLOAD_POLICY_V1.virtual.root});
async function codegen(args:readonly string[],threads:(()=>Promise<number>)|undefined):Promise<{seen:{serial:boolean;tokens:number;front:string[]};granted:number|undefined}>{
 const memory=new Memory(),directory=temporary(),stub=join(directory,"rustc-stub");writeFileSync(stub,STUB);chmodSync(stub,0o755);
 const digest=action(memory,{},args,rustcEnvironment(),[OFFLOAD_POLICY_V1.virtual.out,OFFLOAD_POLICY_V1.virtual.root]);
 const result=await run(memory,digest,directory,{actions:"rustc",tools:{rustc:{path:stub,readable:[directory,dirname(process.execPath)]}},sandbox:(()=>{try{return selectRemoteExecutionSandboxV1("auto");}catch{return selectRemoteExecutionSandboxV1("isolated-root");}})(),...threads?{threads}:{}});
 expect(result.status.message).toBe("");expect(result.outcome).toBe("completed");
 const decoded=decodeProtobufV1(REAPI_V1.actionResult,result.actionResult!) as {exit_code:number;execution_metadata:{auxiliary_metadata?:{type_url:string;value:Uint8Array}[]}};
 expect(decoded.exit_code).toBe(0);
 const rows=(decoded as unknown as {output_directories:{path:string;tree_digest:{hash:string}}[]}).output_directories,tree=decodeProtobufV1(REAPI_V1.tree,memory.blobs.get(rows.find(row=>row.path===OFFLOAD_POLICY_V1.virtual.out)!.tree_digest.hash)!) as {root:{files:{name:string;digest:{hash:string}}[]}};
 const seen=JSON.parse(Buffer.from(memory.blobs.get(tree.root.files.find(file=>file.name==="seen.json")!.digest.hash)!).toString("utf8"));
 return{seen,granted:remoteExecutionThreadsOfMetadataV1(decoded.execution_metadata.auxiliary_metadata)};
}

test.skipIf(process.platform==="win32")("a linked unit runs on the threads its worker grants: a grant of four hands rustc a pool with the three other tokens and no serial flag, a grant of one runs the serial back end, no grant at all (a worker that cannot size it) is serial, and the grant is returned in the result",async()=>{
 const four=await codegen(rustcArguments("cdylib"),async()=>4);
 expect(four.seen.serial).toBe(false);expect(four.seen.tokens).toBe(3);expect(four.granted).toBe(4);expect(four.seen.front).toEqual(["threads=1"]);
 const one=await codegen(rustcArguments("cdylib"),async()=>1);
 expect(one.seen.serial).toBe(true);expect(one.seen.tokens).toBe(-1);expect(one.granted).toBe(1);
 const none=await codegen(rustcArguments("cdylib"),undefined);
 expect(none.seen.serial).toBe(true);expect(none.seen.tokens).toBe(-1);expect(none.granted).toBe(1);
 const broken=await codegen(rustcArguments("cdylib"),async()=>{throw Error("host view unreadable");});
 expect(broken.seen.serial).toBe(true);expect(broken.granted).toBe(1);
});

test.skipIf(process.platform==="win32")("a requester that asks for the serial back end gets one thread whatever the worker could grant, and a unit that is not linked is never asked: no pool, no flag, no granted-threads entry",async()=>{
 let asked=0;
 const explicit=await codegen(rustcArguments("cdylib",["-Z","no-parallel-backend"]),async()=>{asked++;return 8;});
 expect(explicit.seen.serial).toBe(true);expect(explicit.seen.tokens).toBe(-1);expect(explicit.granted).toBe(1);expect(asked).toBe(0);
 const library=await codegen(rustcArguments("lib"),async()=>{asked++;return 8;});
 expect(library.seen.serial).toBe(false);expect(library.seen.tokens).toBe(-1);expect(library.granted).toBeUndefined();expect(asked).toBe(0);
});

test("a kill that the host warden announced is a refusal, any other kill stays a result: exit 137 plus a cancel record that names the task pid or a command below its work directory",()=>{
 const work="/w/work/ab12/";
 const record=(pid:number,command:string)=>({pid,command});
 expect(remoteExecutionWardenCancelledV1({exitCode:137,cancels:[record(9,`rustc --crate-name x ${work}r/src/lib.rs`)],work:"/w/work/ab12"})).toBe(true);
 expect(remoteExecutionWardenCancelledV1({exitCode:137,cancels:[record(4242,"rustc /elsewhere/x.rs")],work:"/w/work/ab12",pid:4242})).toBe(true);
 expect(remoteExecutionWardenCancelledV1({exitCode:137,cancels:[record(9,"rustc /w/work/ab123/r/src/lib.rs")],work:"/w/work/ab12",pid:1})).toBe(false);
 expect(remoteExecutionWardenCancelledV1({exitCode:137,cancels:[],work:"/w/work/ab12",pid:1})).toBe(false);
 expect(remoteExecutionWardenCancelledV1({exitCode:1,cancels:[record(1,`rustc ${work}r/x.rs`)],work:"/w/work/ab12",pid:1})).toBe(false);
});

test.skipIf(process.platform==="win32")("a task whose process was killed while the warden's cancel record names its work directory is reported refused with code 8 and the reason warden-cancelled, an unrelated record or none leaves the kill a plain result",async()=>{
 const memory=new Memory(),directory=temporary(),kill="process.kill(process.pid,'SIGKILL');setTimeout(()=>{},5000);";
 const digest=()=>action(memory,{"p.js":kill},[process.execPath,"p.js"],{},[]);
 const taskDirectory=():string=>join(directory,"work",readdirSync(join(directory,"work"))[0]!);
 const named=await run(memory,digest(),directory,{wardenCancels:async()=>[{pid:1,command:`rustc ${taskDirectory()}/r/src/lib.rs`}]});
 expect(named.outcome).toBe("refused");expect(named).toMatchObject({status:{code:8},refusal:"warden-cancelled",actionResult:null});
 expect(named.status.message).toContain("warden");
 const other=await run(memory,digest(),directory,{wardenCancels:async()=>[{pid:1,command:"rustc /somewhere/else/work/zz/r/lib.rs"}]});
 expect(other.outcome).toBe("completed");expect((decodeProtobufV1(REAPI_V1.actionResult,other.actionResult!) as {exit_code:number}).exit_code).toBe(137);
 const none=await run(memory,digest(),directory,{wardenCancels:async()=>{throw Error("unreadable");}});
 expect(none.outcome).toBe("completed");
});

class Restarting extends Memory{
 outage=2;attempts=0;missing_=0;streamed=0;
 override async missing(instance:string,digests:readonly RemoteExecutionDigestV1[]){if(this.missing_++<1)throw new RemoteExecutionContentErrorV1(14,"Content store unreachable: http://store.invalid: Unable to connect");return super.missing(instance,digests);}
 override async write(instance:string,digest:RemoteExecutionDigestV1,source:Uint8Array|AsyncIterable<Uint8Array>){
  this.attempts++;
  if(this.outage>0){this.outage--;throw new RemoteExecutionContentErrorV1(14,"Content store unreachable: http://store.invalid: Unable to connect");}
  if(!(source instanceof Uint8Array))this.streamed++;
  return super.write(instance,digest,source);
 }
}

test("a finished action survives a restart of the content store: the outputs are handed over again (a file is streamed anew each attempt) once the store answers instead of the result being lost after the work was done",async()=>{
 const memory=new Restarting(),directory=temporary();
 const digest=action(memory,{"p.js":"const fs=require('fs');fs.mkdirSync('out',{recursive:true});fs.writeFileSync('out/big.bin',Buffer.alloc(300000,7));fs.writeFileSync('out/r.txt','done');"},[process.execPath,"p.js"],{},["out/big.bin","out/r.txt"]);
 const started=Date.now(),result=await run(memory,digest,directory);
 expect(result.status.message).toBe("");expect(result.outcome).toBe("completed");
 expect(outputOf(memory,result.actionResult,"out/r.txt")).toBe("done");
 expect(Buffer.from(memory.blobs.get(sha(Buffer.alloc(300000,7)))!).length).toBe(300000);
 expect(memory.attempts,"the failed writes were attempted again").toBeGreaterThanOrEqual(4);
 expect(memory.streamed,"the large file went out as a fresh stream").toBeGreaterThanOrEqual(1);
 expect(Date.now()-started,"the pause between attempts is the policy's, not zero").toBeGreaterThanOrEqual(900);
},30000);

class Full extends Memory{
 refusals=0;room=Infinity;
 override async write(instance:string,digest:RemoteExecutionDigestV1,source:Uint8Array|AsyncIterable<Uint8Array>){
  if(this.refusals<this.room){this.refusals++;throw new RemoteExecutionContentErrorV1(8,"Content store answered 507 for cas/x: Insufficient storage",undefined,507);}
  return super.write(instance,digest,source);
 }
}

test.skipIf(process.platform==="win32")("a full store ends a finished compile unit at once with the refusal of the store, because its requester compiles again long before the store has room; any other action waits for the room",async()=>{
 const tool=`#!${process.execPath}\nconst fs=require("fs");fs.mkdirSync("out",{recursive:true});fs.writeFileSync("out/r.json","ran");`,tools={rustc:{path:process.execPath,readable:[]}};
 const full=new Full(),started=Date.now(),unit=await run(full,action(full,{"p.js":tool},["@tool:rustc","p.js"],{},["out/r.json"]),temporary(),{tools});
 expect(unit).toMatchObject({outcome:"failed",status:{code:8},actionResult:null});
 expect(unit.status.message).toContain("answered 507");expect(full.refusals).toBe(1);
 expect(Date.now()-started).toBeLessThan(OFFLOAD_POLICY_V1.deadline.floorMilliseconds/2);
 const relieved=new Full();relieved.room=2;
 const other=await run(relieved,action(relieved,{"p.js":tool},[process.execPath,"p.js"],{},["out/r.json"]),temporary());
 expect(other.outcome,other.status.message).toBe("completed");expect(relieved.refusals).toBe(2);expect(outputOf(relieved,other.actionResult,"out/r.json")).toBe("ran");
},60000);

test("an output is opened when the store reads it: a store that refuses it unread leaves no open file behind, so a work folder that goes meanwhile ends no worker",async()=>{
 const memory=new Memory(),directory=temporary(),refusing=Object.assign(Object.create(memory) as Memory,{write:async()=>{rmSync(join(directory,"work"),{recursive:true,force:true});throw new RemoteExecutionContentErrorV1(8,"Content store answered 507 for cas/x: Insufficient storage",undefined,507);}});
 const tool=`#!${process.execPath}\nconst fs=require("fs");fs.mkdirSync("out",{recursive:true});fs.writeFileSync("out/r.json","ran");`,tools={rustc:{path:process.execPath,readable:[]}},loose:unknown[]=[],note=(error:unknown)=>{loose.push(error);};
 process.on("uncaughtException",note);
 try{const unit=await run(refusing,action(memory,{"p.js":tool},["@tool:rustc","p.js"],{},["out/r.json"]),directory,{tools});expect(unit.status.message).toContain("answered 507");await Bun.sleep(100);expect(loose).toEqual([]);}
 finally{process.off("uncaughtException",note);}
},60000);

test("a worker never runs an action that requires a property it does not advertise, whatever scheduled it: the action's own platform is checked against the offer before anything is placed, control properties are not required, and a matching offer runs it",async()=>{
 const memory=new Memory(),directory=temporary(),root=memory.put(encodeProtobufV1(REAPI_V1.directory,{files:[{name:"p.js",digest:wire(memory.put(new TextEncoder().encode(SCRIPT))),is_executable:false}],directories:[],symlinks:[]}));
 const submit=(platform:readonly {name:string;value:string}[])=>{
  const command=memory.put(encodeProtobufV1(REAPI_V1.command,{arguments:[process.execPath,"p.js"],environment_variables:[],output_files:[],output_directories:[],output_paths:["out/r.json"],working_directory:"",platform:{properties:platform}}));
  return memory.put(encodeProtobufV1(REAPI_V1.action,{command_digest:wire(command),input_root_digest:wire(root)}));
 };
 const offer=[{name:"OSFamily",value:"macos"},{name:"semio-linker",value:"aaaaaaaaaaaaaaaa"}];
 const refused=await run(memory,submit([{name:"OSFamily",value:"macos"},{name:"semio-linker",value:"bbbbbbbbbbbbbbbb"},{name:"semio-offload",value:"if-idle"}]),directory,{properties:offer});
 expect(refused.outcome).toBe("failed");expect(refused.status.code).toBe(9);expect(refused.status.message).toContain("semio-linker=bbbbbbbbbbbbbbbb");expect(refused.status.message).not.toContain("OSFamily");expect(refused.actionResult).toBeNull();
 const accepted=await run(memory,submit([{name:"OSFamily",value:"macos"},{name:"semio-linker",value:"aaaaaaaaaaaaaaaa"},{name:"semio-offload",value:"if-idle"},{name:"semio-origin",value:"g1-x"}]),directory,{properties:offer});
 expect(accepted.status.message).toBe("");expect(accepted.outcome).toBe("completed");
 const unchecked=await run(memory,submit([{name:"semio-linker",value:"bbbbbbbbbbbbbbbb"}]),directory);
 expect(unchecked.outcome,"an embedder that passes no offer keeps the old behaviour").toBe("completed");
});

test("a second action that shares its inputs with a first one asks the store only for what the worker lacks: its directories and files come from the worker's local copy, so one new file costs one request and a closure larger than the bound of the cache is not fetched again",async()=>{
 const memory=new Memory(),directory=temporary(),requests:string[]=[];
 const counting=Object.assign(Object.create(memory) as Memory,{read:async(i:string,d:RemoteExecutionDigestV1)=>{requests.push(d.hash);return memory.read(i,d);},stream:async(i:string,d:RemoteExecutionDigestV1)=>{requests.push(d.hash);return memory.stream(i,d);}}) as RemoteExecutionContentV1;
 const shared:Record<string,string>={"p.js":SCRIPT};
 for(let index=0;index<99;index++)shared[`lib/d${index%9}/f${index}.rlib`]=`blob ${index} `.repeat(64);
 const first=action(memory,shared,[process.execPath,"p.js"],{},["out/r.json"]),second=action(memory,{...shared,"lib/extra.rlib":"only the second action has this"},[process.execPath,"p.js"],{},["out/r.json"]);
 const blobs=new RemoteExecutionBlobCacheV1(join(directory,"blobs"),counting,1<<10);
 const one=await run(memory,first,directory,{content:counting,blobs});
 expect(one.status.message).toBe("");expect(one.outcome).toBe("completed");
 const afterFirst=requests.length;
 await blobs.prune();
 const two=await run(memory,second,directory,{content:counting,blobs});
 expect(two.status.message).toBe("");expect(two.outcome).toBe("completed");
 const second_=requests.slice(afterFirst);
 expect(afterFirst).toBeGreaterThan(100);
 expect(second_.length,"action, command, the changed directories and the new file; no shared file or unchanged directory").toBeLessThanOrEqual(8);
});

test("an input the machine's own content store already holds is copied from this disk, not fetched: the action result says how many files came from the cache, the disk and the network, and a corrupt local copy falls back to the network",async()=>{
 const memory=new Memory(),directory=temporary(),local=temporary(),requests:string[]=[];
 const counting=Object.assign(Object.create(memory) as Memory,{stream:async(i:string,d:RemoteExecutionDigestV1)=>{requests.push(d.hash);return memory.stream(i,d);}}) as RemoteExecutionContentV1;
 const files:Record<string,string>={"p.js":SCRIPT};
 for(let index=0;index<12;index++)files[`lib/f${index}.rlib`]=`rlib ${index} `.repeat(512);
 const place=(text:string,bytes:string=text)=>{const path=casObjectPathV1(local,sha(new TextEncoder().encode(text)));mkdirSync(dirname(path),{recursive:true});writeFileSync(path,bytes);};
 for(let index=0;index<8;index++)place(files[`lib/f${index}.rlib`]!);
 place(files["lib/f8.rlib"]!,"x".repeat(files["lib/f8.rlib"]!.length));
 const digest=action(memory,files,[process.execPath,"p.js"],{},["out/r.json"]),blobs=new RemoteExecutionBlobCacheV1(join(directory,"blobs"),counting,1<<30,{local});
 const one=await run(memory,digest,directory,{content:counting,blobs});
 expect(one.status.message).toBe("");expect(one.outcome).toBe("completed");
 const meta=(bytes:Uint8Array|null)=>remoteExecutionInputFetchOfV1((decodeProtobufV1(REAPI_V1.actionResult,bytes!) as {execution_metadata:{auxiliary_metadata:{type_url:string;value:Uint8Array}[]}}).execution_metadata.auxiliary_metadata)!;
 const first=meta(one.actionResult);
 expect(first.localFiles,"8 rlibs from this disk; the corrupt one is not taken").toBe(8);
 expect(first.fetchedFiles,"p.js, the corrupt f8 and f9 to f11 over the network").toBe(5);
 expect(first.cachedFiles).toBe(0);
 expect(first.localBytes).toBe(Array.from({length:8},(_,index)=>files[`lib/f${index}.rlib`]!.length).reduce((sum,size)=>sum+size,0));
 const before=requests.length,two=await run(memory,digest,directory,{content:counting,blobs});
 expect(meta(two.actionResult)).toMatchObject({cachedFiles:13,localFiles:0,fetchedFiles:0});
 expect(requests.length-before,"no file is streamed again").toBe(0);
});

test("the blob cache is as large as the disk allows: every action slot keeps its room on the work volume, the content store's worker reserve stays free on the host volume, never above the maximum, equal to the Python oracle",()=>{
 for(const row of bounds.cases)expect(remoteExecutionBlobBoundBytesV1(row.input),JSON.stringify(row.input)).toBe(row.bound);
 expect(bounds.cases.length).toBeGreaterThan(20);
 const run=Bun.spawnSync(["python3",join(import.meta.dir,"📐️blob-bound","🐍️.py")]);
 expect(run.exitCode,String(run.stderr)).toBe(0);
});

test("a worker that finds an input missing names every blob of the input root that the store lacks, not the first: files at every depth and a directory blob together",async()=>{
 const memory=new Memory(),directory=temporary(),files={"top.txt":"top","a.txt":"aa","d/b.txt":"bbb","d/e/c.txt":"cccc","g/h/i.txt":"iiiii"},digest=action(memory,files,["/bin/true"],{},[]);
 const root=decodeProtobufV1(REAPI_V1.directory,memory.blobs.get(decodeProtobufV1(REAPI_V1.action,memory.blobs.get(digest.hash)!).input_root_digest.hash)!) as {directories:{name:string;digest:{hash:string;size_bytes:number}}[]};
 const gone=[...["top","aa","cccc"].map(text=>({hash:sha(new TextEncoder().encode(text)),size:text.length})),{hash:root.directories.find(row=>row.name==="g")!.digest.hash,size:root.directories.find(row=>row.name==="g")!.digest.size_bytes}];
 for(const row of gone)memory.blobs.delete(row.hash);
 const result=await run(memory,digest,directory);
 expect(result.outcome).toBe("failed");expect(result.status.code).toBe(9);
 expect(new Set(result.status.missing!.map(row=>row.hash))).toEqual(new Set(gone.map(row=>row.hash)));
 expect(result.status.message).toBe(`Missing blob ${result.status.missing![0]!.hash}/${result.status.missing![0]!.size} and 3 more`);
 for(const row of gone)memory.blobs.set(row.hash,new Uint8Array(row.size).fill(0));
});

test("a worker whose single input is missing answers the plain message of that one blob",async()=>{
 const memory=new Memory(),directory=temporary(),digest=action(memory,{"only.txt":"only"},["/bin/true"],{},[]);
 memory.blobs.delete(sha(new TextEncoder().encode("only")));
 const result=await run(memory,digest,directory);
 expect(result.status.code).toBe(9);expect(result.status.missing).toHaveLength(1);expect(result.status.message).toBe(`Missing blob ${sha(new TextEncoder().encode("only"))}/4`);
});

test("scheduled retained Rust transport carries signed stdin and sealed reader to one dedicated child",async()=>{
 const sql=new Database(":memory:"),memory=new Memory(),directory=temporary(),now=Date.now(),digest=(char:string)=>char.repeat(64);
 const submit=generateKeyPairSync("ed25519"),worker=generateKeyPairSync("ed25519");
 const request:RetainedRustWorkerRequestV1={version:1,kind:"retained-rust-worker",submitter:"g1-sender",worker:"g1-worker",nonce:"d".repeat(32),
  issuedAtMs:now,expiresAtMs:now+120_000,budgetSeconds:60,platform:"darwin-arm64",language:"en",compilerGeneration:digest("b"),implementationDigest:digest("c"),
  cut:{"g1-sender":{segment:1,bytes:1024}},selector:{version:1,digest:digest("a"),manifest:"Cargo.toml",package:"sample",target:{kind:"lib"},filter:"case"}};
 const registry:FleetRegistryV1={refresh:async()=>{},learn:async()=>{},groupOf:()=>"g1",status:()=>({status:"ok"}),origins:()=>({}),keys:()=>({status:"ok"}),key:(name,role)=>
  name===request.submitter&&role==="submit"?submit.publicKey:name===request.worker&&role==="worker"?worker.publicKey:undefined};
 const document=(label:string,text:string)=>Buffer.from(["semio-fleet-v1-document",label,text].join("\n"));
 const signature=sign(null,document(RETAINED_RUST_WORKER_REQUEST_LABEL_V1,retainedRustWorkerRequestTextV1(request)),submit.privateKey).toString("base64url");
 const body=JSON.stringify({request,signature}),submission=join(directory,"submission.json"),snapshot=join(directory,"sealed-snapshot");
 writeFileSync(submission,body);writeFileSync(snapshot,"sealed fixture");
 const {spec,platform}=retainedRustActionSpecV1(request,submission),built=await shipOffloadActionV1({spec,platform,content:memory,instance:"main"});
 if("declined" in built)throw Error(built.detail);
 const actionDigest={hash:built.digest.hash,size:built.digest.size_bytes},wireAction=decodeProtobufV1(REAPI_V1.action,memory.blobs.get(actionDigest.hash)!);
 const wireCommand=decodeProtobufV1(REAPI_V1.command,memory.blobs.get(wireAction.command_digest.hash)!);
 const wireDirectory=decodeProtobufV1(REAPI_V1.directory,memory.blobs.get(wireAction.input_root_digest.hash)!);
 expect(wireAction.do_not_cache).toBe(true);
 expect(wireDirectory.files.map((file:{name:string})=>file.name)).toEqual([RETAINED_RUST_TRANSPORT_POLICY_V1.requestFile]);
 const invocation:RetainedRustExecutionInvocationV1={version:1,worker:request.worker,nonce:request.nonce,selector:request.selector,binary:"sample",implementationDigest:request.implementationDigest,
  authority:{platform:"darwin",arch:"arm64",triple:"aarch64-apple-darwin",compiler:{generation:request.compilerGeneration,program:digest("d"),sysroot:digest("e"),linker:digest("f")},store:{allocation:"fixture",backing:digest("1")},capacity:{id:"2".repeat(32),parallelism:1}}};
 const harness:RetainedRustHarnessOutcomeV1={verdict:"passed",exitCode:0,executed:1,ignored:0,executableDigest:digest("3"),terminalDigest:digest("4")};
 const receipt={version:1,invocation,harness,signature:sign(null,document(RETAINED_RUST_EXECUTION_SIGNATURE_LABEL_V1,retainedRustReceiptTextV1(invocation,harness)),worker.privateKey).toString("base64url")};
 let calls=0,generic=0,disposed=0,cancelling=false;
 const ready=join(directory,"cancel-ready"),stopped=join(directory,"cancel-observed");
 const reservation={id:"fixture-grant",environment:{}};
 const checkoutTests={properties:[],async begin():Promise<CheckoutTestBeginV1>{generic++;throw Error("Generic checkout owner must not get retained Rust");},
  async beginRetainedRust(bytes:Uint8Array,schedule:RetainedRustWorkerScheduleV1,signal:AbortSignal):Promise<CheckoutTestBeginV1>{
   calls++;
   expect(schedule).toEqual({worker:request.worker,submitter:request.submitter,seconds:60,reservation});
   const signed=await readSignedRetainedRustWorkerRequestV1(JSON.parse(Buffer.from(bytes).toString("utf8")),{worker:request.worker,platform:request.platform,now,maximumMilliseconds:120_000},registry);
   expect(signed).toEqual(request);
   const descriptor=openSync(snapshot,"r");
   const script="const fs=require('node:fs'); const read=(length)=>{const bytes=Buffer.alloc(length); for(let n=0;n<length;){const count=fs.readSync(0,bytes,n,length-n,null); if(!count)process.exit(5); n+=count;} return bytes;}; if(read(read(4).readUInt32BE()).toString()!==process.argv[1]||fs.readFileSync(3,'utf8')!=='sealed fixture')process.exit(4); if(process.argv[3]){ fs.writeFileSync(process.argv[3],'ready'); if(fs.readSync(0,Buffer.alloc(1))!==0)process.exit(6); fs.writeFileSync(process.argv[4],'cancelled'); } process.stderr.write('private child diagnostic'); process.stdout.write(process.argv[2]);";
   return {kind:"run",argv:[process.execPath,"-e",script,body,JSON.stringify(receipt),...cancelling?[ready,stopped]:[]],env:{},cwd:directory,nonce:request.nonce,origin:request.worker,
    retainedRust:{stdin:bytes,snapshotDescriptor:descriptor},dispose(){disposed++;closeSync(descriptor);},async finish(streams){signal.throwIfAborted();return finishRetainedRustTransportV1(request,streams,registry);}};
  }};
 try{
  for(const vector of retainedRustTransport){
   const oracle=sql.query("select (?1='dedicated' and ?2 and ?3 and not ?4 and ?5=1 and not ?6 and ?7 and ?8) as accepted")
    .get(vector.program,Number(vector.marker),Number(vector.pin),Number(vector.cache),vector.files,Number(vector.environment),Number(vector.reservation),Number(vector.offer));
   expect(oracle,vector.id).toEqual({accepted:Number(vector.accepted)});
   const wanted=platform.filter(row=>(vector.marker||row.name!==RETAINED_RUST_TRANSPORT_POLICY_V1.property)&&(vector.pin||row.name!==OFFLOAD_POLICY_V1.property.pin));
   const command=memory.put(encodeProtobufV1(REAPI_V1.command,{...wireCommand,arguments:vector.program==="dedicated"?spec.arguments:["node"],environment_variables:vector.environment?[{name:"FORWARDED",value:"no"}]:[]}));
   const input=vector.files===1?wireAction.input_root_digest:wire(memory.put(encodeProtobufV1(REAPI_V1.directory,{...wireDirectory,files:[...wireDirectory.files,{...wireDirectory.files[0],name:"extra"}]})));
   const action=memory.put(encodeProtobufV1(REAPI_V1.action,{...wireAction,command_digest:wire(command),input_root_digest:input,platform:{properties:wanted},do_not_cache:!vector.cache}));
   const before=calls;
   const result=await run(memory,action,directory,{checkoutTests,properties:vector.offer?platform:platform.filter(p=>p.name!==RETAINED_RUST_TRANSPORT_POLICY_V1.property),reservation:vector.reservation?reservation:undefined,inlineOutputBytes:1});
   expect(calls-before,vector.id).toBe(Number(vector.accepted));
   if(vector.accepted){
    expect(result.status.code,vector.id).toBe(0);
    const returned=decodeProtobufV1(REAPI_V1.actionResult,result.actionResult!) as {stdout_raw:Uint8Array;stderr_raw:Uint8Array;exit_code:number};
    expect(returned.exit_code,vector.id).toBe(0);
    expect(returned.stderr_raw.byteLength,vector.id).toBe(0);
    expect(JSON.parse(Buffer.from(returned.stdout_raw).toString("utf8")),vector.id).toEqual(receipt);
   }else expect(result.actionResult,vector.id).toBeNull();
  }
  expect(generic).toBe(0);
  expect(disposed).toBe(1);
  cancelling=true;
  const controller=new AbortController();
  const active=run(memory,actionDigest,directory,{checkoutTests,properties:platform,reservation,signal:controller.signal});
  try{
   for(let tries=0;tries<100&&!readdirSync(directory).includes("cancel-ready");tries++)await Bun.sleep(10);
   expect(readFileSync(ready,"utf8")).toBe("ready");
  }finally{controller.abort();}
  expect(await active).toMatchObject({outcome:"cancelled",actionResult:null});
  expect(readFileSync(stopped,"utf8")).toBe("cancelled");
  expect(disposed).toBe(2);
  const tampered={...receipt,invocation:{...receipt.invocation,implementationDigest:digest("8")}};
  await expect(finishRetainedRustTransportV1(request,{exitCode:0,stdout:new TextEncoder().encode(JSON.stringify(tampered)),stderr:new Uint8Array()},registry)).rejects.toThrow();
 }finally{sql.close();await built.release();}
});

test.skipIf(process.platform==="win32")("a declared rustc unit and a declared command action run without ever touching the checkout port, so neither reaches the sealed implementation",async()=>{
 const touched:string[]=[],checkoutTests=new Proxy({},{get:(_,name)=>{touched.push(String(name));throw new Error("checkout port touched");}}),memory=new Memory(),directory=temporary();
 const tool=`#!${process.execPath}\nconst fs=require("fs");fs.mkdirSync("out",{recursive:true});fs.writeFileSync("out/r.json","ran");`;
 const unit=await run(memory,action(memory,{"p.js":tool},["@tool:rustc","p.js"],{},["out/r.json"]),directory,{actions:"any",checkoutTests,tools:{rustc:{path:process.execPath,readable:[]}}});
 expect(unit.outcome,unit.status.message).toBe("completed");
 const file=new TextEncoder().encode(tool),name=commandProgramV1("build-script",sha(file));
 const command=await run(memory,action(memory,{"tool/build-script":tool},[name],{},["out/r.json"],{},["tool/build-script"]),directory,{actions:"rustc",checkoutTests,commands:{},sandbox:{name:"test-confined",wrap:(spec:{argv:readonly string[];env:Record<string,string>;cwd:string})=>({argv:spec.argv,env:spec.env,cwd:spec.cwd})}});
 expect(command.outcome,command.status.message).toBe("completed");expect(outputOf(memory,command.actionResult,"out/r.json")).toBe("ran");
 expect(touched).toEqual([]);
});
