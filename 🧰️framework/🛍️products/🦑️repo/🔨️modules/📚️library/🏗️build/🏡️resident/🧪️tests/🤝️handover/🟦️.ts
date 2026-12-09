/** 🤝️ Contract: a read that hands over to current code reaches the client as the refusal `handover` (both texts), and the plan client asks the service again a bounded number of times, saying so in both languages, before it reports the refusal.
 * @see ../../🏛️service/🧯️failure/🟨️.mjs */
import {expect,test} from "bun:test";
import table from "../../🧬️schema/🔣️.json";
import {failureRefusalV1} from "../../🏛️service/🧯️failure/🟨️.mjs";
import {PlanRefusedErrorV1} from "../../🚪️client/🛰️plan/🟨️.mjs";
import {requestInvocationPlanV1,stalledHandoversAfterV1} from "../../../🧭️invocation/🛰️plan/🟦️.ts";
import rows from "./🔣️.json";
import {CUSTODY_POLICY_V1} from "../../../🕸️graph/🕰️generations/🔐️custody/🟨️.mjs";

const find=(node:any):any=>node&&typeof node==="object"?(node.en&&node.de&&node.en["host-graph-handover"]?node:Object.values(node).map(find).find(Boolean)):undefined;
const handover=()=>Object.assign(new Error("graph: this read runs code aaaaaaaaaaaa; it hands over after 40 of 87 owners\nGraph: dieses Lesen übergibt nach 40 von 87 Eigentümern"),{code:"SEMIO_STALE_IMPLEMENTATION"});

test("the hand-over of a read is the refusal handover with its first line, also when it is the cause of the failure, and both texts exist",()=>{
 const direct=failureRefusalV1(handover(),{log:()=>undefined,logPath:"/log",root:"/r"}),wrapped=failureRefusalV1(Object.assign(new Error("outer"),{cause:handover()}),{log:()=>undefined,logPath:"/log",root:"/r"});
 for(const refusal of[direct,wrapped]){expect(refusal).toMatchObject({code:"handover",key:"host-graph-handover",retry:"later"});expect((refusal.fields as any).message).toContain("hands over after 40 of 87 owners");expect((refusal.fields as any).message).not.toContain("\n");}
 const texts=find(table);for(const language of["en","de"])expect(texts[language]["host-graph-handover"]).toContain("{message}");
 expect(table.definitions.RefusalCode.enum).toContain("handover");
 expect(failureRefusalV1(new Error("boom"),{log:()=>undefined,logPath:"/log",root:"/r"}).code).toBe("internal");
});

test("the plan client asks again after a hand-over, bounded, and tells the user in both languages",async()=>{
 const written:string[]=[],environment={SEMIO_BUILD_TOOL:"nx"},request={arguments:["run","app:build"],tool:"nx",targets:["app:build"]},frame={t:"refused",code:"handover",retry:"later",message:{en:"hands over",de:"übergibt"}};
 let asked=0;
 const outcome=await requestInvocationPlanV1({root:process.cwd(),request,environment,agent:"agent-1",write:line=>written.push(line),ports:{requestPlanV1:async()=>{asked++;throw new PlanRefusedErrorV1(frame as never);},spawnHostServiceV1:()=>undefined,probeConsentV1:async()=>({state:"unprotected",folder:"Documents"})}}).then(()=>undefined,(error:unknown)=>error);
 expect(asked).toBe(1+CUSTODY_POLICY_V1.maximumStalledHandovers);expect(outcome).toBeDefined();
 expect(written.filter(line=>line.includes("handed over to current code")&&line.includes("an aktuellen Code übergeben")).length).toBe(CUSTODY_POLICY_V1.maximumStalledHandovers);
 let again=0;
 const second=await requestInvocationPlanV1({root:process.cwd(),request,environment,agent:"agent-1",write:()=>undefined,ports:{requestPlanV1:async()=>{if(again++===0)throw new PlanRefusedErrorV1(frame as never);throw new Error("second ask reached");},spawnHostServiceV1:()=>undefined,probeConsentV1:async()=>({state:"unprotected",folder:"Documents"})}}).then(()=>undefined,(error:unknown)=>error);
 expect(again).toBe(2);expect(String((second as Error).message)).toContain("second ask reached");
});

test("the count of hand-overs without progress follows the table",()=>{
 expect(rows.maximum).toBe(CUSTODY_POLICY_V1.maximumStalledHandovers);
 for(const row of rows.cases)expect(stalledHandoversAfterV1({stalled:row.stalled,progressed:row.progressed,maximum:rows.maximum}),row.name).toBe(row.next??undefined);
});

test("a read that keeps progressing is asked again after every hand-over, however many, and ends with its answer instead of a failure",async()=>{
 const written:string[]=[],environment={SEMIO_BUILD_TOOL:"nx"},request={arguments:["run","app:build"],tool:"nx",targets:["app:build"]},frame={t:"refused",code:"handover",retry:"later",message:{en:"hands over",de:"übergibt"}};
 const slices=CUSTODY_POLICY_V1.maximumStalledHandovers*4;let asked=0;
 const outcome=await requestInvocationPlanV1({root:process.cwd(),request,environment,agent:"agent-1",write:line=>written.push(line),ports:{requestPlanV1:async(options:any)=>{
  if(asked++<slices){options.onProgress({phase:"slice",done:1,total:0,observed:true,message:{en:"reading",de:"lese"}});throw new PlanRefusedErrorV1(frame as never);}
  return{reply:{},runtime:{directory:"/unused",tag:"t"},plan:{tasks:[]}};
 },spawnHostServiceV1:()=>undefined,probeConsentV1:async()=>({state:"unprotected",folder:"Documents"})}}).then(()=>undefined,(error:unknown)=>error);
 expect(asked).toBe(slices+1);expect((outcome as {key?:string}).key).toBe("build.invocation.the-host-service-answered-without-a-graph");
 expect(written.filter(line=>line.includes("handed over to current code")).length).toBe(slices);
 let idle=0;
 const stalled=await requestInvocationPlanV1({root:process.cwd(),request,environment,agent:"agent-1",write:()=>undefined,ports:{requestPlanV1:async(options:any)=>{
  options.onProgress({phase:"slice",done:idle,total:0,message:{en:"waiting",de:"warte"}});idle++;throw new PlanRefusedErrorV1(frame as never);
 },spawnHostServiceV1:()=>undefined,probeConsentV1:async()=>({state:"unprotected",folder:"Documents"})}}).then(()=>undefined,(error:unknown)=>error);
 expect(idle).toBe(1+CUSTODY_POLICY_V1.maximumStalledHandovers);expect(stalled).toBeDefined();
});


test("a handover accepts only an answering verified successor in the same checkout and state",async()=>{
 const {verifiedHostSuccessorV1}=await import("../../../🧭️invocation/🔄️reload/📡️successor/🟦️.ts");
 const {default:Ajv}=await import("ajv"),{Database}=await import("bun:sqlite");
 const rows=(await import("./📡️successor.json")).default,schema=(await import("./📡️successor-schema.json")).default,validate=new Ajv().compile(schema);expect(validate(rows)).toBe(true);
 const db=new Database(":memory:"),query=db.query("SELECT NOT ? AND ? AND ? AND ? AS accepted");
 const current="a".repeat(64),next="b".repeat(64),identity={root:"/checkout",state:"/state",implementation:next};
 for(const row of rows){
  const oracle=query.get(Number(row.blocked),Number(row.rootMatches),Number(row.stateMatches),Number(row.answers)) as {accepted:number};
  const result=await verifiedHostSuccessorV1({current,identity,checked:async()=>({implementation:next,...row.blocked?{blocked:"damaged"}:{}}),status:async()=>row.answers?{implementation:next,identity:{...identity,root:row.rootMatches?identity.root:"/other",state:row.stateMatches?identity.state:"/other"}}:undefined});
  expect(Boolean(oracle.accepted),row.name).toBe(row.accepted);expect(result===next,row.name).toBe(row.accepted);
 }
 db.close();
});


test("the real plan client reconnects to an asynchronously identified successor after handover",async()=>{
 const {mkdtempSync,mkdirSync,writeFileSync,rmSync}=await import("node:fs"),{tmpdir}=await import("node:os"),{join}=await import("node:path"),{createServer}=await import("node:net");
 const {hostEndpointsV1}=await import("../../📨️protocol/📍️endpoint/🏠️host/🟨️.mjs"),{createFrameDecoderV1,encodeFrameV1}=await import("../../📨️protocol/🟨️.mjs"),{HOST_POLICY_V1}=await import("../../📨️protocol/🎚️policy/🟨️.mjs"),{requestPlanV1}=await import("../../🚪️client/🛰️plan/🟨️.mjs");
 const directory=mkdtempSync(join(process.platform==="win32"?tmpdir():"/tmp","handover-client-")),env={...process.env,XDG_RUNTIME_DIR:directory,TMPDIR:directory,LOCALAPPDATA:directory},old="a".repeat(64),next="b".repeat(64),servers:any[]=[],sockets=new Set<any>(),seen:string[]=[];
 const controller=new AbortController();let reached!:()=>void;const arrived=new Promise<void>(resolve=>{reached=resolve;});
 try{
  for(const [implementation,isOld] of [[old,true],[next,false]] as const){
   const runtime=hostEndpointsV1(implementation,env);mkdirSync(runtime.directory,{recursive:true,mode:0o700});writeFileSync(runtime.key,Buffer.alloc(32,7),{mode:0o600});
   const server=createServer(socket=>{sockets.add(socket);socket.on("close",()=>sockets.delete(socket));const decoder=createFrameDecoderV1({maximumFrameBytes:HOST_POLICY_V1.maximumFrameBytes,onError:()=>undefined,onFrame:(frame:any)=>{
    if(frame.t==="hello")socket.write(encodeFrameV1({t:"welcome",v:1,features:["plan"],service:{pid:process.pid}}));
    if(frame.t==="plan"){seen.push(implementation);if(isOld)socket.write(encodeFrameV1({t:"refused",id:frame.id,code:"handover",retry:"later",message:{en:"handover",de:"übergabe"}}));else{reached();controller.abort(new Error("observed successor"));}}
   }});socket.on("data",chunk=>decoder.push(chunk));socket.on("error",()=>undefined);});servers.push(server);await new Promise<void>(resolve=>server.listen(runtime.endpoint,resolve));
  }
  const task=requestPlanV1({root:process.cwd(),implementation:old,targets:["app:test"],agent:"fixture",language:"en",environment:env,identify:async()=>next,settled:async()=>next,signal:controller.signal}).catch(()=>undefined);
  await Promise.race([arrived,new Promise<void>((_,reject)=>setTimeout(()=>reject(Error("successor was not reached")),10000))]);await task;
  expect(seen).toEqual([old,next]);
 }finally{controller.abort();for(const socket of sockets)socket.destroy();for(const server of servers)await new Promise<void>(resolve=>server.close(()=>resolve()));rmSync(directory,{recursive:true,force:true});}
},15000);


test("startup follows a verified sealed successor or recomputes the original live identity",async()=>{
 const {startupHostImplementationV1}=await import("../../../🧭️invocation/🔄️reload/📡️successor/🟦️.ts");
 const {default:Ajv}=await import("ajv"),{Database}=await import("bun:sqlite"),rows=(await import("./📡️startup.json")).default,schema=(await import("./📡️startup-schema.json")).default;
 expect(new Ajv().validate(schema,rows)).toBe(true);const db=new Database(":memory:"),query=db.query("SELECT CASE WHEN ? THEN ? ELSE ? END AS result");
 const current="a".repeat(64),live="b".repeat(64),sealed="c".repeat(64);let reads=0;
 for(const row of rows){const oracle=query.get(Number(row.successor),sealed,live) as {result:string};const value=await startupHostImplementationV1({current,verified:async()=>row.successor?sealed:current,liveIdentity:()=>{reads++;return live;}});expect(oracle.result,row.name).toBe(row.choice==="sealed"?sealed:live);expect(value,row.name).toBe(oracle.result);}
 expect(reads).toBe(1);db.close();
});

test("a client following a replaced generation joins a sealed successor instead of refusing, and the end text of a hand-over is whole",async()=>{
 const {successorSpawnV1}=await import("../../../🧭️invocation/🛰️plan/🟦️.ts"),{serviceEndMessageV1}=await import("../../🚪️client/🪦️service-end/🟨️.mjs"),{default:Ajv}=await import("ajv"),{Database}=await import("bun:sqlite"),cases=(await import("./📡️follow.json")).default,schema=(await import("./📡️follow-schema.json")).default;
 expect(new Ajv().validate(schema,cases)).toBe(true);const db=new Database(":memory:"),oracle=db.query("SELECT CASE WHEN ? THEN 1 WHEN ? THEN 1 ELSE 0 END AS alive");
 const grace=60000,original="a".repeat(64),successor="b".repeat(64),runtime={directory:"/d",tag:"t"};
 for(const row of cases){
  const spawned:string[]=[],clock={at:1000},spawn=successorSpawnV1({original,sealed:row.sealed,spawn:(options:{implementation:string})=>{spawned.push(options.implementation);return"spawned";},starting:()=>(row as {startRow?:boolean}).startRow?{alive:()=>true}:undefined,graceMilliseconds:grace,now:()=>clock.at});
  const asked=row.asked==="original"?original:successor,handle=spawn({implementation:asked,runtime});
  if(row.action==="spawn"){expect(handle,row.name).toBe("spawned");expect(spawned,row.name).toEqual([asked]);continue;}
  expect(spawned,row.name).toEqual([]);clock.at+=(row as {elapsed:number}).elapsed;
  const expected=oracle.get(Number(clock.at-1000<grace),Number((row as {startRow:boolean}).startRow)) as {alive:number};
  expect(handle.alive(),row.name).toBe(expected.alive===1);expect(handle.alive(),row.name).toBe((row as {alive:boolean}).alive);
 }
 db.close();
 const handed=serviceEndMessageV1({kind:"replaced"},{count:1,limit:64});
 for(const text of[handed.en,handed.de])expect(text).not.toMatch(/successo[;\s]|Nachfolg[;\s]*$/u);
 expect(handed.en).toContain("follows the successor and keeps what the read finished (follow 1 of 64).");
 expect(serviceEndMessageV1({kind:"replaced",next:"f".repeat(64)},{count:2,limit:64}).en).toContain("implementation ffffffffffff;");
});
