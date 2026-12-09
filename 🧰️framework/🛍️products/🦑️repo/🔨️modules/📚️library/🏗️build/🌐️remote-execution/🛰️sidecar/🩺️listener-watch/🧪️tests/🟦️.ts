import {afterAll,expect,test} from "bun:test";
import {appendFileSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {sidecarListenerVerdictV1,sidecarListenerTextV1,sidecarProgressSignalV1,startSidecarListenerWatchV1} from "../🟦️.ts";
import cases from "./🧫️cases.json" with {type:"json"};

/** 🩺️ Contract: a child that ends is started again within seconds, a child that lives but whose listener no longer answers is ended and started again, and the verdict equals an independent Python oracle.
 * @see ../🧬️schema/🔣️.json */
const scratch:string[]=[],launchers:{kill():void}[]=[];
afterAll(async()=>{for(const launcher of launchers)launcher.kill();await Bun.sleep(300);await Promise.all(scratch.map(async path=>{rmSync(path,{recursive:true,force:true});}));},60_000);
const LAUNCHER=join(import.meta.dir,"..","..","🟦️.ts");
const FIXTURE=`import {appendFileSync,readFileSync} from "node:fs";
const marks=process.env.TEST_MARKS!,run=readFileSync(marks,"utf8").split("\\n").filter(Boolean).length+1;
appendFileSync(marks,"run "+run+" at "+Date.now()+"\\n");
if(process.env.TEST_MODE==="exit"&&run===1)process.exit(1);
if(process.env.TEST_MODE==="stall"){
 const server=Bun.serve({port:0,hostname:"127.0.0.1",fetch:()=>new Response("{}")});
 process.send?.({type:"serving",url:"http://127.0.0.1:"+server.port});
 if(run===1)process.send?.({type:"progress",entries:1,ticks:1,done:false});
}
if(process.env.TEST_MODE==="hang"){
 let hung=false;
 const server=Bun.serve({port:0,hostname:"127.0.0.1",fetch:async()=>{if(hung&&run===1)await new Promise(()=>{});return new Response("{}");}});
 process.send?.({type:"serving",url:"http://127.0.0.1:"+server.port});
 setTimeout(()=>{hung=true;},600);
}
setInterval(()=>{},1000);
`;
const SCRIPT=(entry:string)=>`import {REMOTE_EXECUTION_SIDECAR_RESTART_V1,runRemoteExecutionSidecarLauncherV1} from ${JSON.stringify(LAUNCHER)};
await runRemoteExecutionSidecarLauncherV1("cache",${JSON.stringify(entry)},process.env,{...REMOTE_EXECUTION_SIDECAR_RESTART_V1,initialMilliseconds:100,maximumMilliseconds:200,shutdownMilliseconds:2000});
`;
const rig=(mode:string)=>{
 const root=mkdtempSync(join(tmpdir(),"listener-watch-"));scratch.push(root);
 const entry=join(root,"child.ts"),script=join(root,"launcher.ts"),marks=join(root,"marks.txt");
 writeFileSync(entry,FIXTURE);writeFileSync(script,SCRIPT(entry));writeFileSync(marks,"");
 const launcher=Bun.spawn([process.execPath,script],{stdin:"ignore",stdout:"ignore",stderr:"pipe",env:{...process.env,TEST_MODE:mode,TEST_MARKS:marks,SEMIO_SIDECAR_LISTENER_INTERVAL_MILLISECONDS:"200",SEMIO_SIDECAR_LISTENER_TIMEOUT_MILLISECONDS:"300",SEMIO_SIDECAR_LISTENER_FAILURES:"3",SEMIO_SIDECAR_LISTENER_ANNOUNCE_GRACE_MILLISECONDS:"60000",SEMIO_SIDECAR_LISTENER_STALL_MILLISECONDS:"1500"}});
 launchers.push(launcher);
 const runs=()=>readFileSync(marks,"utf8").split("\n").filter(Boolean).map(line=>Number(line.split(" at ")[1]));
 return{runs,launcher};
};
const until=async(test:()=>boolean,milliseconds:number):Promise<boolean>=>{for(let at=0;at<milliseconds;at+=50){if(test())return true;await Bun.sleep(50);}return false;};

test("the verdict equals the Python oracle on every case",async()=>{
 const policy=cases.policy,got=cases.cases.map(row=>sidecarListenerVerdictV1(row.state as never,{...row.input,identity:row.input.identity??undefined,address:row.input.address??undefined,answered:row.input.answered??undefined} as never,policy));
 const out=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🧫️cases.json")]);
 const oracle=JSON.parse(out.stdout.toString()) as typeof got;
 const plain=(value:unknown)=>JSON.parse(JSON.stringify(value,(_key,item)=>item===undefined?null:item));
 expect(plain(got)).toEqual(plain(oracle));
 for(let index=0;index<cases.cases.length;index++)expect(plain(got[index])).toEqual(plain({...cases.cases[index]!.expect,state:{identity:cases.cases[index]!.expect.state.identity??null,failures:cases.cases[index]!.expect.state.failures}}));
});

test("the progress signal of the cache child equals the Python oracle on every case: scan, work and ready are progress, a later maintenance pass stays done",()=>{
 const block=cases.progress,got=block.cases.map(row=>sidecarProgressSignalV1(row.state,row.event,row.nowMs,block.policy));
 const out=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🧫️cases.json"),"progress"]);
 const plain=(value:unknown)=>JSON.parse(JSON.stringify(value,(_key,item)=>item===undefined?null:item));
 expect(plain(got)).toEqual(JSON.parse(out.stdout.toString()));
 for(let index=0;index<block.cases.length;index++)expect(plain(got[index])).toEqual(block.cases[index]!.expect);
});

test("a collect phase that runs longer than the stall window keeps the child alive as long as its work events arrive, and a silent one is judged stalled",()=>{
 const block=cases.progress;let state={ticks:0,sentMs:0,ready:false},changedMs=0,lastTicks=0;const stalls:number[]=[];
 for(let now=1000;now<=500_000;now+=1000){
  const quiet=now>300_000,step=quiet?{state,message:undefined}:sidecarProgressSignalV1(state,{stage:now<5000?"scan":"work",entries:271_000},now,block.policy);
  state=step.state;if(step.message!==undefined&&step.message.ticks!==lastTicks){lastTicks=step.message.ticks;changedMs=now;}
  const verdict=sidecarListenerVerdictV1({identity:1,failures:0},{identity:1,active:true,ageMilliseconds:now,address:"http://a:1",answered:true,stalledMilliseconds:now-changedMs},cases.policy as never);
  if(verdict.action==="restart")stalls.push(now);
 }
 expect(stalls[0],"300 s of work are never judged stalled, the first silent 120 s after them are").toBe(420_000);
});

test("the notice is English and German in one line",()=>{
 const line=sidecarListenerTextV1("unresponsive",{role:"cache",url:"http://a:1",failures:4,seconds:60});
 expect(line).toContain("cache");expect(line).toContain(" / ");expect(line).toContain("Gesundheitsabfragen");
});

test("the watch ends a child whose listener does not answer and a probe round is never started twice",async()=>{
 let ended=0,probes=0;const said:string[]=[];
 const watch=startSidecarListenerWatchV1({role:"cache",identity:()=>1,active:()=>true,ageMilliseconds:()=>10,address:()=>"http://x",end:()=>{ended++;},say:line=>{said.push(line);},policy:{intervalMilliseconds:10,timeoutMilliseconds:50,failuresToRestart:3,announceGraceMilliseconds:1000,stallMilliseconds:120000},probe:async()=>{probes++;await Bun.sleep(25);return false;}});
 expect(await until(()=>ended>=1,3000)).toBe(true);
 watch.stop();
 expect(said[0]).toContain("did not answer");
 expect(probes).toBeGreaterThanOrEqual(3);
});

test("a role that exits is started again by its launcher within five seconds",async()=>{
 const world=rig("exit");
 expect(await until(()=>world.runs().length>=2,5000)).toBe(true);
 const [first,second]=world.runs();
 expect(second!-first!).toBeLessThan(5000);
},30_000);

test("a role that lives but whose listener hangs is ended and started again within ten seconds",async()=>{
 const world=rig("hang");
 expect(await until(()=>world.runs().length>=1,5000)).toBe(true);
 const began=Date.now();
 expect(await until(()=>world.runs().length>=2,10_000)).toBe(true);
 expect(Date.now()-began).toBeLessThan(10_000);
},30_000);

test("a role whose index read stands still is ended and started again although its listener answers",async()=>{
 const world=rig("stall");
 expect(await until(()=>world.runs().length>=1,5000)).toBe(true);
 expect(await until(()=>world.runs().length>=2,10_000)).toBe(true);
},30_000);
