/** 🧪️ The light front: its line protocol, what it loads, the order of claims at the handover, and a preparer or client that leaves in every phase. */
import {afterEach,describe,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawn,type ChildProcess} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,rmSync,unlinkSync,writeFileSync,chmodSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {PassThrough,Writable} from "node:stream";
import {createHash} from "node:crypto";
import {createMcpModelCopyStoreV1} from "../../📦️component-models/🔗️copies/🟦️.ts";
import {publishedCargoArtifactDirectoryV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📤️published/🟦️.ts";
import {mcpHandoverProgramV1} from "../🤝️protocol/🟦️.ts";
import {createWarmMcpTimersV1,serveWarmMcpGateway,WarmMcpGateway} from "../../🚪️gateway/🟦️.ts";
import gatewaySchema from "../../🚪️gateway/🧬️schema/🔣️.json";
import {createInterface} from "node:readline";
import {createMcpClaimLedgerV1,observeMcpFrontTreeV1,serveMcpFrontV1} from "../🟦️.ts";
import {claimMcpResourceV1,readMcpFrontMessageV1,readMcpPreparerMessageV1} from "../🤝️protocol/🟦️.ts";
import {acquireFreshResourceLeaseV1,acquireQueuedResourceLease} from "../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "./🔣️.json" with {type:"json"};

const here=import.meta.dir,root=join(here,"../../../../../../../.."),resource="native-fixed-image:front-test";
const cleanups:(()=>void|Promise<void>)[]=[];
afterEach(async()=>{for(const cleanup of cleanups.splice(0).reverse())await cleanup();});

const scratch=()=>{const directory=realpathSync(mkdtempSync(join(tmpdir(),"mcp-front-")));cleanups.push(()=>rmSync(directory,{recursive:true,force:true}));return directory;};
const until=async(condition:()=>boolean,label:string,milliseconds=15000)=>{const end=Date.now()+milliseconds;while(!condition()){if(Date.now()>end)throw Error("Timed out: "+label);await Bun.sleep(20);}};
const alive=(pid:number)=>{try{process.kill(pid,0);return true;}catch{return false;}};
const exclusive=async(directory:string,name=resource):Promise<boolean>=>{
 try{(await acquireFreshResourceLeaseV1({directory,resource:name,mode:"exclusive",signal:new AbortController().signal})).release();return true;}catch{return false;}
};

function other(directory:string,mode:"shared"|"exclusive"){
 const child=spawn(process.execPath,[join(here,"👶️writer.ts"),directory,resource,mode],{stdio:["pipe","pipe","inherit"]}),lines:string[]=[];
 createInterface({input:child.stdout!}).on("line",line=>lines.push(line));
 cleanups.push(()=>void child.kill("SIGKILL"));
 return Object.assign(lines,{leave:()=>void child.stdin!.end()});
}

type Frame={id?:number;method?:string;result?:any;error?:any};
function front(setup:Record<string,unknown>={},idleMilliseconds=60000,directory=scratch(),restartPausesMilliseconds:number[]=[20],claim?:typeof claimMcpResourceV1){
 const log=join(directory,"log.jsonl"),input=new PassThrough(),output=new PassThrough(),frames:Frame[]=[];
 createInterface({input:output}).on("line",line=>frames.push(JSON.parse(line)));
 const events=()=>existsSync(log)?readFileSync(log,"utf8").split("\n").filter(Boolean).map(line=>JSON.parse(line) as{event:string;pid:number;path?:string}):[];
 const done=serveMcpFrontV1({root,extra:[],env:{...process.env,SEMIO_OS_MCP_BIN:"",MCP_FRONT_TEST_LOG:log,MCP_FRONT_TEST:JSON.stringify({directory,resource,command:process.execPath,args:[join(here,"👶️server.ts")],copy:false,...setup})},input,output,
  preparer:{command:process.execPath,args:[join(here,"👶️preparer.ts")]},book:async()=>{},copies:join(directory,"copies"),claim,policy:{idleMilliseconds,exitMilliseconds:5000,restartPausesMilliseconds,headMilliseconds:100,headQuietMilliseconds:400}});
 let id=0;
 const send=(method:string,params:object={},notification=false)=>{input.write(JSON.stringify({jsonrpc:"2.0",...notification?{}:{id:++id},method,params})+"\n");return id;};
 const ask=async(method:string,params:object={})=>{const asked=send(method,params);await until(()=>frames.some(frame=>frame.id===asked&&!frame.method),method);return frames.find(frame=>frame.id===asked&&!frame.method)!;};
 const open=async()=>{await ask("initialize",{protocolVersion:"2025-06-18",capabilities:{},clientInfo:{name:"t",version:"0"}});send("notifications/initialized",{},true);};
 let left=false;
 const leave=async()=>{left=true;input.end();return done;};
 cleanups.push(async()=>{if(!left)await leave();for(const row of events())if(alive(row.pid))process.kill(row.pid,"SIGKILL");});
 const call=(name:string)=>ask("tools/call",{name,arguments:{}});
 const count=(event:string)=>events().filter(row=>row.event===event).length;
 const gone=()=>events().every(row=>!alive(row.pid));
 return {directory,frames,events,count,open,ask,call,send,leave,gone};
}

describe("protocol",()=>{
 test("both sides admit exactly the authored lines, as ajv does",()=>{
  const ajv=new Ajv({strict:false});ajv.addSchema(schema,"front");
  for(const[side,read,definition]of[["preparer",readMcpPreparerMessageV1,"PreparerMessage"],["front",readMcpFrontMessageV1,"FrontMessage"]] as const){
   const third=ajv.getSchema("front#/definitions/"+definition)!;
   for(const row of vectors.lines[side]){
    expect([row.line,read(row.line)!==undefined]).toEqual([row.line,row.valid]);
    let parsed:unknown;try{parsed=JSON.parse(row.line);}catch{continue;}
    expect([row.line,third(parsed)]).toEqual([row.line,row.valid]);
   }
  }
 });
});

describe("weight",()=>{
 /** ⚖️ The modules a child loads for `source` beyond those an empty child of this test already holds (the guard every test hands on to its children). */
 const loads=(source:string):string[]=>{
  const held=(probe:string)=>(JSON.parse(Bun.spawnSync([process.execPath,"-e",probe+"process.stdout.write(JSON.stringify(Object.keys(require.cache)))"]).stdout.toString()) as string[]).map(path=>path.replaceAll("\\","/")),own=new Set(held(""));
  return held(`await import(${JSON.stringify(source)});`).filter(path=>!own.has(path));
 };
 test("the front loads no heavy module",()=>{
  const loaded=loads(join(here,"../🟦️.ts"));
  expect(loaded.length).toBeGreaterThan(5);
  expect(loaded.filter(path=>vectors.imports.forbidden.some(part=>path.includes(part)))).toEqual([]);
  expect(loaded.length).toBeLessThanOrEqual(vectors.imports.maximumModules);
 });
 test("the exchange loads nothing heavy before it hands over",()=>{
  const loaded=loads(join(here,"../🔀️exchange/🟦️.ts"));
  expect(loaded.length).toBeGreaterThan(3);
  expect(loaded.filter(path=>vectors.imports.forbidden.some(part=>path.includes(part)))).toEqual([]);
 });
});

describe("claims",()=>{
 test("a set is held until its last user drops it",async()=>{
  let live=0;
  const ledger=createMcpClaimLedgerV1((async()=>{live++;return{release:()=>{live--;}};}) as never),claims=[{directory:"d",resource:"a",mode:"shared"}] as const;
  const served=await ledger.take(claims,new AbortController().signal),child=ledger.retain(claims);
  served();served();
  expect([ledger.size,live]).toEqual([1,1]);
  child();
  expect([ledger.size,live]).toEqual([0,0]);
 });
 test("a claim is taken past a waiting writer, where the arrival queue would not let it",async()=>{
  const directory=scratch(),signal=new AbortController().signal;
  const holder=other(directory,"shared");
  await until(()=>holder.includes("acquired"),"holder");
  const lines=other(directory,"exclusive");
  await until(()=>lines.includes("asking"),"writer");await Bun.sleep(800);
  await expect(acquireQueuedResourceLease({directory,resource,mode:"shared",owner:"0123456789abcdef",sharedCohort:true,signal,timeoutMs:500})).rejects.toThrow();
  const taken=await claimMcpResourceV1({directory,resource,mode:"shared"},signal);
  holder.leave();await Bun.sleep(400);
  expect([...lines]).toEqual(["asking"]);
  taken.release();
  await until(()=>lines.includes("acquired"),"writer acquires");
 },30000);
});

describe("handover",()=>{
 test("the front holds before the preparer lets go and a writer waits until the client leaves",async()=>{
  const directory=scratch(),order:string[]=[],session=front({letGo:true},500,directory);
  await session.open();
  await until(()=>session.count("claimed")===1,"claim");order.push("preparer-claims");
  const lines=other(directory,"exclusive");
  await until(()=>lines.includes("asking"),"writer");order.push("writer-waits");
  await until(()=>session.count("let-go")===1,"let go");order.push("front-holds","preparer-lets-go");
  await until(()=>session.count("ended")===1,"preparer retires");order.push("preparer-ends");
  expect((await session.ask("tools/list")).result.tools).toHaveLength(1);
  await Bun.sleep(400);
  expect([...lines]).toEqual(["asking"]);order.push("writer-waits");
  await session.leave();order.push("client-leaves");
  await until(()=>lines.includes("acquired"),"writer acquires");order.push("writer-acquires");
  expect(order).toEqual(vectors.scenarios[0]!.order!);
  expect(session.gone()).toBe(true);
 },60000);

 for(const scenario of vectors.scenarios.filter(row=>row.die))test(`a preparer that dies ${scenario.die} the handover leaves a served client and no lock`,async()=>{
  const session=front({die:scenario.die},60000);
  await session.open();
  expect((await session.call("fake")).result.content).toBeDefined();
  await until(()=>session.count("died")===1,"death");
  await until(()=>session.count("started")===scenario.preparers,"preparers");
  if(scenario.die!=="after")await until(()=>session.count("ready")>=1,"ready");
  expect((await session.call("fake")).result.content).toBeDefined();
  expect(session.count("server")).toBe(1);
  expect(await exclusive(session.directory)).toBe(false);
  expect(await session.leave()).toBe(0);
  expect(session.gone()).toBe(true);
  expect(await exclusive(session.directory)).toBe(true);
 },60000);

 test("a preparer that always dies is given up and the client is told",async()=>{
  const session=front({die:"always"},60000);
  await session.open();
  expect((await session.call("fake")).error.message).toContain("unavailable");
  await session.leave();
  expect(session.gone()).toBe(true);
  expect(await exclusive(session.directory)).toBe(true);
 },60000);

 for(const scenario of vectors.scenarios.filter(row=>row.leave))test(`a client that leaves once the preparer ${scenario.leave} leaves nothing behind`,async()=>{
  const session=front({stage:scenario.stage},60000);
  await session.open();
  await until(()=>session.count(scenario.leave!)>=1,scenario.leave!);
  expect(await session.leave()).toBe(0);
  await until(session.gone,"processes");
  expect(await exclusive(session.directory)).toBe(true);
 },60000);
});

describe("model copies",()=>{
 const files=["📦️component.wasm","🔣️.json"];
 const sweep=(directory:string)=>createMcpModelCopyStoreV1(join(directory,"copies")).sweep();
 const copies=(directory:string):string[]=>{const parent=join(directory,"copies","browser","prototype","component-models");try{return readdirSync(parent).flatMap(plugin=>readdirSync(join(parent,plugin)));}catch{return[];}};
 for(const scenario of vectors.copies)test(`${scenario.id}: the server has its copies or none starts, and nothing stays behind`,async()=>{
  const directory=scratch(),source=join(directory,"image","browser","prototype","component-models","f".repeat(24),"1".repeat(24));
  mkdirSync(source,{recursive:true});for(const file of files)writeFileSync(join(source,file),file);
  const claimed=new Map<string,{directory:string;resource:string}>(),said:string[]=[],write=process.stderr.write;
  process.stderr.write=((chunk:string|Uint8Array)=>{said.push(String(chunk));return true;}) as typeof write;
  cleanups.push(()=>{process.stderr.write=write;});
  let session!:ReturnType<typeof front>;
  const claim:typeof claimMcpResourceV1=async(row,signal)=>{
   if(scenario.sweepFirst){
    await until(()=>session.count("died")>=(scenario.die==="lost"?session.count("started"):1)&&session.events().filter(event=>event.event==="died").every(event=>!alive(event.pid)),"preparer killed");
    if(row.resource.startsWith("mcp-model-copy")&&(!claimed.size||scenario.die==="lost"))while(copies(directory).length){await sweep(directory);await Bun.sleep(5);}
   }
   claimed.set(row.resource,row);
   return claimMcpResourceV1(row,signal);
  };
  let cleaning=true;
  const cleaner=(async()=>{while(cleaning){await sweep(directory);await Bun.sleep(10);}})();
  cleanups.push(async()=>{cleaning=false;await cleaner;});
  session=front({die:scenario.die,copies:{root:join(directory,"copies"),source,files}},scenario.idle??60000,directory,[20,40],claim);
  await session.open();
  const answer=await session.call("copies");
  if(scenario.served){
   expect(answer.result.content[0].text).toBe("true");
   await until(()=>session.count("ended")>=(scenario.idle?1:0)&&session.count("copied")>=scenario.preparers,"preparers");
   await Bun.sleep(300);
   expect((await session.call("copies")).result.content[0].text).toBe("true");
   expect(copies(directory)).toEqual(["1".repeat(24)]);
   expect([...claimed.keys()].map(name=>name.split(":")[0]).sort()).toEqual(["mcp-model-copy","native-fixed-image"]);
   for(const row of claimed.values())expect(await exclusive(row.directory,row.resource)).toBe(false);
  }else expect(answer.error.message).toContain("unavailable");
  expect(session.count("server")).toBe(scenario.served?1:0);
  expect(session.count("server-without-copies")).toBe(0);
  if(scenario.reported!==undefined)expect(said.join("").includes("Missing component model")).toBe(scenario.reported);
  expect(await session.leave()).toBe(0);
  cleaning=false;await cleaner;
  await until(session.gone,"processes");
  expect(copies(directory)).toEqual([]);
  for(const row of claimed.values())expect(await exclusive(row.directory,row.resource)).toBe(true);
 },60000);
});

describe("bounds",()=>{
 test("a failing preparation is started once per pause and then no more",async()=>{
  const session=front({die:"always"},60000,scratch(),[20,40,80]);
  await session.open();
  expect((await session.call("fake")).error.message).toContain("unavailable");
  await Bun.sleep(600);
  expect(session.count("started")).toBe(4);
  await session.leave();
  expect(session.gone()).toBe(true);
 },60000);

 test("a client that stops reading ends the session instead of growing the buffer",async()=>{
  const input=new PassThrough(),output=new Writable({write(){}}),diagnostics=new PassThrough();
  let said="";diagnostics.on("data",chunk=>{said+=chunk;});
  const done=serveWarmMcpGateway({stage:()=>new Promise<number>(()=>{}),command:()=>"",args:[],cwd:root,env:{},input,output,diagnostics,bounds:{clientBytes:1024,diagnosticBytes:1048576}});
  for(let id=1;id<=200;id++)input.write(JSON.stringify({jsonrpc:"2.0",id,method:"ping"})+"\n");
  expect(await done).toBe(1);
  expect(output.writableLength).toBeLessThan(2048);
  expect(said).toContain("has not read");expect(said).toContain("nicht gelesen");
 },60000);
});

describe("small bounds",()=>{
 test("a timer that ran or was cancelled is forgotten",async()=>{
  const timers=createWarmMcpTimersV1();
  for(let at=0;at<100;at++)timers.schedule(1000,()=>{})();
  for(let at=0;at<100;at++)timers.schedule(1,()=>{});
  timers.schedule(60000,()=>{});
  await until(()=>timers.size()===1,"timers ran");
  timers.clear();
  expect(timers.size()).toBe(0);
 });

 test("more unanswered requests than the bound end the session with a line and answer none twice",()=>{
  const replies:{id?:unknown}[]=[],lines:string[]=[],abandoned:string[]=[],cap=gatewaySchema.definitions.Buffers.const.unansweredIds;
  const gateway=new WarmMcpGateway({toClient:frame=>void replies.push(frame),startServer:()=>{throw Error("none");},log:line=>void lines.push(line),abandon:reason=>void abandoned.push(reason),unansweredIds:cap});
  const expire=(id:number)=>{(gateway as never as{deadlines:Map<number,()=>void>}).deadlines.set(id,()=>{});(gateway as never as{expire(frame:object,id:number):void}).expire({jsonrpc:"2.0",id,method:"tools/list"},id);};
  for(let id=0;id<cap;id++)expire(id);
  expect([abandoned.length,replies.length]).toEqual([0,cap]);
  expire(cap);
  expect([abandoned.length,replies.length]).toEqual([1,cap]);
  expect(lines[0]).toContain("unanswered");expect(lines[0]).toContain("unbeantwortet");
 });

 test("progress lines nobody reads are dropped and counted",async()=>{
  const waiting:(()=>void)[]=[],written:string[]=[];
  const diagnostics=new Writable({write(chunk,_encoding,done){written.push(String(chunk));waiting.push(done);}});
  let log=(_line:string)=>{},settle=(_status:number)=>{};
  const input=new PassThrough(),done=serveWarmMcpGateway({stage:progress=>{log=progress;return new Promise<number>(resolve=>{settle=resolve;});},command:()=>"",args:[],cwd:root,env:{},input,output:new PassThrough(),diagnostics,bounds:{clientBytes:1048576,diagnosticBytes:64}});
  await Bun.sleep(20);
  for(let at=0;at<100;at++)log(`line ${at} ${"x".repeat(40)}`);
  for(let round=0;round<20&&waiting.length;round++){waiting.splice(0).forEach(next=>next());await Bun.sleep(1);}
  log("after");
  for(let round=0;round<20&&waiting.length;round++){waiting.splice(0).forEach(next=>next());await Bun.sleep(1);}
  const all=written.join("");
  expect(all).toContain("progress lines dropped");expect(all).toContain("after");
  expect(all.split("\n").filter(line=>line.startsWith("line ")).length).toBeLessThan(10);
  input.end();settle(0);
  await done;
 });
});

describe("model heads",()=>{
 const names=["sketch","cad","gis"];
 for(const scenario of vectors.heads)test(`heads ${scenario.id}: ${scenario.preparers} preparer(s), then none`,async()=>{
  const directory=scratch(),write=(rows:Record<string,string|undefined>)=>{for(const[name,generation]of Object.entries(rows))writeFileSync(join(directory,name+".head.json"),JSON.stringify({version:1,generation,previous:[]}));};
  write(Object.fromEntries(names.map(name=>[name,"a"])));
  const session=front({heads:names,stale:scenario.stale,gate:scenario.during!==undefined},200,directory);
  await session.open();
  await until(()=>session.count("ended")===1,"first preparer retires");
  if(scenario.during)writeFileSync(join(directory,"hold"),"");
  for(const rows of scenario.writes){write(rows);await Bun.sleep(150);}
  if(scenario.during){
   await until(()=>session.count("claimed")===2,"second preparer");
   for(const rows of scenario.during)write(rows);
   rmSync(join(directory,"hold"));
  }
  await until(()=>session.count("ended")===scenario.preparers,"preparers");
  await Bun.sleep(1200);
  expect(session.count("started")).toBe(scenario.preparers);
  expect((await session.call("fake")).result.content[0].text).toBe(scenario.names);
  await session.leave();
  expect(session.gone()).toBe(true);
 },60000);
});

describe("booking",()=>{
 type Grant={pid:number;operation:string;reservedMegabytes:number;observedMegabytes:number|null;nestedIn?:string};
 const rows=(directory:string):Grant[]=>{try{return readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json")).map(name=>JSON.parse(readFileSync(join(directory,"grants",name),"utf8")));}catch{return[];}};
 test("a preparer books beside its front and its memory is measured once",async()=>{
  const directory=scratch(),environment:NodeJS.ProcessEnv={...process.env,SEMIO_HOST_CAPACITY_DIRECTORY:directory};
  delete environment.SEMIO_HOST_CAPACITY_GRANT;delete environment.SEMIO_HOST_CAPACITY;
  const child=spawn(process.execPath,[join(here,"👶️booking.ts"),"front","300","600"],{env:environment,stdio:["pipe","pipe","inherit"]});
  cleanups.push(()=>void child.kill("SIGKILL"));
  let out="";child.stdout!.on("data",data=>out+=data);
  await until(()=>out.includes("\n"),"preparer admitted",30000);
  const pids=JSON.parse(out.split("\n")[0]!) as{front:number;preparer:number};
  const row=(pid:number)=>rows(directory).find(grant=>grant.pid===pid);
  await until(()=>(row(pids.preparer)?.observedMegabytes??0)>=300,"preparer measured",20000);
  await Bun.sleep(1500);
  expect(rows(directory)).toHaveLength(2);
  expect(row(pids.preparer)).toMatchObject({operation:"interactive-service",reservedMegabytes:600});
  expect(row(pids.preparer)!.nestedIn).toBeUndefined();
  expect(row(pids.front)!.observedMegabytes!).toBeLessThan(200);
  child.stdin!.end();
  await until(()=>rows(directory).length===0,"ledger empty",20000);
 },60000);
 test("a preparer the ledger nested inside another grant stays counted in the front",async()=>{
  const directory=scratch(),held=spawn(process.execPath,["-e","const memory=Buffer.alloc(200*1048576,1);process.stdout.write(\"held\");setInterval(()=>memory[0],1000)"],{stdio:["ignore","pipe","inherit"]});
  cleanups.push(()=>void held.kill("SIGKILL"));
  await new Promise(done=>held.stdout!.once("data",done));
  const without=(await observeMcpFrontTreeV1(directory,[held.pid!]))!;
  mkdirSync(join(directory,"grants"));writeFileSync(join(directory,"grants","x.json"),JSON.stringify({pid:held.pid,nestedIn:"y"}));
  const nested=(await observeMcpFrontTreeV1(directory,[held.pid!]))!;
  expect(nested-without).toBeGreaterThanOrEqual(150);
 },30000);
});

describe("later work",()=>{
 test("a missing model starts the preparer again and the server is swapped",async()=>{
  const session=front({},200);
  await session.open();
  await until(()=>session.count("ended")===1,"first preparer retires");
  expect((await session.call("model")).result.isError).toBe(true);
  await until(()=>session.count("server")===2,"swapped server");
  await until(()=>session.frames.filter(frame=>frame.method==="notifications/tools/list_changed").length>=2,"list changed");
  expect((await session.call("model")).result.content[0].text).toContain("sketch");
  expect(session.count("started")).toBe(2);
  expect(await exclusive(session.directory,"artifact:sketch")).toBe(false);
  await until(()=>session.count("ended")===2,"second preparer retires");
  await session.leave();
  expect(session.gone()).toBe(true);
  expect(await exclusive(session.directory,"artifact:sketch")).toBe(true);
 },60000);

 test("a changed publication starts the preparer again",async()=>{
  const directory=scratch(),watch=join(directory,"published");
  writeFileSync(watch,"one");writeFileSync(join(directory,".semio-artifact.json"),JSON.stringify({version:1,files:["published"]}));
  const session=front({watch},200,directory);
  await session.open();
  await until(()=>session.count("ended")===1,"first preparer retires");
  writeFileSync(watch,"two, longer");
  await until(()=>session.count("server")===2,"swapped server",30000);
  expect((await session.call("fake")).result.content).toBeDefined();
  await session.leave();
  expect(session.gone()).toBe(true);
 },60000);

 test("ten publications in a row start no build: only the first start of a session builds, and each new program is served",async()=>{
  const directory=scratch(),watch=join(directory,"published");
  writeFileSync(watch,"program");writeFileSync(join(directory,".semio-artifact.json"),JSON.stringify({version:1,files:["published"]}));
  const session=front({watch},200,directory);
  await session.open();
  await until(()=>session.count("ended")===1,"first preparer retires");
  for(let round=1;round<=10;round++){
   writeFileSync(watch,"program"+"!".repeat(round));
   await until(()=>session.count("admits")===round&&session.count("ended")===round+1&&session.count("server")===round+1,`publication ${round}`,40000);
  }
  expect([session.count("builds"),session.count("admits"),session.count("server")]).toEqual([1,10,11]);
  await session.leave();
  expect(session.gone()).toBe(true);
 },400000);

 test("a preparation that admits nothing is asked again after growing waits, not at once and not never",async()=>{
  const directory=scratch(),watch=join(directory,"published");
  writeFileSync(watch,"one");writeFileSync(join(directory,".semio-artifact.json"),JSON.stringify({version:1,files:["published"]}));
  const session=front({watch},100,directory,[300,900]);
  await session.open();
  await until(()=>session.count("ended")===1,"first preparer retires");
  writeFileSync(join(directory,"refuse"),"");writeFileSync(watch,"two, longer");
  await until(()=>session.count("refused")===1,"first refusal",30000);
  await Bun.sleep(150);
  expect(session.count("refused")).toBe(1);
  await until(()=>session.count("refused")===2,"asked again",40000);
  unlinkSync(join(directory,"refuse"));
  await until(()=>session.count("server")===2,"swapped server",60000);
  await session.leave();
  expect(session.gone()).toBe(true);
 },120000);

 test("the front watches the published file and calls what differs from the admitted bytes stale",()=>{
  const directory=scratch(),manifest=join(directory,"Cargo.toml"),store=join(directory,"store"),bytes="program",digest=createHash("sha256").update(bytes).digest("hex");
  const published=publishedCargoArtifactDirectoryV1(store,manifest,"prototype"),pinned=join(store,"pinned","o","prototype",digest,"mcp");
  for(const [folder,name,text] of [[published,"mcp",bytes],[dirname(pinned),"mcp",bytes]] as const){mkdirSync(folder,{recursive:true});writeFileSync(join(folder,name),text);}
  const probe={complete:()=>true,fingerprint:(path:string)=>`seen ${path}`},ask=(path=pinned,sum=digest)=>mcpHandoverProgramV1(path,sum,manifest,"prototype",probe);
  expect(ask()).toEqual({watch:join(published,"mcp"),fingerprint:`seen ${join(published,"mcp")}`});
  writeFileSync(join(published,"mcp"),"newer program");
  expect(ask()?.fingerprint).toBe("stale");
  expect(ask(join(directory,"elsewhere","mcp"))).toBeUndefined();
  expect(mcpHandoverProgramV1(pinned,digest,manifest,"prototype",{...probe,complete:()=>false})).toBeUndefined();
 });

 test.skipIf(process.platform==="win32")("the server runs from the front's own copy, which ends with the session",async()=>{
  const directory=scratch(),binary=join(directory,"server.ts");
  writeFileSync(binary,`#!${process.execPath}\n`+readFileSync(join(here,"👶️server.ts"),"utf8"));chmodSync(binary,0o755);
  const session=front({command:binary,args:[],copy:true},200,directory);
  await session.open();
  await until(()=>session.count("ended")===1&&session.count("server")===1,"preparer retires");
  const path=session.events().find(row=>row.event==="server")!.path!;
  expect(path).not.toBe(binary);
  expect(existsSync(path)).toBe(true);
  await session.leave();
  expect(existsSync(path)).toBe(false);
 },60000);
});
