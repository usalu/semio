/** ⏱️ Law: a tool hook is a declared step: it speaks every heartbeat in both languages with the tool, the step and the seconds of its bound, it is stopped at its bound with the typed bilingual refusal even when it ignores its signal, a cancellation of the caller is not a timeout, and a verification that timed out is a refusal of the setup, never a missing tool that is provisioned again. */
import {expect,test} from "bun:test";
import {verifyToolV1,type ToolContextV1,type ToolRowV1} from "../../🟦️.ts";
import {TOOL_HOOK_POLICY_V1,ToolHookHeldV1,ToolHookTimeoutV1,runToolHookBoundedV1,toolHookSafePhaseV1} from "../🟦️.ts";

const sleep=(milliseconds:number)=>new Promise<void>(done=>setTimeout(done,milliseconds));
const request=(signal:AbortSignal=new AbortController().signal)=>({tool:"tectonic",step:"verify" as const,script:"C:\\semio\\print\\toolchain\\script.ts",signal});

test("the verify step is declared with a bound of sixty heartbeats, half the stage timeout, above the longest silent verification seen, and an English and a German name",()=>{
 expect(TOOL_HOOK_POLICY_V1.steps.verify.boundMilliseconds).toBe(60*TOOL_HOOK_POLICY_V1.heartbeatMilliseconds);expect(TOOL_HOOK_POLICY_V1.steps.verify.boundMilliseconds).toBeGreaterThan(1730000);expect(TOOL_HOOK_POLICY_V1.steps.verify.boundMilliseconds).toBe(3600000/2);
 expect(TOOL_HOOK_POLICY_V1.steps.verify.en).not.toBe(TOOL_HOOK_POLICY_V1.steps.verify.de);
});

test("a hook that finishes in time returns its value and says nothing",async()=>{
 const lines:string[]=[];
 expect(await runToolHookBoundedV1(request(),async()=>"ok",{say:line=>lines.push(line),heartbeatMilliseconds:20,boundMilliseconds:500})).toBe("ok");
 await sleep(60);expect(lines).toEqual([]);
});

test("a slow hook speaks every heartbeat in both languages with the tool, the step, the seconds and the bound",async()=>{
 const lines:string[]=[];
 expect(await runToolHookBoundedV1(request(),async()=>{for(const began=Date.now();lines.length<6&&Date.now()-began<10000;)await sleep(10);return 7;},{say:line=>lines.push(line),heartbeatMilliseconds:30,boundMilliseconds:900000})).toBe(7);
 expect(lines.length).toBeGreaterThanOrEqual(6);expect(lines.length%2).toBe(0);
 expect(lines[0]).toContain("tectonic: verifying the pinned tool / Prüfung des gepinnten Werkzeugs");expect(lines[0]).toContain(" of 900 s;");expect(lines[0]).toContain("script.ts");
 expect(lines[1]).toContain("tectonic: verifying the pinned tool / Prüfung des gepinnten Werkzeugs");expect(lines[1]).toContain(" von 900 s;");
});

test("a hook that never ends and ignores its signal is stopped at its bound with the typed refusal in both languages, and its signal fires",async()=>{
 let seen:AbortSignal|undefined;const started=Date.now();
 const failure=await runToolHookBoundedV1(request(),signal=>{seen=signal;return new Promise<never>(()=>undefined);},{say:()=>undefined,heartbeatMilliseconds:20,boundMilliseconds:150}).catch(error=>error as ToolHookTimeoutV1);
 expect(failure).toBeInstanceOf(ToolHookTimeoutV1);expect(failure.name).toBe("ToolHookTimeout");expect(Date.now()-started).toBeLessThan(2000);expect(seen!.aborted).toBe(true);expect(seen!.reason).toBe(failure);
 expect(failure.texts.en).toContain("tectonic");expect(failure.texts.en).toContain("verifying the pinned tool");expect(failure.texts.en).toContain("within 0 s");
 expect(failure.texts.de).toContain("Prüfung des gepinnten Werkzeugs");expect(failure.texts.de).toContain("innerhalb von 0 s");expect(failure.texts.en).not.toBe(failure.texts.de);
});

test("a cancellation of the caller passes through unchanged and is never the timeout",async()=>{
 const caller=new AbortController(),reason=new Error("stage cancelled");
 const running=runToolHookBoundedV1(request(caller.signal),signal=>new Promise<never>((_,reject)=>signal.addEventListener("abort",()=>reject(signal.reason),{once:true})),{say:()=>undefined,heartbeatMilliseconds:20,boundMilliseconds:5000});
 caller.abort(reason);
 expect(await running.catch(error=>error)).toBe(reason);
});

const row={id:"tectonic",summary:{en:"x",de:"x"},pin:{format:"value",value:"0.16.9"},probe:{mode:"hook",arguments:[],pattern:""},locate:[{kind:"hook"}],setup:{kind:"script",script:"s.ts",prepare:["prepare"],verify:["verify"]}} as unknown as ToolRowV1;
const contextOf=(hook:ToolContextV1["hook"])=>({root:"/x",environment:{},hook}) as unknown as ToolContextV1;

test("a verification that timed out is a refusal of the setup, a verification that failed is still a missing tool",async()=>{
 const signal=new AbortController().signal;
 await expect(verifyToolV1(row,contextOf(async()=>{throw new ToolHookTimeoutV1("tectonic","verify","s.ts",1800000);}),signal)).rejects.toBeInstanceOf(ToolHookTimeoutV1);
 expect(await verifyToolV1(row,contextOf(async()=>({found:null,location:null})),signal)).toMatchObject({status:"missing"});
 expect(await verifyToolV1(row,contextOf(async()=>{throw new Error("hook broke");}),signal)).toMatchObject({status:"failed",message:"hook broke"});
 expect(await verifyToolV1(row,contextOf(async()=>({found:"0.16.9",location:"s.ts"})),signal)).toMatchObject({status:"ok"});
});

test("the system tool context runs the verify hook of a script tool only through the bounded step",async()=>{
 const {readFileSync}=await import("node:fs"),{join}=await import("node:path"),source=readFileSync(join(import.meta.dir,"../../⌨️command/🟦️.ts"),"utf8");
 expect(source).toContain('runToolHookBoundedV1({tool: row.id, step: "verify"');
 expect(source).toContain("withOwnedCommandChannelV1(process.execPath,args,root");expect(source).toContain("captureOwnedCommandV1(process.execPath,args,root");expect(source).toContain("toolHookSafePhaseV1(row.id,\"verify\",line)");
});

test("only authored Tectonic phases leave captured hook output",()=>{
 const phase="[tool-hook-phase] tectonic verify material";expect(toolHookSafePhaseV1("tectonic","verify",phase)).toBe(phase);
 for(const row of [["tectonic","verify",phase+" secret"],["other","verify",phase],["tectonic","verify","[tool-hook-phase] tectonic verify token=secret"],["tectonic","verify","arbitrary failure"]])expect(toolHookSafePhaseV1(row[0]!,row[1]!,row[2]!)).toBeUndefined();
});

test("the actual tool context forwards only safe child phases and keeps failure status",async()=>{
 const {systemToolContextV1}=await import("../../⌨️command/🟦️.ts"),{createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1}=await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),{relative}=await import("node:path"),{fileURLToPath}=await import("node:url");
 const script=relative(process.cwd(),fileURLToPath(new URL("./🧫️hook.ts",import.meta.url))).replaceAll("\\","/"),lines:string[]=[],write=process.stderr.write;
 process.stderr.write=((chunk:unknown)=>{lines.push(String(chunk));return true;}) as typeof process.stderr.write;
 try{await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:tool-phase",maximumElapsedMilliseconds:10000},{},Date.now()),async original=>{const control=createIssuedResourceControlV1(original,"test:tool-hook",5000),context=systemToolContextV1(process.cwd(),control,process.env);
  const selected={...row,setup:{kind:"script" as const,script,prepare:[] as string[],verify:["verify"]}};expect(await context.hook(selected,"0.16.9",control.signal)).toMatchObject({found:"0.16.9"});
  const failed={...selected,setup:{...selected.setup,verify:["failure"]}};expect(await context.hook(failed,"0.16.9",control.signal)).toMatchObject({found:null});
 });}finally{process.stderr.write=write;}
 const expected=["admission-requested","admission-granted","spawned","channel-open"].map(phase=>`[tool-hook-parent] tectonic verify ${phase}\n`);
 expect(lines.filter(line=>line.includes("[tool-hook-parent]"))).toEqual([...expected,...expected]);
 expect(lines.filter(line=>line.includes("[tool-hook-phase]"))).toEqual(["[tool-hook-phase] tectonic verify material\n","[tool-hook-phase] tectonic verify material\n"]);expect(lines.join("")).not.toContain("secret");
});

const queued=(over:Record<string,unknown>={})=>({say:()=>undefined,heartbeatMilliseconds:20,boundMilliseconds:60,queueBoundMilliseconds:200,...over});

test("a hook that waits in the queue for host capacity is not cut by the bound of the verify step, which counts only from its admission",async()=>{
 const started=Date.now();
 const value=await runToolHookBoundedV1(request(),async(_signal,phase)=>{phase.queued();await sleep(150);phase.admitted();await sleep(20);return "verified";},queued());
 expect(value).toBe("verified");expect(Date.now()-started).toBeGreaterThanOrEqual(150);
 const after=await runToolHookBoundedV1(request(),(signal,phase)=>{phase.queued();phase.admitted();return new Promise<never>(()=>undefined);},queued({boundMilliseconds:80})).catch(error=>error as Error);
 expect(after).toBeInstanceOf(ToolHookTimeoutV1);
});

test("a queued hook speaks held by memory guard with the consumer in both languages, in the declared step form the supervisor reads as progress",async()=>{
 const lines:string[]=[];
 const waited=runToolHookBoundedV1(request(),(signal,phase)=>{phase.queued();return new Promise<never>((_,reject)=>signal.addEventListener("abort",()=>reject(signal.reason),{once:true}));},queued({say:(line:string)=>lines.push(line),held:()=>"wininit.exe (38800 MB, 452 processes)",queueBoundMilliseconds:120})).catch(error=>error as Error);
 const failure=await waited;
 expect(failure).toBeInstanceOf(ToolHookHeldV1);
 const english=lines.filter(line=>line.includes(" of ")),german=lines.filter(line=>line.includes(" von "));
 expect(english.length).toBeGreaterThanOrEqual(2);expect(german.length).toBeGreaterThanOrEqual(2);
 for(const line of english)expect(line).toContain("held by memory guard: wininit.exe (38800 MB, 452 processes)");
 for(const line of german)expect(line).toContain("vom Speicherwächter gehalten: wininit.exe (38800 MB, 452 processes)");
 const queue=TOOL_HOOK_POLICY_V1.steps.queue;
 expect(english[0]).toContain(`tectonic: ${queue.en} / ${queue.de} (`);
 expect(/^\[tools\] [^:]+: (.+? \/ .+?) \(.*\): (\d+) of (\d+) s;/u.test(english[0]!)).toBe(true);
});

test("a queued hook without a holder says it waits for host capacity and that nothing failed",async()=>{
 const lines:string[]=[];
 await runToolHookBoundedV1(request(),(signal,phase)=>{phase.queued();return new Promise<never>((_,reject)=>signal.addEventListener("abort",()=>reject(signal.reason),{once:true}));},queued({say:(line:string)=>lines.push(line),held:()=>undefined,queueBoundMilliseconds:80})).catch(()=>undefined);
 expect(lines[0]).toContain("waits for host capacity");expect(lines[0]).toContain("nothing has failed");expect(lines[0]).not.toContain("held by memory guard");
});

test("the queue ends with the typed state held by memory guard, not with the timeout of the tool, and names the consumer in both languages",async()=>{
 const cleared:string[]=[];
 const failure=await runToolHookBoundedV1(request(),(signal,phase)=>{phase.queued();return new Promise<never>(()=>undefined);},queued({queueBoundMilliseconds:90,boundMilliseconds:10,held:()=>"wininit.exe (38800 MB, 452 processes)",queuedSince:{read:()=>undefined,write:()=>undefined,clear:()=>{cleared.push("clear");}}})).catch(error=>error as ToolHookHeldV1);
 expect(failure).toBeInstanceOf(ToolHookHeldV1);expect(failure).not.toBeInstanceOf(ToolHookTimeoutV1);expect(failure.name).toBe("ToolHookHeld");
 expect(failure.texts.en).toContain("held by memory guard: wininit.exe (38800 MB, 452 processes)");expect(failure.texts.en).toContain("Nothing failed");
 expect(failure.texts.de).toContain("vom Speicherwächter gehalten: wininit.exe (38800 MB, 452 processes)");expect(failure.texts.de).toContain("Nichts ist fehlgeschlagen");
 expect(failure.consumer).toBe("wininit.exe (38800 MB, 452 processes)");expect(cleared.length).toBeGreaterThan(0);
});

test("the queue counts from the first moment the machine queued the hook, also across attempts, and a cancellation keeps that moment",async()=>{
 let since:number|undefined;const written:number[]=[];
 const port={read:()=>since,write:(value:number)=>{since=value;written.push(value);},clear:()=>{since=undefined;}};
 const caller=new AbortController(),reason=new Error("stage cancelled");
 const first=runToolHookBoundedV1(request(caller.signal),(signal,phase)=>{phase.queued();return new Promise<never>((_,rejected)=>signal.addEventListener("abort",()=>rejected(signal.reason),{once:true}));},queued({queuedSince:port,queueBoundMilliseconds:5000}));
 await sleep(70);caller.abort(reason);
 expect(await first.catch(error=>error)).toBe(reason);
 expect(written.length).toBe(1);expect(since).toBe(written[0]);
 const earlier=Date.now()-5000+60;since=earlier;
 const second=await runToolHookBoundedV1(request(),(signal,phase)=>{phase.queued();return new Promise<never>(()=>undefined);},queued({queuedSince:port,queueBoundMilliseconds:5000,held:()=>"other"})).catch(error=>error as Error);
 expect(second).toBeInstanceOf(ToolHookHeldV1);expect(second.message).toContain("other");
});

test("the supervisor never reads the queue wait as a silent stage: its heartbeat is a step line with the seconds of the queue bound",async()=>{
 const {readyStepOfV1}=await import("../../../🌐️remote-execution/🛰️sidecar/🚦️ready/🌲️process-tree/🟦️.ts");
 const lines:string[]=[];
 await runToolHookBoundedV1(request(),(signal,phase)=>{phase.queued();return new Promise<never>(()=>undefined);},queued({say:(line:string)=>lines.push(line),held:()=>"x",queueBoundMilliseconds:70,heartbeatMilliseconds:15})).catch(()=>undefined);
 const step=readyStepOfV1([lines[0]!]);
 expect(step).toBeDefined();expect(step!.bound).toBeGreaterThanOrEqual(0);expect(step!.seconds).toBeGreaterThanOrEqual(0);expect(step!.text).toBe(TOOL_HOOK_POLICY_V1.steps.queue.en+" / "+TOOL_HOOK_POLICY_V1.steps.queue.de);
});
