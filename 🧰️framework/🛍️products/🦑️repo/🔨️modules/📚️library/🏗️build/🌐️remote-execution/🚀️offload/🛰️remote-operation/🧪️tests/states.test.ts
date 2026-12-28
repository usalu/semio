/** 🚦️ Contract: an offloaded run tells every state it passes, in order, with the time since the start, in English and German, from the phases the client reports, the waits of the scheduler, the acceptance, the state lines and the recognised lines of the worker in the one output stream, and its progress; an unchanged state is told again every heartbeat; a cancel in every state ends in `cancelled`, calls the abort once and silences everything after it. The scenarios equal an independent Python oracle.
 * @see ../🚦️states/🟦️.ts, ./states.py */
import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import{expect,test}from"bun:test";
import{createRemoteStatesV1,remoteStateNoteLineV1,type RemoteStateEventV1}from"../🚦️states/🟦️.ts";
import{REMOTE_OPERATION_POLICY_V1 as policy,remoteOperationProblemV1}from"../📐️policy/🟦️.ts";
import{createRemoteOperationsV1}from"../👷️worker/🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import scenarios from"./states.json"with{type:"json"};

type Row={at:number;do:string;[key:string]:unknown};
const replay=(events:readonly Row[])=>{
 let clock=0;const told:RemoteStateEventV1[]=[],shown:Record<string,string>={};let aborts=0;
 const states=createRemoteStatesV1({operation:"test-file",now:()=>clock,emit:event=>told.push(event),abort:()=>{aborts++;}});
 for(const [index,event] of events.entries()){
  clock=event.at;
  if(event.do==="phase")states.phase(event.name as string);
  else if(event.do==="waiting")states.waiting(event.reasons as string[],event.seconds as number);
  else if(event.do==="accepted")states.accepted(event.worker as string);
  else if(event.do==="output")shown[String(index)]=states.output(event.text as string);
  else if(event.do==="progress")states.progress({done:event.done as number,total:event.total as number});
  else if(event.do==="finish")states.finish(event.outcome as "done"|"failed",event.reason as string|undefined);
  else if(event.do==="cancel")states.cancel();
  else if(event.do==="tick")states.tick();
 }
 return{told,shown,aborts,final:states.current()};
};
const brief=(event:RemoteStateEventV1)=>({state:event.state,step:event.step,heartbeat:event.heartbeat});
const text=(language:"en"|"de",key:string)=>(schema.messages[language] as Record<string,string>)[key];

test("the schema declares the states, every phase maps to one of them and every state has its text in both languages",()=>{
 expect(remoteOperationProblemV1("Policy",policy)).toBeUndefined();
 for(const phase of policy.deadline.phases)expect(policy.states.states,phase).toContain((policy.states.phaseStates as Record<string,string>)[phase]!);
 for(const state of policy.states.states)for(const language of["en","de"] as const)expect(text(language,`state.${state}`),`${language} ${state}`).toBeDefined();
 for(const state of policy.states.states.filter(item=>!policy.states.terminal.includes(item)))for(const language of["en","de"] as const)expect(text(language,`state.from.${state}`),`${language} from ${state}`).toBeDefined();
 for(const rule of policy.states.rules)for(const language of["en","de"] as const)expect(text(language,`step.${rule.step}`),`${language} ${rule.step}`).toBeDefined();
});

test("every scenario tells the states of its script in order, with their texts, and shows the output without the state lines",()=>{
 for(const scenario of scenarios as readonly Record<string,any>[]){
  const run=replay(scenario.events);
  if(scenario.emitted)expect(run.told.map(brief),scenario.name).toEqual(scenario.emitted);
  for(const [index,shown] of Object.entries(scenario.shown??{}))expect(run.shown[index],`${scenario.name} output ${index}`).toBe(shown as string);
  for(const [index,row] of Object.entries(scenario.lines??{}) as [string,{en:string;de:string}][]){expect(run.told[Number(index)]!.en,`${scenario.name} en ${index}`).toContain(row.en);expect(run.told[Number(index)]!.de,`${scenario.name} de ${index}`).toContain(row.de);}
  if(scenario.heartbeats!==undefined)expect(run.told.filter(event=>event.heartbeat).map(event=>event.elapsedMilliseconds),scenario.name).toEqual(scenario.heartbeats);
  if(scenario.finalState!==undefined)expect(run.final,scenario.name).toBe(scenario.finalState);
  expect(run.aborts,scenario.name).toBe(scenario.aborts);
 }
});

test("a cancel in every state ends in cancelled from exactly that state and nothing is told afterwards",()=>{
 const cancels=(scenarios as readonly Record<string,any>[]).filter(item=>item.cancelFrom!==undefined);
 expect(cancels.map(item=>item.cancelFrom)).toEqual(policy.states.states.filter(state=>!policy.states.terminal.includes(state)));
 for(const scenario of cancels){
  const run=replay(scenario.events),last=run.told[run.told.length-1]!;
  expect(last.state,scenario.name).toBe("cancelled");expect(last.from,scenario.name).toBe(scenario.cancelFrom);
  expect(run.told.filter(event=>event.state==="cancelled").length,scenario.name).toBe(1);
  expect(last.en).toContain("cancelled while");expect(last.de).toContain("abgebrochen während");
  expect(run.aborts,scenario.name).toBe(1);expect(run.final).toBe("cancelled");
  const cancelledAt=scenario.events.findIndex((event:Row)=>event.do==="cancel");
  expect(run.told.length,scenario.name).toBe(replay(scenario.events.slice(0,cancelledAt+1)).told.length);
 }
});

test("the scenarios equal the independent Python oracle",()=>{
 const done=spawnSync("python3",["-I",fileURLToPath(new URL("./states.py",import.meta.url)),fileURLToPath(new URL("./states.json",import.meta.url)),fileURLToPath(new URL("../🧬️schema/🔣️.json",import.meta.url))],{encoding:"utf8"});
 expect(done.status,done.stderr).toBe(0);
 const found=JSON.parse(done.stdout) as {emitted:unknown[];shown:Record<string,string>;heartbeats:number[];aborts:number;final:string}[];
 expect(found.length).toBe(scenarios.length);
 for(const [at,scenario] of (scenarios as readonly Record<string,any>[]).entries()){
  const run=replay(scenario.events);
  expect(run.told.map(brief),scenario.name).toEqual(found[at]!.emitted as ReturnType<typeof brief>[]);
  expect(run.shown,scenario.name).toEqual(found[at]!.shown);
  expect(run.told.filter(event=>event.heartbeat).map(event=>event.elapsedMilliseconds),scenario.name).toEqual(found[at]!.heartbeats);
  expect(run.aborts,scenario.name).toBe(found[at]!.aborts);expect(run.final,scenario.name).toBe(found[at]!.final);
 }
});

test("the state line a worker writes is read back from the stream and only that line is taken out",()=>{
 const told:RemoteStateEventV1[]=[],states=createRemoteStatesV1({operation:"x",now:()=>0,emit:event=>told.push(event)});
 states.accepted("w1");
 const shown=states.output("before\n"+remoteStateNoteLineV1({state:"preparing-on-worker",step:"implementation"})+"after\n");
 expect(shown).toBe("before\nafter\n");
 expect(told[told.length-1]).toMatchObject({state:"preparing-on-worker",step:"implementation",worker:"w1"});
 expect(told[told.length-1]!.en).toContain("promoting its implementation");expect(told[told.length-1]!.de).toContain("befördert seine Implementierung");
 expect(states.output("[state] not json\n")).toBe("");
 expect(told[told.length-1]).toMatchObject({state:"preparing-on-worker"});
});

test("a worker tells where it waits before its child runs, through the note port, in the order it passes the steps",async()=>{
 const cut={"g1-m01":{segment:2,bytes:50}},signal=new AbortController().signal,notes:string[]=[],who:unknown[]=[];
 const request={version:1 as const,kind:"operation" as const,nonce:"2".repeat(32),operation:{id:"test-file",arguments:{paths:["a/🟦️.test.ts"]}},target:{kind:"worker" as const,name:"g1-m04"},cut,language:"en" as const,budget:{seconds:600,memoryMegabytes:3072},implementationFloor:{digest:"a".repeat(64),promotedAtMs:5}};
 const worker=createRemoteOperationsV1({root:"/checkout",replica:{origin:"g1-m04",cut:async()=>cut,ready:async()=>({ready:true,detail:"ready"}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:()=>undefined},repo:"/bin/repo",environment:{PATH:"/bin"},capabilities:["test"],available:async()=>20000,waitMilliseconds:0,pollMilliseconds:1,sleep:async()=>{},now:(()=>{let at=0;return()=>at+=1;})(),directory:"/nonexistent-remote-operations",implementation:{current:()=>undefined,promote:async()=>({ready:true,detail:"promoted"})}});
 const begun=await worker.begin(request as never,signal,undefined,(note,identity)=>{notes.push(note.state+":"+note.step);who.push(identity);});
 expect(begun.kind).toBe("refuse");
 expect(notes).toEqual(["waiting-on-worker:checkout","preparing-on-worker:implementation"]);
 expect(who[0]).toEqual({nonce:"2".repeat(32),origin:"g1-m04"});
 const quiet=await createRemoteOperationsV1({root:"/checkout",replica:{origin:"g1-m04",cut:async()=>cut,ready:async()=>({ready:true,detail:"ready"}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:()=>undefined},repo:"/bin/repo",environment:{PATH:"/bin"},capabilities:["test"],available:async()=>20000,waitMilliseconds:0,pollMilliseconds:1,sleep:async()=>{},now:()=>1,directory:"/nonexistent-remote-operations"}).begin((({implementationFloor:_floor,...rest})=>rest)(request) as never,signal);
 expect(quiet.kind).toBe("run");
});

test("the worker reports changing replica gaps and refuses at the existing deadline",async()=>{
 let clock=0;
 const cut={"g1-m01":{segment:2,bytes:50}},notes:Parameters<typeof remoteStateNoteLineV1>[0][]=[];
 const request={version:1 as const,kind:"operation" as const,nonce:"2".repeat(32),operation:{id:"test-file",arguments:{paths:["a/🟦️.test.ts"]}},target:{kind:"worker" as const,name:"g1-m04"},cut,language:"en" as const,budget:{seconds:600,memoryMegabytes:3072}};
 const worker=createRemoteOperationsV1({root:"/checkout",replica:{origin:"g1-m04",cut:async()=>({"g1-m01":clock<2000?{segment:1,bytes:25}:{segment:2,bytes:40}}),ready:async()=>({ready:true,detail:"ready"}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:()=>undefined},repo:"/bin/repo",environment:{PATH:"/bin"},capabilities:["test"],available:async()=>20000,waitMilliseconds:8000,pollMilliseconds:1000,sleep:async milliseconds=>{clock+=milliseconds;},now:()=>clock,directory:"/nonexistent-remote-operations"});
 const ended=await worker.begin(request,new AbortController().signal,undefined,note=>notes.push(note));
 expect(ended).toMatchObject({kind:"refuse",reason:"replica-behind"});
 expect(notes.map(note=>note.fields)).toEqual([
  undefined,
  {seconds:0,detail:"g1-m01 2:50 > 1:25",left:8},
  {seconds:2,detail:"g1-m01 2:50 > 2:40",left:6},
  {seconds:7,detail:"g1-m01 2:50 > 2:40",left:1},
 ]);
});
