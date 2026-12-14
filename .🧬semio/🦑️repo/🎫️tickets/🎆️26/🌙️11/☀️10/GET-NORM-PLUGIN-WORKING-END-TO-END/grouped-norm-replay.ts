import type {ChildProcess} from "node:child_process";
import {setTimeout as delay} from "node:timers/promises";
import {normBatchVerdictV1,normFullBatchesV1} from "./grouped-norm-verdict.ts";

export type GroupedReplayV1=Readonly<{source:string;cohort:string;routes:readonly string[];port:number;root:string;server:string;suite:string;browserPath:string;environment:NodeJS.ProcessEnv;signal:AbortSignal;readyMs?:number;cleanupMs?:number;fullGate?:boolean}>;
export type GroupedReplayPortsV1=Readonly<{start:(args:readonly string[],environment:NodeJS.ProcessEnv)=>ChildProcess;stop:(child:ChildProcess)=>Promise<void>;probe:(url:string,signal:AbortSignal)=>Promise<boolean>;write:(text:string)=>void}>;

/** 🌐️ Checks that the replay serves an HTML document. */
export async function probeGroupedReplayV1(url:string,owner:AbortSignal):Promise<boolean>{
 try{const response=await fetch(url,{headers:{accept:"text/html"},signal:AbortSignal.any([owner,AbortSignal.timeout(3000)])});await response.body?.cancel();return response.status===200&&/^text\/html(?:\s*;|\s*$)/iu.test(response.headers.get("content-type")??"");}catch{return false;}
}

/** 🧵️ Holds one admitted replay server and its browser suite as a single cancellable operation. */
export async function groupedNormReplayV1(options:GroupedReplayV1,ports:GroupedReplayPortsV1):Promise<number>{
 const {source,cohort,routes,port,server,suite,browserPath,environment,signal}=options;
 signal.throwIfAborted();
 const origin=`http://127.0.0.1:${port}/`,marker=`Standards replay listening on ${origin}`;
 const {NORM_PLAY_HANDOFF_READY:_ready,NORM_PLAY_HANDOFF_RELEASE:_release,...inherited}=environment;
 const common={...inherited,SEMIO_OFFLOAD:"never",SEMIO_TEST_FILE_OFFLOAD:"never",SEMIO_TECH_PLAY_SCOPE:"standards",SEMIO_TECH_PLAY_PORT:String(port),NORM_PLAY_REPLAY_PROFILE:"release",NORM_PLAY_REPLAY_COHORT:cohort,NORM_PLAY_REPLAY_SOURCE:source,NORM_PLAY_SUPERVISED:"1"};
 let serverChild:ChildProcess|undefined,testChild:ChildProcess|undefined,serverClosed=false,testClosed=false,seen=false,line="",serverExit:Promise<{code:number|null;signal:NodeJS.Signals|null;error?:Error}>|undefined;
 const completion=(child:ChildProcess,closed:()=>void)=>new Promise<{code:number|null;signal:NodeJS.Signals|null;error?:Error}>(done=>{
  let settled=false;const finish=(value:{code:number|null;signal:NodeJS.Signals|null;error?:Error})=>{if(settled)return;settled=true;closed();done(value);};
  child.once("error",error=>finish({code:null,signal:null,error}));child.once("close",(code,exitSignal)=>finish({code,signal:exitSignal}));
 });
 const abort=Promise.withResolvers<never>(),cancel=()=>abort.reject(signal.reason??Error("Cancelled"));
 signal.addEventListener("abort",cancel,{once:true});
 void abort.promise.catch(()=>undefined);
 try{
  signal.throwIfAborted();
  serverChild=ports.start([server],common);
  serverExit=completion(serverChild,()=>{serverClosed=true;});
  serverChild.stdout?.on("data",chunk=>{const text=String(chunk);ports.write(text);line+=text;let end;while((end=line.indexOf("\n"))>=0){const value=line.slice(0,end).replace(/\r$/u,"");line=line.slice(end+1);if(value===marker)seen=true;}if(line.length>65536)line=line.slice(-65536);});
  serverChild.stderr?.on("data",chunk=>ports.write(String(chunk)));
  const deadline=Date.now()+(options.readyMs??900000);
  while(true){
   signal.throwIfAborted();
   if(Date.now()>=deadline)throw Error("Replay server readiness timed out");
   const state=await Promise.race([serverExit.then(value=>({kind:"exit" as const,value})),abort.promise,delay(Math.min(250,Math.max(1,deadline-Date.now()))).then(()=>({kind:"poll" as const}))]);
   if(state.kind==="exit")throw Error(`Replay server exited before readiness: ${state.value.error?.message??state.value.code??state.value.signal}`);
   if(Date.now()>=deadline)throw Error("Replay server readiness timed out");
   if(seen&&await Promise.race([ports.probe(origin,signal),serverExit.then(()=>false),abort.promise])){if(Date.now()>=deadline)throw Error("Replay server readiness timed out");break;}
  }
  signal.throwIfAborted();
  for(const batch of options.fullGate?normFullBatchesV1:[routes]){
   let passed=false,lastCode=1;
   for(let attempt=1;attempt<=(options.fullGate?3:1);attempt++){
    signal.throwIfAborted();testClosed=false;
    const verdict=options.fullGate?normBatchVerdictV1(batch):undefined;
    if(verdict)ports.write(`\nNorm batch ${batch.join(",")} attempt ${attempt}/3\n`);
    testChild=ports.start(["tools","exec","--light","bun","--","test",suite],{...common,PLAYWRIGHT_BASE_URL:origin,NORM_ROUTE_IDS:batch.join(","),PLAYWRIGHT_BROWSERS_PATH:browserPath});
    testChild.stdin?.on("error",()=>{});testChild.stdin?.end();
    testChild.stdout?.on("data",chunk=>{const text=String(chunk);ports.write(text);verdict?.push(0,text);});testChild.stderr?.on("data",chunk=>{const text=String(chunk);ports.write(text);verdict?.push(1,text);});
    const testExit=completion(testChild,()=>{testClosed=true;});
    const outcome=await Promise.race([testExit.then(value=>({kind:"test" as const,value})),serverExit.then(value=>({kind:"server" as const,value})),abort.promise]);
    if(outcome.kind==="server")throw Error(`Replay server exited during tests: ${outcome.value.error?.message??outcome.value.code??outcome.value.signal}`);
    if(outcome.value.error)throw outcome.value.error;
    lastCode=outcome.value.code??1;
    const checked=verdict?.finish();passed=lastCode===0&&(checked?.ok??true);
    if(checked)ports.write(`Norm batch ${batch.join(",")} attempt ${attempt}: ${passed?"PASS":"FAIL"} (exit ${lastCode}; missing/invalid: ${checked.missing.join(" | ")||"none"}; unexpected: ${checked.unexpected.join(" | ")||"none"})\n`);
    if(passed)break;
   }
   if(!passed)return lastCode||1;
  }
  return 0;
 }finally{
  signal.removeEventListener("abort",cancel);
  try{if(testChild&&!testClosed)await ports.stop(testChild);}
  finally{if(serverChild&&!serverClosed){
   serverChild.stdin?.on("error",()=>{});serverChild.stdin?.end();
   await Promise.race([new Promise<void>(done=>serverChild!.once("close",()=>done())),delay(options.cleanupMs??10000)]);
   if(!serverClosed){await ports.stop(serverChild);if(options.fullGate)throw Error("Replay server required forced cleanup");}
  }if(options.fullGate&&serverExit&&serverClosed){const result=await serverExit;if(result.error||result.code!==0)throw Error(`Replay server cleanup failed: ${result.error?.message??result.code??result.signal}`);}}
 }
}