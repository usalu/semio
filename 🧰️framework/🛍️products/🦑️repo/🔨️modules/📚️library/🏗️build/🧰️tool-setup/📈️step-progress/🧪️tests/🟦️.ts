/** 📈️ Law: tool provisioning is a set of declared, watched steps: every heartbeat names the tool, the step, the bytes where known and the quiet seconds of the bound in both languages in the form the ready supervisor reads as a step line; a step without progress for its bound is stopped with the typed bilingual refusal that names tool and step, even when it ignores its signal; progress (a report, a switched step, a changed measurement) restarts the quiet time; a stalled step of a retryable kind is tried again a bounded number of times; a cancellation of the caller is never a stall. */
import {expect,setDefaultTimeout,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,withRequestedIssuedResourceControlV1,withScriptProcessEnvelope} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {readyStepOfV1} from "../../../🌐️remote-execution/🛰️sidecar/🚦️ready/🌲️process-tree/🟦️.ts";
import tree from "../../../🌐️remote-execution/🛰️sidecar/🚦️ready/🌲️process-tree/🧬️schema/🔣️.json" with {type:"json"};
import {setupToolsV1,type ToolContextV1,type ToolRowV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import {TOOL_STEP_POLICY_V1,ToolStepStalledV1,retryToolStepV1,runToolStepV1,toolStepAttemptsV1,toolStepLineV1,watchDependencyPreparationV1,watchToolStepV1,type ToolStepNameV1,type ToolStepPortsV1} from "../🟦️.ts";

setDefaultTimeout(30000);
const python=testPythonV1(),here=import.meta.dir;
const patterns=(tree as unknown as {definitions:{Policy:{const:{stepLinePatterns:string[]}}}}).definitions.Policy.const.stepLinePatterns;

const clock=()=>{
 let now=1_000_000;const beats:(()=>void)[]=[],lines:string[]=[];
 const ports:ToolStepPortsV1={now:()=>now,every:(_milliseconds,run)=>{beats.push(run);return()=>{beats.splice(beats.indexOf(run),1);};},say:line=>lines.push(line)};
 return{ports,lines,beats,advance:(seconds:number)=>{now+=seconds*1000;},tick:()=>{for(const beat of [...beats])beat();}};
};
const settle=async()=>{for(let turn=0;turn<20;turn++)await Promise.resolve();};
const never=()=>new Promise<never>(()=>undefined);
const signal=()=>new AbortController().signal;

test("the oracle in Python agrees with the table on every stall decision, attempt count and heartbeat line, and the supervisor reads every line as the step it names",()=>{
 if(python===null)throw new Error("A Python 3 interpreter is required for the independent implementation");
 const run=spawnSync(python,["-I",join(here,"🐍️.py")],{input:JSON.stringify({policy:join(here,"../🧬️schema/🔣️.json"),sdkSource:join(here,"../../../../⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🔗️derivative/🧬️schema/🔣️.json"),dependencyInstall:join(here,"../../../../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧬️schema/📥️install.json"),patterns,stalled:fixture.stalled,attempts:fixture.attempts,lines:fixture.lines,dependencyActivity:fixture.dependencyActivity}),encoding:"utf8"});
 if(run.status!==0)throw new Error(run.stderr);
 const oracle=JSON.parse(run.stdout) as {stalled:boolean[];attempts:number[];lines:{en:string;de:string}[];parsed:Record<"en"|"de",{step:string;done:number;bound:number}|null>[];dependencyActivity:boolean[]};
 expect(oracle.stalled).toEqual(fixture.stalled.map(row=>row.expect));
 expect(oracle.attempts).toEqual(fixture.attempts.map(row=>row.expect));
 expect(oracle.dependencyActivity).toEqual(fixture.dependencyActivity.map(row=>row.counts));
 fixture.stalled.forEach((row,index)=>expect(row.quiet>=TOOL_STEP_POLICY_V1.steps[row.step as ToolStepNameV1].stallSeconds,String(index)).toBe(row.expect));
 fixture.attempts.forEach(row=>expect(toolStepAttemptsV1(row.kind)).toBe(row.expect));
 fixture.lines.forEach((row,index)=>{
  for(const language of ["en","de"] as const){
   const line=toolStepLineV1(language,{tool:row.tool,step:row.step as ToolStepNameV1,quietSeconds:row.quiet,boundSeconds:row.bound,progress:row.progress});
   expect(line).toBe(oracle.lines[index]![language]);
   const read=readyStepOfV1([line]);
   expect(read).toEqual({text:`${TOOL_STEP_POLICY_V1.steps[row.step as ToolStepNameV1].en} / ${TOOL_STEP_POLICY_V1.steps[row.step as ToolStepNameV1].de}`,seconds:row.quiet,bound:row.bound});
   expect(oracle.parsed[index]![language]).toEqual({step:read!.text,done:row.quiet,bound:row.bound});
  }
 });
});

test("every declared step has English and German names that differ, a stall bound below the stage timeout and a heartbeat that fits inside the bound",()=>{
 for(const [name,step] of Object.entries(TOOL_STEP_POLICY_V1.steps)){
  expect(step.en,name).not.toBe(step.de);expect(step.stallSeconds*1000,name).toBeLessThanOrEqual(3_600_000/2);expect(step.stallSeconds*1000,name).toBeGreaterThan(TOOL_STEP_POLICY_V1.heartbeatMilliseconds);
 }
 expect(Object.values(TOOL_STEP_POLICY_V1.attempts).every(count=>count>=1&&count<=2)).toBe(true);
});

test("a step that finishes in time returns its value; a slow one speaks every beat in both languages with the tool, the step, the bytes and the quiet seconds",async()=>{
 const time=clock();
 const running=runToolStepV1({tool:"chromium",step:"download",signal:signal()},async(_stop,report)=>{report.advance({received:52428800,total:104857600});await settle();time.advance(40);time.tick();await settle();return 7;},time.ports);
 expect(await running).toBe(7);
 expect(time.lines).toEqual([
  "[tools] chromium: downloading / Herunterladen (50 of 100 MB): 40 of 600 s; no progress counted since the last byte, file or line",
  "[tools] chromium: downloading / Herunterladen (50 von 100 MB): 40 von 600 s; kein Fortschritt seit dem letzten Byte, der letzten Datei oder Zeile"
 ]);
 expect(time.beats).toEqual([]);
});

test("a step that never ends and ignores its signal is stopped at its bound with the typed refusal that names tool, step and bound in both languages, and its signal fires",async()=>{
 const time=clock();let seen:AbortSignal|undefined;
 const running=runToolStepV1({tool:"chromium",step:"download",signal:signal()},stop=>{seen=stop;return never();},time.ports).catch(error=>error as ToolStepStalledV1);
 await settle();time.advance(599);time.tick();await settle();expect(seen!.aborted).toBe(false);
 time.advance(1);time.tick();
 const failure=await running;
 expect(failure).toBeInstanceOf(ToolStepStalledV1);expect(failure.name).toBe("ToolStepStalled");expect(seen!.reason).toBe(failure);
 expect(failure.texts.en).toContain("chromium");expect(failure.texts.en).toContain("\"downloading\"");expect(failure.texts.en).toContain("600 s");
 expect(failure.texts.de).toContain("\"Herunterladen\"");expect(failure.texts.de).toContain("600 s");expect(failure.texts.en).not.toBe(failure.texts.de);
 expect(time.beats).toEqual([]);
});

test("progress restarts the quiet time: a report, a switched step and a changed measurement keep a slow step alive, an unchanged measurement does not",async()=>{
 const time=clock();let bytes=10;
 const ports:ToolStepPortsV1={...time.ports,measure:async()=>bytes};
 const outcome=runToolStepV1({tool:"go",step:"download",signal:signal()},async(_stop,report)=>{
  time.advance(500);time.tick();await settle();
  report.advance({received:1});time.advance(500);time.tick();await settle();
  report.enter("extract");time.advance(800);time.tick();await settle();
  bytes=20;time.tick();await settle();
  time.advance(800);time.tick();await settle();
  return "alive";
 },ports);
 expect(await outcome).toBe("alive");
 const stuck=clock();
 const stalled=runToolStepV1({tool:"go",step:"extract",signal:signal()},()=>never(),{...stuck.ports,measure:async()=>5}).catch(error=>error as ToolStepStalledV1);
 await settle();
 for(let beat=0;beat<40;beat++){stuck.advance(30);stuck.tick();await settle();}
 const failure=await stalled;
 expect(failure).toBeInstanceOf(ToolStepStalledV1);expect(failure.step).toBe("extract");expect(failure.boundSeconds).toBe(900);
});

test("a cancellation of the caller ends the call with its own reason, also when the step ignores its signal, and is never a stall",async()=>{
 const time=clock(),caller=new AbortController(),reason=new Error("stage cancelled");
 const running=runToolStepV1({tool:"go",step:"install",signal:caller.signal},()=>never(),time.ports).catch(error=>error);
 await settle();caller.abort(reason);
 expect(await running).toBe(reason);expect(time.beats).toEqual([]);
});

test("a watched phase ends when it says so and refuses with the typed refusal when it never does",async()=>{
 const time=clock(),watch=watchToolStepV1({tool:"dependencies",step:"prepare",signal:signal()},time.ports);
 time.advance(1000);time.tick();await settle();watch.finish();await watch.settled;expect(time.beats).toEqual([]);
 const hung=clock(),second=watchToolStepV1({tool:"dependencies",step:"prepare",signal:signal()},hung.ports);
 const refusal=second.settled.catch(error=>error as ToolStepStalledV1);
 hung.advance(1800);hung.tick();
 const failure=(await refusal) as ToolStepStalledV1;
 expect(failure).toBeInstanceOf(ToolStepStalledV1);expect(failure.tool).toBe("dependencies");expect(failure.step).toBe("prepare");
});

test("the dependency prepare watchdog counts advancing issued counters and cancels its actual operation on silence",async()=>{
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"fixture:dependency-watch",maximumElapsedMilliseconds:0},{},Date.now()),async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"dependency-prepare",0),time=clock();
  const watch=watchDependencyPreparationV1(control,time.ports);
  let ownedSignal:AbortSignal|undefined;
  const running=watch.run(async owned=>{
   ownedSignal=owned.signal;
   await control.publish({resource:"javascript-installed-paths:900000",mode:"shared",elapsedMs:0});
   await control.publish({resource:"nx:source-verification:200000",mode:"shared",elapsedMs:0});
   for(const row of fixture.dependencyActivity){
    time.advance(10);
    await withRequestedIssuedResourceControlV1(owned,0,async child=>{await child.publish({resource:row.resource,mode:("mode" in row?row.mode:"shared") as "shared"|"exclusive",elapsedMs:0});});
    time.tick();
    expect(time.lines.at(-2)?.includes("): 0 of")).toBe(row.counts);
   }
   await new Promise<void>((_,reject)=>owned.signal.addEventListener("abort",()=>reject(owned.signal.reason),{once:true}));
  }).catch(error=>error);
  await settle();
  for(let turn=0;turn<fixture.dependencyActivity.length*4&&time.lines.length<fixture.dependencyActivity.length*2;turn++)await settle();
  expect(time.lines.length).toBe(fixture.dependencyActivity.length*2);
  time.advance(1800);time.tick();
  const error=await running;
  expect(error).toBeInstanceOf(ToolStepStalledV1);
  expect(ownedSignal?.reason).toBe(error);
  expect(control.signal.aborted).toBe(false);
  await watch.settled.catch(()=>undefined);
  expect(time.beats).toEqual([]);
 });
});

test("the dependency prepare heartbeat names the counted steps and their total instead of no size known",async()=>{
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"fixture:dependency-units",maximumElapsedMilliseconds:0},{},Date.now()),async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"dependency-prepare",0),time=clock(),watch=watchDependencyPreparationV1(control,time.ports);
  let release:()=>void=()=>undefined;
  const running=watch.run(async owned=>{
   await withRequestedIssuedResourceControlV1(owned,0,async child=>{await child.publish({resource:"native-artifact-input-read:16386",mode:"exclusive",elapsedMs:0});});time.tick();
   await withRequestedIssuedResourceControlV1(owned,0,async child=>{await child.publish({resource:"native-artifact-input-verification:1525/9000",mode:"exclusive",elapsedMs:0});});time.tick();
   await new Promise<void>(resolve=>{release=resolve;});return "done";
  });
  for(let turn=0;turn<8&&time.lines.length<4;turn++)await settle();
  expect(time.lines).toEqual(["[tools] dependencies: preparing the stores / Vorbereitung der Speicher (16386 steps counted): 0 of 1800 s; no progress counted since the last byte, file or line","[tools] dependencies: preparing the stores / Vorbereitung der Speicher (16386 Schritte gezählt): 0 von 1800 s; kein Fortschritt seit dem letzten Byte, der letzten Datei oder Zeile","[tools] dependencies: preparing the stores / Vorbereitung der Speicher (1525 of 9000 steps): 0 of 1800 s; no progress counted since the last byte, file or line","[tools] dependencies: preparing the stores / Vorbereitung der Speicher (1525 von 9000 Schritten): 0 von 1800 s; kein Fortschritt seit dem letzten Byte, der letzten Datei oder Zeile"]);
  release();expect(await running).toBe("done");watch.finish();
 });
});

test("the open store ends the dependency watchdog while the owned operation continues",async()=>{
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"fixture:dependency-open",maximumElapsedMilliseconds:0},{},Date.now()),async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"dependency-prepare",0),time=clock(),watch=watchDependencyPreparationV1(control,time.ports);
  let release:()=>void=()=>undefined,ownedSignal:AbortSignal|undefined;
  const running=watch.run(async owned=>{ownedSignal=owned.signal;watch.finish();await new Promise<void>(resolve=>{release=resolve;});return "opened";});
  await settle();await watch.settled;
  time.advance(1800);time.tick();
  expect(ownedSignal?.aborted).toBe(false);expect(time.beats).toEqual([]);
  release();expect(await running).toBe("opened");
 });
});

test("a stalled step is tried again up to the attempts of its kind with the backoff, told in both languages; the last stall, other failures and cancellations end the call unchanged",async()=>{
 const waits:number[]=[],lines:string[]=[],ports={say:(line:string)=>lines.push(line),wait:async(milliseconds:number)=>{waits.push(milliseconds);}};
 const stall=()=>new ToolStepStalledV1("chromium","install",1800);
 let calls=0;
 expect(await retryToolStepV1({tool:"chromium",attempts:2,signal:signal()},async number=>{calls++;if(number===1)throw stall();return "second";},ports)).toBe("second");
 expect([calls,waits]).toEqual([2,[5000]]);
 expect(lines).toEqual(["chromium: the step \"installing\" stalled; trying again in 5 s (attempt 2 of 2).","chromium: der Schritt \"Installation\" ist ins Stocken geraten; neuer Versuch in 5 s (Versuch 2 von 2)."]);
 calls=0;
 await expect(retryToolStepV1({tool:"chromium",attempts:2,signal:signal()},async()=>{calls++;throw stall();},ports)).rejects.toBeInstanceOf(ToolStepStalledV1);
 expect(calls).toBe(2);
 calls=0;
 await expect(retryToolStepV1({tool:"go",attempts:1,signal:signal()},async()=>{calls++;throw stall();},ports)).rejects.toBeInstanceOf(ToolStepStalledV1);
 expect(calls).toBe(1);
 calls=0;
 await expect(retryToolStepV1({tool:"chromium",attempts:2,signal:signal()},async()=>{calls++;throw new Error("broken");},ports)).rejects.toThrow("broken");
 expect(calls).toBe(1);
 const caller=new AbortController();calls=0;
 await expect(retryToolStepV1({tool:"chromium",attempts:2,signal:caller.signal},async()=>{calls++;caller.abort(new Error("stop"));throw stall();},ports)).rejects.toThrow("stop");
 expect(calls).toBe(1);
});

const scriptRow=(id:string)=>({id,summary:{en:"x",de:"x"},pin:{format:"value",value:"1.2.3"},probe:{mode:"hook",arguments:[],pattern:""},locate:[{kind:"hook"}],setup:{kind:"script",script:"s.ts",prepare:["prepare"],verify:["verify"]}}) as unknown as ToolRowV1;
const machine=(hook:ToolContextV1["hook"]):ToolContextV1=>Object.freeze({
 root:"/repo",toolsRoot:"/repo/.cache/t",platform:"linux" as NodeJS.Platform,environment:{SEMIO_LANGUAGE:"en"},home:"/home/dev",
 read:()=>{throw new Error("no file");},exists:()=>false,list:()=>[],resolvePackage:()=>"/x/package.json",
 capture:async()=>{throw new Error("none");},provisioned:()=>undefined,hook
});
const spin=async(time:ReturnType<typeof clock>)=>{for(let turn=0;turn<80&&time.beats.length===0;turn++)await settle();};

test("the setup of a script tool whose installer hangs stops at the bound of its step, is tried again once and then refuses with the typed refusal that names tool and step",async()=>{
 const time=clock(),retried:string[]=[];let installs=0;
 const attempt=setupToolsV1([scriptRow("chromium")],machine(async()=>({found:null,location:null})),async()=>{installs++;return never();},signal(),()=>undefined,undefined,{steps:time.ports,retry:{say:line=>retried.push(line),wait:async()=>undefined}}).catch(error=>error)as Promise<ToolStepStalledV1>;
 for(let stall=0;stall<2;stall++){await spin(time);time.advance(1800);time.tick();await settle();}
 const failure=(await attempt) as ToolStepStalledV1;
 expect(installs).toBe(2);expect(retried).toHaveLength(2);
 expect(failure).toBeInstanceOf(ToolStepStalledV1);expect([failure.tool,failure.step,failure.boundSeconds]).toEqual(["chromium","install",1800]);
});

test("a native tool is not tried again after a stall (its in-process work cannot be taken back), the refusal ends the setup at once",async()=>{
 const time=clock();let installs=0;
 const row={...scriptRow("go"),setup:{kind:"native",tool:"go"}} as unknown as ToolRowV1;
 const attempt=setupToolsV1([row],machine(async()=>({found:null,location:null})),async()=>{installs++;return never();},signal(),()=>undefined,undefined,{steps:time.ports}).catch(error=>error as ToolStepStalledV1);
 await spin(time);time.advance(1800);time.tick();
 expect(await attempt).toBeInstanceOf(ToolStepStalledV1);expect(installs).toBe(1);
});

test("a provisioner reports download, extract and install through the reporter: the heartbeat names the step it is in and the cleanup runs before the first tool and after each provisioning",async()=>{
 const time=clock(),events:string[]=[];let present=false;
 const row=scriptRow("chromium");
 const context=machine(async()=>({found:present?"1.2.3":null,location:"s"}));
 await setupToolsV1([row],context,async(_row,_pin,_stop,report)=>{
  report.enter("download",209715200);report.advance({received:104857600});time.advance(30);time.tick();
  report.enter("extract");time.tick();present=true;
 },signal(),line=>events.push(line),undefined,{steps:time.ports,cleanup:async()=>{events.push("cleanup");}});
 expect(events.filter(line=>line==="cleanup")).toHaveLength(2);expect(events[0]).toBe("cleanup");
 expect(time.lines.some(line=>line.includes("downloading / Herunterladen (100 of 200 MB): 30 of 600 s"))).toBe(true);
 expect(time.lines.some(line=>line.includes("extracting / Entpacken (no size known): 0 of 900 s"))).toBe(true);
});

test("the preflight of a tool runs before its provisioner and its refusal ends the setup without a download",async()=>{
 let installs=0;const refusal=new Error("disk short");
 await expect(setupToolsV1([scriptRow("chromium")],machine(async()=>({found:null,location:null})),async()=>{installs++;},signal(),()=>undefined,undefined,{preflight:()=>{throw refusal;}})).rejects.toBe(refusal);
 expect(installs).toBe(0);
});
