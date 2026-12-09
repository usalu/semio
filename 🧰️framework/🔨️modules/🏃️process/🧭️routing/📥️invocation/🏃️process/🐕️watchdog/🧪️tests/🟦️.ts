import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import{resolve}from"node:path";
import{spawn,spawnSync}from"node:child_process";
import schema from"../🧬️schema/🔣️.json";
import completion from "./child-completion.json";
import fixture from"./🔣️.json";
import{enterScriptProcessServiceV1,scriptProcessServiceCountV1,scriptProcessStallActionV1,createScriptTerminationGuardV1,liveChildCountV1,treeCpuMillisecondsV1,waitingDelayV1,enterScriptProcessWaitV1,activeScriptProcessWaitsV1,noteScriptProcessProgressV1,observeScriptProcessOutputV1,scriptProcessWaitEpisodeV1,scriptProcessStallDecisionV1,scriptProcessWatchdogNoticeV1,startScriptProcessWatchdogV1}from"../🟦️.ts";
test("the stall decision agrees with the closed schema and an independent SQLite table",()=>{
 const database=new Database(":memory:"),validate=new Ajv({strict:true}).compile({...schema.definitions.State,definitions:{}});
 try{for(const row of fixture.decisions){expect(validate(row.state)).toBe(true);expect(scriptProcessStallDecisionV1(row.state,fixture.stall,fixture.idleTree,fixture.defunctIdle)).toBe(row.decision);
  const expected=database.query("SELECT CASE WHEN :idle<:stall THEN 'healthy' WHEN :waiting>0 THEN 'healthy' WHEN :children=0 THEN 'stalled' WHEN :tree>=(CASE WHEN :defunct>0 THEN MIN(:defunctIdle,:idleTree) ELSE :idleTree END) THEN 'tree-stalled' ELSE 'healthy' END AS decision").get({":children":row.state.liveChildren,":idle":row.state.idleMilliseconds,":stall":fixture.stall,":tree":row.state.treeIdleMilliseconds,":waiting":row.state.waiting,":idleTree":fixture.idleTree,":defunct":(row.state as{defunct?:number}).defunct??0,":defunctIdle":fixture.defunctIdle}) as{decision:string};expect(expected.decision).toBe(row.decision);}}
 finally{database.close();}
});
test("a process without progress and without a live child reports once and is stopped, while a live child or fresh progress keeps it alive",async()=>{
 const sleep=(milliseconds:number)=>new Promise(done=>setTimeout(done,milliseconds));let alive=1,stalls=0;const stop=startScriptProcessWatchdogV1({children:()=>alive?[4242]:[],cpu:()=>1000+Date.now()%7*0+(alive?Math.floor(Date.now()/50):0),treeWorkMinimumMilliseconds:1,stallMilliseconds:120,idleTreeMilliseconds:100000,checkMilliseconds:10,onStall:()=>{stalls++;}});
 try{await sleep(250);expect(stalls).toBe(0);alive=0;for(let round=0;round<5;round++){noteScriptProcessProgressV1();await sleep(40);}expect(stalls).toBe(0);await sleep(400);expect(stalls).toBe(1);await sleep(100);expect(stalls).toBe(1);}
 finally{stop();}
});
test("a termination signal always ends the process: after the grace, or at once on the second signal",async()=>{
 const exits:number[]=[],notices:string[]=[],guard=createScriptTerminationGuardV1({exit:code=>{exits.push(code);},notice:text=>{notices.push(text);},languages:()=>["en","de"],graceMilliseconds:30});
 guard("SIGTERM",143);expect(exits).toEqual([]);expect(notices).toHaveLength(1);expect(notices[0]).toContain("SIGTERM received");expect(notices[0]).toContain("SIGTERM empfangen");expect(notices[0]!.split("\n").filter(Boolean).length).toBe(2);await new Promise(done=>setTimeout(done,80));expect(exits).toEqual([143]);expect(notices).toHaveLength(2);expect(notices[1]).toContain("did not end this process");expect(notices[1]!.split("\n").filter(Boolean).length).toBe(2);
 const second=createScriptTerminationGuardV1({exit:code=>{exits.push(code);},notice:()=>{},languages:()=>["en"],graceMilliseconds:60000});second("SIGINT",130);second("SIGINT",130);expect(exits).toEqual([143,130]);const silent:string[]=[],third=createScriptTerminationGuardV1({exit:()=>{},notice:text=>{silent.push(text);},languages:()=>["de"],graceMilliseconds:60000});third("SIGINT",130);expect(silent).toHaveLength(1);expect(silent[0]).toContain("SIGINT empfangen");expect(silent[0]).toContain("spätestens nach 60 s");expect(silent[0]).not.toContain("received");
});
test.skipIf(process.platform==="win32")("the live child count agrees with the system's own parent query",async()=>{
 expect(liveChildCountV1()).toBe(0);
 const child=spawn("sleep",["5"],{stdio:"ignore"});try{await new Promise(done=>setTimeout(done,100));const oracle=spawnSync("pgrep",["-P",String(process.pid)],{encoding:"utf8"}).stdout.split("\n").filter(Boolean).length;expect(liveChildCountV1()).toBe(oracle);expect(oracle).toBe(1);}finally{child.kill();}
});
test("notices are rendered in the selected languages with every placeholder filled",()=>{
 const text=scriptProcessWatchdogNoticeV1("stalled",{owner:"repository:build",minutes:15},["de"]);expect(text).toContain("repository:build");expect(text).toContain("15");expect(text).not.toContain("{");
});
test("children that are alive but whose whole tree used no CPU time are stopped after the idle-tree period, a busy tree never",async()=>{
 const sleep=(milliseconds:number)=>new Promise(done=>setTimeout(done,milliseconds));let busy=true,ticks=0;const seen:string[]=[];
 const stop=startScriptProcessWatchdogV1({children:()=>[4242,4243],cpu:()=>busy?++ticks:7,treeWorkMinimumMilliseconds:1,stallMilliseconds:60,idleTreeMilliseconds:150,checkMilliseconds:10,onStall:(_idle,decision,children)=>{seen.push(decision+":"+children.length);}});
 try{await sleep(400);expect(seen).toEqual([]);busy=false;await sleep(500);expect(seen).toEqual(["tree-stalled:2"]);}finally{stop();}
});
test.skipIf(process.platform==="win32")("the CPU time reader agrees with the system's ps for a sleeping child",async()=>{
 const child=spawn("sleep",["5"],{stdio:"ignore"});try{await new Promise(done=>setTimeout(done,150));const used=treeCpuMillisecondsV1([child.pid!]);expect(used).toBeDefined();expect(used!).toBeLessThan(1000);}finally{child.kill();}
 expect(treeCpuMillisecondsV1([])).toBeUndefined();
});
test("a process inside a queue wait is never reported as stalled, however long the wait lasts",async()=>{
 const sleep=(milliseconds:number)=>new Promise(done=>setTimeout(done,milliseconds));let stalls=0;const stop=startScriptProcessWatchdogV1({children:()=>[],stallMilliseconds:60,checkMilliseconds:10,onStall:()=>{stalls++;}});
 try{const waiting=waitingDelayV1(400);await sleep(300);expect(stalls).toBe(0);await waiting;await sleep(250);expect(stalls).toBe(1);}finally{stop();}
});
test("a serving host is never reported as stalled however idle it is, and is judged again as soon as it stops serving",async()=>{
 const sleep=(milliseconds:number)=>new Promise(done=>setTimeout(done,milliseconds));let stalls=0;const stop=startScriptProcessWatchdogV1({children:()=>[],stallMilliseconds:60,checkMilliseconds:10,onStall:()=>{stalls++;}});
 const leave=enterScriptProcessServiceV1();
 try{expect(scriptProcessServiceCountV1()).toBe(1);await sleep(400);expect(stalls,"idle while serving").toBe(0);leave();leave();expect(scriptProcessServiceCountV1(),"leaving twice counts once").toBe(0);await sleep(300);expect(stalls,"idle after serving").toBe(1);}finally{leave();stop();}
});
test("a wait counts only until the wait ceiling, so a queue nobody serves any more is stalled like anything else",()=>{
 const leave=enterScriptProcessWaitV1(),start=Date.now();try{expect(activeScriptProcessWaitsV1(start+1000,60000)).toBe(1);expect(activeScriptProcessWaitsV1(start+59999,60000)).toBe(1);expect(activeScriptProcessWaitsV1(start+60000+5,60000)).toBe(0);}finally{leave();}
 expect(activeScriptProcessWaitsV1(Date.now(),60000)).toBe(0);
});
test("every console line counts as progress, because Bun's console bypasses process.stdout.write; an independent child process proves the premise",async()=>{
 const premise=spawnSync(process.execPath,["-e","let writes=0;const write=process.stdout.write.bind(process.stdout);process.stdout.write=(...args)=>{writes++;return write(...args);};console.log('x');process.stdout.write('y\\n');process.stderr.write(String(writes)+'\\n');"],{encoding:"utf8"});
 const viaConsole=Number(premise.stderr.trim())>1;
 observeScriptProcessOutputV1();
 const sleep=(milliseconds:number)=>new Promise(done=>setTimeout(done,milliseconds));let stalls=0;const stop=startScriptProcessWatchdogV1({children:()=>[],stallMilliseconds:120,checkMilliseconds:10,onStall:()=>{stalls++;}});
 try{for(let round=0;round<12;round++){console.log("watchdog progress line "+round);await sleep(30);}expect(stalls,"console output keeps the process alive (runtime passes console through write: "+viaConsole+")").toBe(0);await sleep(400);expect(stalls).toBe(1);}finally{stop();}
});
test("a wait episode chains the polls of one queue and ends once nothing waited for longer than the authored gap",async()=>{
 const sleep=(milliseconds:number)=>new Promise(done=>setTimeout(done,milliseconds)),gap=schema.definitions.Policy.const.waitEpisodeGapMilliseconds;
 await sleep(gap+50);expect(scriptProcessWaitEpisodeV1()).toBe(0);
 const begun=Date.now();for(let poll=0;poll<4;poll++){await waitingDelayV1(30);await sleep(10);}
 const during=scriptProcessWaitEpisodeV1();expect(during).toBeGreaterThanOrEqual(150);expect(during).toBeLessThan(Date.now()-begun+5);
 await sleep(gap+50);expect(scriptProcessWaitEpisodeV1()).toBe(0);
 await waitingDelayV1(30);expect(scriptProcessWaitEpisodeV1(),"a new episode starts from zero").toBeLessThan(during);
},15000);

test("an interrupt or a termination ends the process with the conventional exit status and one short notice in the chosen language or both, with no raw error dump, checked against a Python subprocess oracle", async () => {
  const module = resolve(import.meta.dir, "../../🟦️.ts"), script = `const {createScriptProcessEnvelope,withScriptProcessEnvelope}=await import(${JSON.stringify(module)});await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"interrupt-fixture",maximumElapsedMilliseconds:0},{},Date.now()),async invocation=>{process.stdout.write("ready\\n");await new Promise((_accept,fail)=>invocation.control.signal.addEventListener("abort",()=>fail(invocation.control.signal.reason)));});`;
  const clean = Object.fromEntries(Object.entries(process.env).filter(([name]) => !/^(SEMIO_LANGUAGE|LANGUAGE|LC_[A-Z]+|LANG)$/u.test(name)));
  const python = "import subprocess,sys,time,signal\np=subprocess.Popen([sys.argv[1],'--eval',sys.argv[2]],stdout=subprocess.PIPE,stderr=subprocess.PIPE,env=__import__('json').loads(sys.argv[4]))\np.stdout.readline()\np.send_signal(getattr(signal,sys.argv[3]))\nerr=p.stderr.read().decode()\nprint(__import__('json').dumps({'code':p.wait(),'err':err}))";
  const cases: [string, NodeJS.Signals, Record<string, string>, number, string[], string[]][] = [
    ["de", "SIGINT", { SEMIO_LANGUAGE: "de" }, 130, ["Abgebrochen (SIGINT); Leases freigegeben."], ["Cancelled"]],
    ["en", "SIGINT", { SEMIO_LANGUAGE: "en", LANG: "de_DE.UTF-8" }, 130, ["Cancelled (SIGINT); leases released."], ["Abgebrochen"]],
    ["both", "SIGTERM", { LC_ALL: "C" }, 143, ["Cancelled (SIGTERM); leases released.", "Abgebrochen (SIGTERM); Leases freigegeben."], []]
  ];
  for (const [name, signal, extra, code, contains, absent] of cases) {
    const environment = { ...clean, ...extra };
    const oracle = JSON.parse(Bun.spawnSync(["python3", "-I", "-c", python, process.execPath, script, signal, JSON.stringify(environment)], { stdout: "pipe", stderr: "pipe" }).stdout.toString()) as { code: number; err: string };
    const child = Bun.spawn([process.execPath, "--eval", script], { env: environment, stdout: "pipe", stderr: "pipe" });
    await child.stdout.getReader().read();
    child.kill(signal);
    const [exitCode, err] = await Promise.all([child.exited, new Response(child.stderr).text()]);
    expect(oracle.code, name).toBe(code);
    expect(exitCode, name).toBe(code);
    for (const text of contains) { expect(err, name).toContain(text); expect(oracle.err, name).toContain(text); }
    for (const text of absent) expect(err, name).not.toContain(text);
    expect(err, name).not.toMatch(/\berror:|\bat interrupt\b|Bun v\d|^\s*\d+ \|/mu);
    expect(err.split("\n").filter(line => line.trim() !== "").length, name).toBeLessThanOrEqual(2 * contains.length);
  }
}, 60_000);
test("a stalled worker thread aborts its own work and never exits the service process",()=>{
 expect(scriptProcessStallActionV1(true)).toBe("exit");
 expect(scriptProcessStallActionV1(false)).toBe("abort");
});
test("a stalled worker is refused with the typed stalled code, retry later, in both languages",async()=>{
 const{refuseProcessV1}=await import("../../../../../📖️texts/🟦️.ts"),{renderRepoErrorV1,repoErrorExitCodeV1,isRepoErrorV1}=await import("../../../../../🏗️build/🗣️language/🚨️error/🟦️.ts");
 const error=refuseProcessV1("stalled","routing.stalled-worker",{minutes:10,retry:"later"});
 expect(isRepoErrorV1(error)).toBe(true);expect(error.code).toBe("stalled");expect(error.values.retry).toBe("later");expect(repoErrorExitCodeV1(error.code)).toBe(1);
 expect(renderRepoErrorV1(error,"en")).toContain("10 minutes");expect(renderRepoErrorV1(error,"de")).toContain("10 Minuten");
});

test("a completed child gives its parent a full interval to finish",async()=>{
 let clock=0,children:number[]=[],stalls=0;
 const stop=startScriptProcessWatchdogV1({now:()=>clock,children:()=>children,cpu:()=>clock,treeWorkMinimumMilliseconds:1,
  stallMilliseconds:completion.stall,checkMilliseconds:2,onStall:()=>{stalls++;}});
 try{
  for(const sample of completion.samples){
   clock=sample.at;children=sample.children;
   await new Promise(resolve=>setTimeout(resolve,12));
   expect(stalls).toBe(sample.stalls);
  }
 }finally{stop();}
});

test("a tree whose only child ticks a few milliseconds of CPU (an idle sentinel) is stopped after the idle-tree period, while real work above the minimum keeps it alive",async()=>{
 const sleep=(milliseconds:number)=>new Promise(done=>setTimeout(done,milliseconds));let used=0,work=false;const seen:string[]=[];
 const stop=startScriptProcessWatchdogV1({children:()=>[4242],cpu:()=>{used+=work?50:1;return used;},treeWorkMinimumMilliseconds:200,stallMilliseconds:60,idleTreeMilliseconds:150,checkMilliseconds:10,onStall:(_idle,decision)=>{seen.push(decision);}});
 try{work=true;await sleep(300);expect(seen).toEqual([]);work=false;await sleep(700);expect(seen).toEqual(["tree-stalled"]);}finally{stop();}
});
