import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,realpathSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {spawn,spawnSync} from "node:child_process";
import {pathToFileURL} from "node:url";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope} from "@semio-tech/process/routing";
import {acquireQueuedResourceLease,acquireResourceLease,readHeldQueuedResourceLeaseGenerationV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {createNativeBuildCallerCapabilitiesV1} from "../../../../📥️caller/🟦️.ts";
import {withGraphReadProjectionV1,withGraphReadProofV1} from "../🟦️.ts";
import {withGraphReadProofGraphV1} from "../🕸️graph.ts";
import {encodeGraphRecordsV1} from "../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📇️records/🟨️.mjs";
import {graphSnapshotPolicyV1} from "../../../📏️policy/🟦️.ts";
import {gunzipSync} from "node:zlib";

test("a parent-held graph proof serves its child while a writer waits and expires on release",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Ticket artifacts required");const box=realpathSync(mkdtempSync(join(output,"gp-"))),base=join(box,"s"),sourceRoot=join(base,"lane"),lock=join(base,"lane.lock"),directory=join(box,"l"),graphPath=join(box,"graph.json"),graphBytes=Buffer.from("graph"),graphDigest=createHash("sha256").update(graphBytes).digest("hex"),binding={graphPath,graphDigest,sourceRoot,sourceDigest:"sha256:"+"a".repeat(64),sourceHolder:"b".repeat(32),taskId:"site:release",leaseDirectory:directory};
 mkdirSync(sourceRoot,{recursive:true});mkdirSync(lock);mkdirSync(directory);writeFileSync(graphPath,graphBytes);
 const caps=createNativeBuildCallerCapabilitiesV1(process.cwd(),["run","workspace:proof"],"semio",{SEMIO_BUILD_MODE:"release"}),routing=pathToFileURL(resolve("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts")).href,leases=pathToFileURL(resolve("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts")).href,projection=new URL("../🟦️.ts",import.meta.url).href;
 try{await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:graph-projection",maximumElapsedMilliseconds:45000},caps,Date.now()),async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"graph:proof",0),resource="build-graph:"+graphPath,lease=await acquireQueuedResourceLease({directory,resource,mode:"shared",owner:"parent",control,signal:control.signal});let writer:ReturnType<typeof spawn>|undefined,reference:any;
  expect(readHeldQueuedResourceLeaseGenerationV1(lease,directory,resource,control).ticket).toContain("parent");
  expect(()=>readHeldQueuedResourceLeaseGenerationV1({...lease},directory,resource,control)).toThrow();expect(()=>readHeldQueuedResourceLeaseGenerationV1(lease,directory,resource+"-other",control)).toThrow();
  try{
   await withGraphReadProjectionV1(lease,directory,binding,control,async()=>{if(!readFileSync(graphPath).equals(graphBytes))throw Error("Graph changed")},async()=>{},async ref=>{
    reference=ref;const writerCode=`const r=await import(${JSON.stringify(routing)}),l=await import(${JSON.stringify(leases)});await r.withScriptProcessEnvelope(r.createScriptProcessEnvelope({version:1,owner:"test:writer",maximumElapsedMilliseconds:30000},${JSON.stringify(caps)},Date.now()),async i=>{const c=r.createIssuedResourceControlV1(i,"graph:writer",0);l.onLeaseQueueNoticeV1(()=>console.log("WRITER_QUEUED"));const lease=await l.acquireQueuedResourceLease({directory:${JSON.stringify(directory)},resource:${JSON.stringify(resource)},mode:"exclusive",owner:"writer",control:c,signal:c.signal});console.log("WRITER_ACQUIRED");lease.release()})`;
    writer=spawn(process.execPath,["-e",writerCode],{stdio:["ignore","pipe","pipe"]});let text="",errors="";writer.stdout!.on("data",chunk=>{text+=chunk});writer.stderr!.on("data",chunk=>{errors+=chunk});
    await new Promise<void>((done,fail)=>{const timeout=setTimeout(()=>fail(Error("Writer did not queue: "+errors)),10000),seen=(chunk:Buffer)=>{if(chunk.toString().includes("WRITER_QUEUED")){clearTimeout(timeout);writer!.stdout!.off("data",seen);done()}};writer!.stdout!.on("data",seen);writer!.once("exit",()=>{clearTimeout(timeout);fail(Error("Writer exited before queue: "+errors))})});
    const child=`const r=await import(${JSON.stringify(routing)}),g=await import(${JSON.stringify(projection)});await r.withScriptProcessEnvelope(r.createScriptProcessEnvelope({version:1,owner:"test:reader",maximumElapsedMilliseconds:10000},${JSON.stringify(caps)},Date.now()),async i=>{const c=r.createIssuedResourceControlV1(i,"graph:reader",0);await g.withGraphReadProofV1(${JSON.stringify(binding)},${JSON.stringify(ref)},c,async()=>{},async verify=>{await verify();console.log("READER_OK")})})`;
    const observed=spawnSync(process.execPath,["-e",child],{encoding:"utf8",timeout:10000});expect(observed.status,observed.stderr).toBe(0);expect(observed.stdout).toContain("READER_OK");expect(text).not.toContain("WRITER_ACQUIRED");
    await expect(withGraphReadProofV1({...binding,taskId:"unrelated"},ref,control,async()=>{},async()=>{})).rejects.toThrow();
   });
   await expect(withGraphReadProofV1(binding,reference,control,async()=>{},async()=>{})).rejects.toThrow();
   await expect(withGraphReadProjectionV1(lease,directory,binding,control,async()=>{},async()=>{},async ref=>{writeFileSync(join(lock,"graph-read-"+ref.holder+".json"),"{}");await expect(withGraphReadProofV1(binding,ref,control,async()=>{},async()=>{})).rejects.toThrow()})).rejects.toThrow("Graph projection record changed");
   await expect(withGraphReadProjectionV1(lease,directory,binding,control,async()=>{},async()=>{},async ref=>{renameSync(graphPath,graphPath+".old");writeFileSync(graphPath,"replacement");try{await expect(withGraphReadProofV1(binding,ref,control,async()=>{},async()=>{})).rejects.toThrow()}finally{rmSync(graphPath);renameSync(graphPath+".old",graphPath)}})).rejects.toThrow("Retained graph projection changed");
  }finally{lease.release()}expect(()=>readHeldQueuedResourceLeaseGenerationV1(lease,directory,resource,control)).toThrow();
  if(writer){const exit=await new Promise<number|null>((done,fail)=>{if(writer!.exitCode!==null)return done(writer!.exitCode);const timer=setTimeout(()=>{writer!.kill();fail(Error("Writer did not acquire after release"))},10000);writer!.once("exit",code=>{clearTimeout(timer);done(code)})});expect(exit).toBe(0)}
  const unqueued=await acquireResourceLease({directory,resource:resource+"-unqueued",mode:"shared",control,signal:control.signal});try{expect(()=>readHeldQueuedResourceLeaseGenerationV1(unqueued,directory,resource+"-unqueued",control)).toThrow("Actual queued shared lease generation required")}finally{unqueued.release()}
 });}finally{rmSync(box,{recursive:true,force:true})}
},45000);

test("the projected graph decoder checks each retained record against its digest",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Ticket artifacts required");const box=realpathSync(mkdtempSync(join(output,"gd-"))),base=join(box,"s"),sourceRoot=join(base,"lane"),directory=join(box,"l"),graphPath=join(box,"graph.json"),graph={version:1,projects:{demo:{name:"demo",root:".",targets:{}}},dependencies:[]},encoded=await encodeGraphRecordsV1(graph,{policy:graphSnapshotPolicyV1.records,maximumBytes:graphSnapshotPolicyV1.maximumSnapshotBytes});
 mkdirSync(sourceRoot,{recursive:true});mkdirSync(join(base,"lane.lock"));mkdirSync(directory);writeFileSync(graphPath,encoded.manifestBytes);for(const[digest,bytes]of encoded.records)writeFileSync(join(box,digest+".gz"),bytes);
 const caps=createNativeBuildCallerCapabilitiesV1(process.cwd(),["run","workspace:proof"],"semio",{SEMIO_BUILD_MODE:"release"}),binding={graphPath,graphDigest:encoded.digest,sourceRoot,sourceDigest:"sha256:"+"a".repeat(64),sourceHolder:"b".repeat(32),taskId:"site:release",leaseDirectory:directory};
 try{await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:graph-record",maximumElapsedMilliseconds:20000},caps,Date.now()),async invocation=>{const control=createIssuedResourceControlV1(invocation,"graph:record",0),resource="build-graph:"+graphPath,lease=await acquireQueuedResourceLease({directory,resource,mode:"shared",owner:"parent",control,signal:control.signal});try{
  await withGraphReadProjectionV1(lease,directory,binding,control,async()=>{},async()=>{},async reference=>{await withGraphReadProofGraphV1(binding,reference,control,async()=>{},async decoded=>{expect(decoded.projects.demo?.name).toBe("demo")});const [digest,bytes]=[...encoded.records][0]!;expect(JSON.parse(gunzipSync(bytes).toString()).name).toBe("demo");const path=join(box,digest+".gz");writeFileSync(path,"corrupt");try{await expect(withGraphReadProofGraphV1(binding,reference,control,async()=>{},async()=>{})).rejects.toThrow("Graph record content differs")}finally{writeFileSync(path,bytes)}});
 }finally{lease.release()}})}finally{rmSync(box,{recursive:true,force:true})}
},30000);
