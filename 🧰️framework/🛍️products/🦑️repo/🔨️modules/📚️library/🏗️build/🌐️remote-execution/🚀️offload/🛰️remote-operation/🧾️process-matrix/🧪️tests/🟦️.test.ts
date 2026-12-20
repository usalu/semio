import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import schema from "../🔣️.json";
import fixture from "./🔣️.json";
import {processMatrixWorkerInvocationV1,readProcessMatrixWorkerTerminalV1,processMatrixWorkerSignatureTextV1,verifyProcessMatrixWorkerOutcomeV1} from "../🟦️.ts";
import {createHash,generateKeyPairSync,sign,verify} from "node:crypto";
import {withProcessMatrixWorkerSourceV1,isPortableProcessNodeLinkV1,requirePortableProcessCutV1} from "../📸️source/🟦️.ts";
import portableCases from "./portable-cut.json";
import {beginProcessMatrixWorkerSourceV1} from "../📸️source/🟦️.ts";
import {captureCheckoutSnapshotV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {mkdir,mkdtemp,rm,symlink,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {tmpdir} from "node:os";
import {mkdirSync} from "node:fs";
import {createRemoteOperationsV1} from "../../👷️worker/🟦️.ts";
import {createCheckoutTestsV1,workerRemoteCapabilitiesV1} from "../../../🔬️checkout-test/👷️worker/🟦️.ts";
import {remoteOperationTableV1,resolveRemoteOperationV1} from "../../📐️policy/🟦️.ts";

const generatedRoot=():string=>{const directory=join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"process-matrix-cuts");mkdirSync(directory,{recursive:true});return directory;};

test("portable dependency links agree with the independent lexical oracle",()=>{
 using db=new Database(":memory:");for(const row of portableCases){const value=db.query("select ?1 not like '/%' and ?1 not like '%:%' and ?1<>'' and not ((?2='node_modules' and ?1 like '../%') or (?2<>'node_modules' and ?1 like '../../%')) as portable").get(row.target,row.path) as {portable:number};expect(Boolean(value.portable),row.target).toBe(row.portable);expect(isPortableProcessNodeLinkV1(row.path,row.target),row.target).toBe(row.portable);}
});

test("worker portability checks the real dependency link and exact streamed ledger",async()=>{
 const generated=generatedRoot(),area=await mkdtemp(join(generated,"portable-worker-")),root=join(area,"cut"),signal=new AbortController().signal;
 try{
  await mkdir(join(root,"src","vendor"),{recursive:true});await mkdir(join(area,"outside"));const link=join(root,"src","node_modules"),rows=join(root,".snapshot.rows"),line="l\tsrc/node_modules\tvendor\n",digest=createHash("sha256").update(line).digest("hex"),held={root,digest,portableDependencyBindings:true as const};
  await symlink("vendor",link,"dir");await writeFile(rows,line);await requirePortableProcessCutV1(held,signal);
  await expect(requirePortableProcessCutV1({root,digest},signal)).rejects.toThrow("Portable Process dependency selection required");
  await expect(requirePortableProcessCutV1({...held,digest:"0".repeat(64)},signal)).rejects.toThrow("Exact portable Process source ledger required");
  await rm(link);await symlink(join(area,"outside"),link,"dir");await expect(requirePortableProcessCutV1(held,signal)).rejects.toThrow("Portable Process dependency link required");
  const absolute=`l\tsrc/node_modules\t${join(area,"outside")}\n`;await writeFile(rows,absolute);await expect(requirePortableProcessCutV1({...held,digest:createHash("sha256").update(absolute).digest("hex")},signal)).rejects.toThrow("Portable Process dependency link required");
 }finally{await rm(area,{recursive:true,force:true});}
});

test("worker refuses a captured unproved absolute dependency before its callback",async()=>{
 const generated=generatedRoot(),area=await mkdtemp(join(generated,"portable-cut-")),root=join(area,"workspace"),outside=join(area,"outside"),signal=new AbortController().signal;
 try{
  await mkdir(join(root,"src"),{recursive:true});await mkdir(outside);await writeFile(join(root,"src","source"),"fixture");await symlink(outside,join(root,"src","node_modules"),"dir");
  const cut=await captureCheckoutSnapshotV1({workspace:root,entries:["src"],portableDependencyBindings:new Map(),settle:false,readOnly:false,retention:{minimumFreeBytes:0}}),request={version:1 as const,kind:"operation" as const,nonce:"1".repeat(32),operation:{id:fixture.operation,arguments:{}},target:{kind:"worker" as const,name:fixture.worker},cut:{"g1-m01":{segment:2,bytes:50}},language:"en" as const,budget:{seconds:600,memoryMegabytes:512},retainedSource:{version:1 as const,digest:cut.digest}};let called=false;
  await expect(withProcessMatrixWorkerSourceV1(root,request,fixture.worker,signal,async()=>{called=true;})).rejects.toThrow("Portable Process dependency link required");expect(called).toBe(false);
 }finally{await rm(area,{recursive:true,force:true});}
},30000);

test("closed retained worker operation binds the exact cut and complete local evidence",()=>{
 const digest="a".repeat(64),nonce="1".repeat(32),request={version:1 as const,kind:"operation" as const,nonce,operation:{id:fixture.operation,arguments:{}},target:{kind:"worker" as const,name:fixture.worker},cut:{"g1-m01":{segment:2,bytes:50}},language:"en" as const,budget:{seconds:600,memoryMegabytes:512},retainedSource:{version:1 as const,digest}};
 const {invocation,argv}=processMatrixWorkerInvocationV1(request,fixture.worker);expect(argv).toEqual(["dev","process-matrix","--source-cut="+digest]);
 const evidence={version:1 as const,nonce:"2".repeat(32),worker:"local" as const,sourceDigest:digest,runId:"3".repeat(32),profileId:"process",generation:"4".repeat(64),bundleSha256:"5".repeat(64),componentSha256:"6".repeat(64),cases:fixture.journeys.flatMap(journey=>fixture.locales.map(locale=>({journey,locale,reportSha256:"7".repeat(64)})))};
 const terminal={version:1,kind:"retained-process-matrix",authentication:"none-local",output:"/tmp/process",evidence},ajv=new Ajv({strict:true});expect(ajv.validate({definitions:schema.definitions,$ref:"#/definitions/Terminal"},terminal)).toBe(true);
 const result=readProcessMatrixWorkerTerminalV1(invocation,0,"progress\n"+JSON.stringify(terminal)+"\n");expect(result).toEqual(evidence);
 const db=new Database(":memory:");try{expect((db.query("select count(distinct json_extract(value,'$.journey') || ':' || json_extract(value,'$.locale')) as n from json_each(?)").get(JSON.stringify(result.cases)) as {n:number}).n).toBe(8);}finally{db.close();}
 const text=processMatrixWorkerSignatureTextV1(invocation,result);expect(JSON.parse(text).slice(0,4)).toEqual([fixture.operation,nonce,fixture.worker,digest]);
 for(const bad of [{...request,operation:{id:"tools setup",arguments:{}}},{...request,operation:{id:fixture.operation,arguments:{arbitrary:"x"}}},{...request,retainedSource:undefined},{...request,overlay:[]}])expect(()=>processMatrixWorkerInvocationV1(bad as never,fixture.worker)).toThrow();
 for(const bad of [{...terminal,authentication:"signed"},{...terminal,evidence:{...evidence,sourceDigest:"b".repeat(64)}},{...terminal,evidence:{...evidence,cases:[...evidence.cases.slice(0,7),evidence.cases[0]]}},{...terminal,extra:true}])expect(()=>readProcessMatrixWorkerTerminalV1(invocation,0,JSON.stringify(bad))).toThrow();
 expect(()=>readProcessMatrixWorkerTerminalV1(invocation,1,JSON.stringify(terminal))).toThrow();expect(()=>readProcessMatrixWorkerTerminalV1(invocation,0,JSON.stringify(terminal)+"\n"+JSON.stringify(terminal))).toThrow();
});

test("the default client and worker table keep the staged Process Matrix registration closed",async()=>{
 const table=remoteOperationTableV1(),check=new Ajv({strict:true}).compile(schema.definitions.Registration);
 expect(check(schema.registration)).toBe(true);
 expect(check({...schema.registration,id:"run"})).toBe(false);
 expect(table.has(fixture.operation)).toBe(false);
 expect(resolveRemoteOperationV1(table,fixture.operation,{})).toMatchObject({ok:false,fault:{code:"refused-operation"}});
 const neverReady=async()=>{throw Error("Unregistered operation reached runtime readiness");};
 const worker=createRemoteOperationsV1({root:"/fixture",replica:{origin:fixture.worker,ready:neverReady,namedSetup:neverReady,cut:async()=>({}),digest:()=>undefined},repo:"/unused",environment:{},capabilities:["process-matrix"],available:neverReady,processReady:neverReady});
 const request={version:1 as const,kind:"operation" as const,nonce:"1".repeat(32),operation:{id:fixture.operation,arguments:{}},target:{kind:"worker" as const,name:fixture.worker},cut:{"g1-m01":{segment:2,bytes:50}},language:"en" as const,budget:{seconds:600,memoryMegabytes:512},retainedSource:{version:1 as const,digest:"a".repeat(64)}};
 expect(await worker.begin(request,new AbortController().signal)).toMatchObject({kind:"fail",message:expect.stringContaining("refused-operation")});
});

test("injected Process Matrix readiness scopes an offer to verified expiry",()=>{
 expect(workerRemoteCapabilitiesV1(["tools","graph","process-matrix"],16000)).toEqual(["tools","graph"]);expect(workerRemoteCapabilitiesV1(["tools","graph","process-matrix"],8000)).toEqual(["tools"]);
 expect(workerRemoteCapabilitiesV1(["tools","process-matrix"],16000,1700000060000,1700000000000)).toEqual(["tools","process-matrix"]);expect(workerRemoteCapabilitiesV1(["tools","process-matrix"],16000,1700000000000,1700000000000)).toEqual(["tools"]);expect(workerRemoteCapabilitiesV1(["tools","process-matrix"],16000,1700000060001,1700000000000)).toEqual(["tools"]);
 const until=Date.now()+30000,replica={origin:fixture.worker,ready:async()=>({ready:true,detail:"ready"}),cut:async()=>({}),digest:()=>undefined},operations={capabilities:workerRemoteCapabilitiesV1(["tools","process-matrix"],16000,until),begin:async()=>({kind:"fail" as const,code:1,message:"fixture"})},worker=createCheckoutTestsV1({root:"/fixture",replica,repo:"/unused",environment:{},operations,processReadyUntil:until});expect(worker.properties).toContainEqual({name:"semio-operation",value:"process-matrix"});expect(worker.properties).toContainEqual({name:"semio-process-matrix-until",value:String(until)});
});

test("the live checkout capability follows each new verified local deadline",async()=>{
 let until:number|undefined,next:number|undefined;const replica={origin:fixture.worker,ready:async()=>({ready:true,detail:"ready"}),cut:async()=>({}),digest:()=>undefined},operations={get capabilities(){return workerRemoteCapabilitiesV1(["tools","process-matrix"],16000,until);},begin:async()=>({kind:"fail" as const,code:1,message:"fixture"})},worker=createCheckoutTestsV1({root:"/fixture",replica,repo:"/unused",environment:{},operations,processReadyUntil:()=>until,refreshProperties:async()=>{until=next;}});
 expect(worker.properties).not.toContainEqual({name:"semio-operation",value:"process-matrix"});next=Date.now()+30000;await worker.refreshProperties!(new AbortController().signal);expect(worker.properties).toContainEqual({name:"semio-process-matrix-until",value:String(next)});expect(worker.properties).toContainEqual({name:"semio-operation",value:"process-matrix"});next=undefined;await worker.refreshProperties!(new AbortController().signal);expect(worker.properties).not.toContainEqual({name:"semio-operation",value:"process-matrix"});expect(worker.properties).toContainEqual({name:"semio-operation",value:"tools"});
});

test("worker evidence signature binds the exact remote request and source",async()=>{
 const digest="a".repeat(64),request={version:1 as const,kind:"operation" as const,nonce:"1".repeat(32),operation:{id:fixture.operation,arguments:{}},target:{kind:"worker" as const,name:fixture.worker},cut:{"g1-m01":{segment:2,bytes:50}},language:"en" as const,budget:{seconds:600,memoryMegabytes:512},retainedSource:{version:1 as const,digest}},invocation=processMatrixWorkerInvocationV1(request,fixture.worker).invocation;
 const evidence={version:1 as const,nonce:"2".repeat(32),worker:"local" as const,sourceDigest:digest,runId:"3".repeat(32),profileId:"process",generation:"4".repeat(64),bundleSha256:"5".repeat(64),componentSha256:"6".repeat(64),cases:fixture.journeys.flatMap(journey=>fixture.locales.map(locale=>({journey,locale,reportSha256:"7".repeat(64)})))},keys=generateKeyPairSync("ed25519"),signature=sign(null,Buffer.from(processMatrixWorkerSignatureTextV1(invocation,evidence)),keys.privateKey).toString("base64url"),result={version:1 as const,kind:"operation" as const,origin:fixture.worker,operation:fixture.operation,status:"done" as const,exitCode:0,seconds:1,tail:{stdout:"",stderr:""},result:{version:1,invocation,evidence,signature}};
 const authenticate=async(_origin:string,text:string,signature:string)=>verify(null,Buffer.from(text),keys.publicKey,Buffer.from(signature,"base64url"));
 expect(await verifyProcessMatrixWorkerOutcomeV1(request,fixture.worker,result,authenticate)).toEqual(evidence);
 await expect(verifyProcessMatrixWorkerOutcomeV1({...request,nonce:"8".repeat(32)},fixture.worker,result,authenticate)).rejects.toThrow();
 await expect(verifyProcessMatrixWorkerOutcomeV1(request,fixture.worker,{...result,result:{...result.result,evidence:{...evidence,bundleSha256:"9".repeat(64)}}},authenticate)).rejects.toThrow();
 await expect(verifyProcessMatrixWorkerOutcomeV1(request,fixture.worker,{...result,origin:"other"},authenticate)).rejects.toThrow();
});

test("worker holds and rechecks the exact locally retained cut through its callback",async()=>{
 const generated=generatedRoot();await mkdir(generated,{recursive:true});const root=await mkdtemp(join(generated,"worker-cut-"));
 try{await writeFile(join(root,"source"),"original");const snapshot=await captureCheckoutSnapshotV1({workspace:root,entries:["source"],portableDependencyBindings:new Map(),settle:false,readOnly:false,retention:{minimumFreeBytes:0}}),request={version:1 as const,kind:"operation" as const,nonce:"1".repeat(32),operation:{id:fixture.operation,arguments:{}},target:{kind:"worker" as const,name:fixture.worker},cut:{"g1-m01":{segment:2,bytes:50}},language:"en" as const,budget:{seconds:600,memoryMegabytes:512},retainedSource:{version:1 as const,digest:snapshot.digest}},signal=new AbortController().signal;
  expect(await withProcessMatrixWorkerSourceV1(root,request,fixture.worker,signal,async held=>{expect(held.sourceRoot).toBe(snapshot.root);expect(held.invocation.sourceDigest).toBe(snapshot.digest);return "held";})).toBe("held");
  const table=new Map([[fixture.operation,{id:fixture.operation,prefix:["dev","process-matrix"],spec:{mode:"allowed" as const,execution:"command" as const,capability:"process-matrix",memoryMegabytes:512,seconds:600,arguments:[]}}]]),replica={origin:fixture.worker,ready:async()=>({ready:true,detail:"ready"}),namedSetup:async()=>({ready:true,detail:"ready"}),cut:async()=>request.cut,digest:()=>"d"};
  const noNamed=createRemoteOperationsV1({root,replica:{...replica,namedSetup:undefined},repo:"/unused/repo",environment:{},capabilities:["process-matrix"],available:async()=>8192,processReady:async()=>{},table});expect((await noNamed.begin(request,signal)).kind).toBe("refuse");expect((await noNamed.begin({...request,retainedSource:undefined},signal)).kind).toBe("fail");
  let liveCapabilities:readonly string[]=["tools"];const dynamic=createRemoteOperationsV1({root,replica,repo:"/unused/repo",environment:{},capabilities:liveCapabilities,capabilitiesNow:()=>liveCapabilities,available:async()=>8192,table});expect(dynamic.capabilities).toEqual(["tools"]);liveCapabilities=["tools","process-matrix"];expect(dynamic.capabilities).toEqual(liveCapabilities);
  const unavailable=createRemoteOperationsV1({root,replica,repo:"/unused/repo",environment:{},capabilities:["process-matrix"],available:async()=>8192,table});const notReady=await unavailable.begin(request,signal);expect(notReady.kind).toBe("refuse");expect((notReady as {message:string}).message).toContain("fresh authenticated Process matrix readiness unavailable");
  const worker=createRemoteOperationsV1({root,replica,repo:"/unused/repo",environment:{},capabilities:["process-matrix"],available:async()=>8192,processReady:async()=>{},processSign:()=>undefined,table});
  const refused=await worker.begin(request,signal);expect(refused.kind).toBe("refuse");expect((refused as {message:string}).message).toContain("worker signing identity unavailable");
  const events:string[]=[],signedWorker=createRemoteOperationsV1({root,replica,repo:"/unused/repo",environment:{SEMIO_BUILD_MODE:"prototype"},capabilities:["process-matrix"],available:async()=>8192,processReady:async()=>{},processSign:()=>({origin:fixture.worker,signature:"a".repeat(86)}),table,directory:join(root,"registry"),watch:()=>({stage:()=>events.push("stage"),beat:()=>{},end:(outcome:string)=>events.push(outcome)}) as never});
  const run=await signedWorker.begin(request,signal);expect(run.kind).toBe("run");if(run.kind!=="run")throw Error("Expected worker run");expect(run.argv).toEqual(["/unused/repo","./📜️script.ts","dev","process-matrix","--source-cut="+snapshot.digest]);expect(run.env.SEMIO_BUILD_MODE).toBe("release");
  const evidence={version:1 as const,nonce:"2".repeat(32),worker:"local" as const,sourceDigest:snapshot.digest,runId:"3".repeat(32),profileId:"process",generation:"4".repeat(64),bundleSha256:"5".repeat(64),componentSha256:"6".repeat(64),cases:fixture.journeys.flatMap(journey=>fixture.locales.map(locale=>({journey,locale,reportSha256:"7".repeat(64)})))},terminal=JSON.stringify({version:1,kind:"retained-process-matrix",authentication:"none-local",output:"/tmp/process",evidence});
  run.onSpawn?.(12345);const settled=await run.finish({exitCode:0,stdout:new TextEncoder().encode(terminal),stderr:new Uint8Array()});run.dispose();await run.onEnd?.("ended");const answer=JSON.parse(new TextDecoder().decode(settled.stdout));expect(settled.exitCode).toBe(0);expect(answer.result.invocation.sourceDigest).toBe(snapshot.digest);expect(answer.result.signature).toBe("a".repeat(86));expect(events).toEqual(["stage","ok"]);
  const broken=await signedWorker.begin(request,signal);expect(broken.kind).toBe("run");if(broken.kind!=="run")throw Error("Expected worker run");await writeFile(join(snapshot.root,"source"),"changed");const rejected=await broken.finish({exitCode:0,stdout:new TextEncoder().encode(terminal),stderr:new Uint8Array()});broken.dispose();await broken.onEnd?.("ended");expect(rejected.exitCode).toBe(1);expect(JSON.parse(new TextDecoder().decode(rejected.stdout)).result).toBeUndefined();
  await expect(withProcessMatrixWorkerSourceV1(root,request,fixture.worker,signal,async held=>{await writeFile(join(held.sourceRoot,"source"),"changed");})).rejects.toThrow();
  const changed=await signedWorker.begin(request,signal);expect(changed.kind).toBe("refuse");expect((changed as {message:string}).message).toContain("verified retained Process matrix cut unavailable");
  await expect(withProcessMatrixWorkerSourceV1(root,{...request,retainedSource:{version:1,digest:"f".repeat(64)}},fixture.worker,signal,async()=>{})).rejects.toThrow();
  const peer=join(root,"peer"),signatures:string[]=[];
  await mkdir(peer);
  await writeFile(join(peer,"source"),"original");
  const fresh=createRemoteOperationsV1({root:peer,replica,repo:"/unused/repo",environment:{},capabilities:["process-matrix"],available:async()=>8192,processReady:async()=>{},processSign:text=>{signatures.push(text);return {origin:fixture.worker,signature:"a".repeat(86)};},table});
  const missing=await fresh.begin(request,signal);
  if(missing.kind!=="run")throw Error("Expected worker capture");
  expect(missing.argv).toEqual(["/unused/repo","./📜️script.ts","dev","process-matrix","--capture-cut="+snapshot.digest]);
  const output={exitCode:0,stdout:new TextEncoder().encode(terminal),stderr:new Uint8Array()};
  expect((await missing.finish(output)).exitCode).toBe(1);
  expect(signatures).toEqual(["preflight:"+request.nonce]);
  missing.dispose();await missing.onEnd?.("ended");
  const capturing=await fresh.begin(request,signal);
  if(capturing.kind!=="run")throw Error("Expected worker capture");
  await captureCheckoutSnapshotV1({workspace:peer,entries:["source"],portableDependencyBindings:new Map(),settle:false,expectedDigest:snapshot.digest});
  expect((await capturing.finish(output)).exitCode).toBe(0);
  expect(JSON.parse(signatures.at(-1)!).slice(0,4)).toEqual([fixture.operation,request.nonce,fixture.worker,snapshot.digest]);
  capturing.dispose();await capturing.onEnd?.("ended");
 }finally{await rm(root,{recursive:true,force:true});}
},30000);

test("worker lifecycle keeps the actual cut held until terminal or disposal",async()=>{
 const generated=generatedRoot();await mkdir(generated,{recursive:true});const root=await mkdtemp(join(generated,"worker-life-"));
 try{await writeFile(join(root,"source"),"original");const snapshot=await captureCheckoutSnapshotV1({workspace:root,entries:["source"],portableDependencyBindings:new Map(),settle:false,readOnly:false,retention:{minimumFreeBytes:0}}),request={version:1 as const,kind:"operation" as const,nonce:"1".repeat(32),operation:{id:fixture.operation,arguments:{}},target:{kind:"worker" as const,name:fixture.worker},cut:{"g1-m01":{segment:2,bytes:50}},language:"en" as const,budget:{seconds:600,memoryMegabytes:512},retainedSource:{version:1 as const,digest:snapshot.digest}},controller=new AbortController();
  const evidence={version:1 as const,nonce:"2".repeat(32),worker:"local" as const,sourceDigest:snapshot.digest,runId:"3".repeat(32),profileId:"process",generation:"4".repeat(64),bundleSha256:"5".repeat(64),componentSha256:"6".repeat(64),cases:fixture.journeys.flatMap(journey=>fixture.locales.map(locale=>({journey,locale,reportSha256:"7".repeat(64)})))},terminal=JSON.stringify({version:1,kind:"retained-process-matrix",authentication:"none-local",output:"/tmp/process",evidence});
  const held=await beginProcessMatrixWorkerSourceV1(root,request,fixture.worker,controller.signal);expect(held.sourceRoot).toBe(snapshot.root);expect(held.argv).toEqual(["dev","process-matrix","--source-cut="+snapshot.digest]);expect(await held.finish(0,terminal)).toEqual(evidence);await expect(held.finish(0,terminal)).rejects.toThrow();held.dispose();
  const disposed=await beginProcessMatrixWorkerSourceV1(root,request,fixture.worker,controller.signal);disposed.dispose();await disposed.closed;await expect(disposed.finish(0,terminal)).rejects.toThrow();
  const changed=await beginProcessMatrixWorkerSourceV1(root,request,fixture.worker,controller.signal);await writeFile(join(changed.sourceRoot,"source"),"changed");await expect(changed.finish(0,terminal)).rejects.toThrow();await changed.closed;
 }finally{await rm(root,{recursive:true,force:true});}
},30000);
