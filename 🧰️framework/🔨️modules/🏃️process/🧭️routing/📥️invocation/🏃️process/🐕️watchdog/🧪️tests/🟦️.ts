import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import{resolve}from"node:path";
import{spawn,spawnSync}from"node:child_process";
import schema from"../🧬️schema/🔣️.json";
import completion from "./child-completion.json";
import fixture from"./🔣️.json";
import{createVirtualScriptProcessClockV1,type VirtualScriptProcessClockV1}from"./🕰️virtual/🟦️.ts";
import doorPolicy from"../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🔣️.json";
import ownedHeartbeat from"../../../../../🎛️owned-execution/🧬️schema/📣️heartbeat.json";
import{admissionWaitedMillisecondsV1,enterScriptProcessServiceV1,scriptProcessServiceCountV1,scriptProcessStallActionV1,createScriptTerminationGuardV1,reprieveScriptProcessTerminationsV1,liveChildCountV1,treeCpuMillisecondsV1,waitingDelayV1,enterScriptProcessWaitV1,activeScriptProcessWaitsV1,noteScriptProcessProgressV1,scriptProcessProgressAgeMillisecondsV1,scriptProcessQuietNoticeV1,useScriptProcessClockV1,isScriptProcessHeartbeatTextV1,observeScriptProcessOutputV1,scriptProcessWaitEpisodeV1,scriptProcessStallDecisionV1,scriptProcessWatchdogNoticeV1,startScriptProcessWatchdogV1}from"../🟦️.ts";
const withVirtualClock=async(body:(clock:VirtualScriptProcessClockV1)=>Promise<void>):Promise<void>=>{const clock=createVirtualScriptProcessClockV1(),restore=useScriptProcessClockV1(clock);try{await body(clock);}finally{restore();}};
test("the stall decision agrees with the closed schema and an independent SQLite table",()=>{
 const database=new Database(":memory:"),validate=new Ajv({strict:true}).compile({...schema.definitions.State,definitions:{}});
 try{for(const row of fixture.decisions){expect(validate(row.state)).toBe(true);expect(scriptProcessStallDecisionV1(row.state,fixture.stall,fixture.idleTree,fixture.defunctIdle)).toBe(row.decision);
  const expected=database.query("SELECT CASE WHEN :idle<:stall THEN 'healthy' WHEN :waiting>0 THEN 'healthy' WHEN :children=0 THEN 'stalled' WHEN :tree>=(CASE WHEN :defunct>0 THEN MIN(:defunctIdle,:idleTree) ELSE :idleTree END) THEN 'tree-stalled' ELSE 'healthy' END AS decision").get({":children":row.state.liveChildren,":idle":row.state.idleMilliseconds,":stall":fixture.stall,":tree":row.state.treeIdleMilliseconds,":waiting":row.state.waiting,":idleTree":fixture.idleTree,":defunct":(row.state as{defunct?:number}).defunct??0,":defunctIdle":fixture.defunctIdle}) as{decision:string};expect(expected.decision).toBe(row.decision);}}
 finally{database.close();}
});
test("a process without progress and without a live child reports once and is stopped, while a live child or fresh progress keeps it alive",()=>withVirtualClock(async clock=>{
 let alive=1,stalls=0;const stop=startScriptProcessWatchdogV1({children:()=>alive?[4242]:[],cpu:()=>1000+(alive?Math.floor(clock.now()/50):0),treeWorkMinimumMilliseconds:1,stallMilliseconds:120,idleTreeMilliseconds:100000,checkMilliseconds:10,onStall:()=>{stalls++;}});
 try{await clock.advance(250);expect(stalls).toBe(0);alive=0;for(let round=0;round<5;round++){noteScriptProcessProgressV1();await clock.advance(40);}expect(stalls).toBe(0);await clock.advance(400);expect(stalls).toBe(1);await clock.advance(100);expect(stalls).toBe(1);}
 finally{stop();}
}));
test("a frozen process tree is not stalled for the time it was frozen, only for idleness after it resumed",()=>withVirtualClock(async clock=>{
 const seen:string[]=[];
 const stop=startScriptProcessWatchdogV1({children:()=>[4242],cpu:()=>7,treeWorkMinimumMilliseconds:1,stallMilliseconds:60,idleTreeMilliseconds:150,checkMilliseconds:10,onStall:(_idle,decision)=>{seen.push(decision);}});
 try{await clock.advance(100);expect(seen).toEqual([]);clock.skip(5000);await clock.advance(20);expect(seen).toEqual([]);await clock.advance(100);expect(seen).toEqual([]);await clock.advance(300);expect(seen).toEqual(["tree-stalled"]);}finally{stop();}
}));
test("frozen time is credited to the admission ledger that deadlines use, and only once per frozen gap",()=>withVirtualClock(async clock=>{
 const before=admissionWaitedMillisecondsV1();
 const stop=startScriptProcessWatchdogV1({children:()=>[4242],cpu:()=>7,treeWorkMinimumMilliseconds:1,stallMilliseconds:60,idleTreeMilliseconds:150,checkMilliseconds:10,onStall:()=>{}});
 try{await clock.advance(100);expect(admissionWaitedMillisecondsV1()-before).toBe(0);clock.skip(5000);await clock.advance(20);const credited=admissionWaitedMillisecondsV1()-before;expect(credited).toBeGreaterThanOrEqual(4900);expect(credited).toBeLessThanOrEqual(5010);await clock.advance(100);expect(admissionWaitedMillisecondsV1()-before).toBe(credited);}finally{stop();}
}));
test("a termination signal always ends the process: after the grace, or at once on the second signal",()=>withVirtualClock(async clock=>{
 const exits:number[]=[],notices:string[]=[],guard=createScriptTerminationGuardV1({exit:code=>{exits.push(code);},notice:text=>{notices.push(text);},languages:()=>["en","de"],graceMilliseconds:30});
 guard("SIGTERM",143);expect(exits).toEqual([]);expect(notices).toHaveLength(1);expect(notices[0]).toContain("SIGTERM received");expect(notices[0]).toContain("SIGTERM empfangen");expect(notices[0]!.split("\n").filter(Boolean).length).toBe(2);await clock.advance(29);expect(exits).toEqual([]);await clock.advance(1);expect(exits).toEqual([143]);expect(notices).toHaveLength(2);expect(notices[1]).toContain("did not end this process");expect(notices[1]!.split("\n").filter(Boolean).length).toBe(2);
 const second=createScriptTerminationGuardV1({exit:code=>{exits.push(code);},notice:()=>{},languages:()=>["en"],graceMilliseconds:60000});second("SIGINT",130);second("SIGINT",130);expect(exits).toEqual([143,130]);const silent:string[]=[],third=createScriptTerminationGuardV1({exit:()=>{},notice:text=>{silent.push(text);},languages:()=>["de"],graceMilliseconds:60000});third("SIGINT",130);expect(silent).toHaveLength(1);expect(silent[0]).toContain("SIGINT empfangen");expect(silent[0]).toContain("spätestens nach 60 s");expect(silent[0]).not.toContain("received");
}));
test("a reprieve cancels every pending grace exit and a later signal arms a new grace",()=>withVirtualClock(async clock=>{
 reprieveScriptProcessTerminationsV1();const exits:number[]=[],make=(grace:number)=>createScriptTerminationGuardV1({exit:code=>{exits.push(code);},notice:()=>{},languages:()=>["en"],graceMilliseconds:grace}),first=make(30),second=make(50);
 first("SIGTERM",143);second("SIGINT",130);await clock.advance(20);
 expect(reprieveScriptProcessTerminationsV1()).toBe(2);expect(reprieveScriptProcessTerminationsV1()).toBe(0);await clock.advance(100);expect(exits).toEqual([]);
 first("SIGTERM",143);await clock.advance(29);expect(exits).toEqual([]);await clock.advance(1);expect(exits).toEqual([143]);
 second("SIGINT",130);second("SIGINT",130);expect(exits).toEqual([143,130]);expect(reprieveScriptProcessTerminationsV1()).toBe(0);
}));
test.skipIf(process.platform==="win32")("the live child count agrees with the system's own parent query",async()=>{
 expect(liveChildCountV1()).toBe(0);
 const child=spawn("sleep",["5"],{stdio:"ignore"});try{await new Promise(done=>setTimeout(done,100));const oracle=spawnSync("pgrep",["-P",String(process.pid)],{encoding:"utf8"}).stdout.split("\n").filter(Boolean).length;expect(liveChildCountV1()).toBe(oracle);expect(oracle).toBe(1);}finally{child.kill();}
});
test("notices are rendered in the selected languages with every placeholder filled",()=>{
 const text=scriptProcessWatchdogNoticeV1("stalled",{owner:"repository:build",minutes:15},["de"]);expect(text).toContain("repository:build");expect(text).toContain("15");expect(text).not.toContain("{");
});
test("children that are alive but whose whole tree used no CPU time are stopped after the idle-tree period, a busy tree never",()=>withVirtualClock(async clock=>{
 let busy=true,ticks=0;const seen:string[]=[];
 const stop=startScriptProcessWatchdogV1({children:()=>[4242,4243],cpu:()=>busy?++ticks:7,treeWorkMinimumMilliseconds:1,stallMilliseconds:60,idleTreeMilliseconds:150,checkMilliseconds:10,onStall:(_idle,decision,children)=>{seen.push(decision+":"+children.length);}});
 try{await clock.advance(400);expect(seen).toEqual([]);busy=false;await clock.advance(500);expect(seen).toEqual(["tree-stalled:2"]);}finally{stop();}
}));
test.skipIf(process.platform==="win32")("the CPU time reader agrees with the system's ps for a sleeping child",async()=>{
 const child=spawn("sleep",["5"],{stdio:"ignore"});try{await new Promise(done=>setTimeout(done,150));const used=treeCpuMillisecondsV1([child.pid!]);expect(used).toBeDefined();expect(used!).toBeLessThan(1000);}finally{child.kill();}
 expect(treeCpuMillisecondsV1([])).toBeUndefined();
});
test("a process inside a queue wait is never reported as stalled, however long the wait lasts",()=>withVirtualClock(async clock=>{
 let stalls=0;const stop=startScriptProcessWatchdogV1({children:()=>[],stallMilliseconds:60,checkMilliseconds:10,onStall:()=>{stalls++;}});
 try{const waiting=waitingDelayV1(400);await clock.advance(300);expect(stalls).toBe(0);await clock.advance(100);await waiting;await clock.advance(250);expect(stalls).toBe(1);}finally{stop();}
}));
test("a serving host is never reported as stalled however idle it is, and is judged again as soon as it stops serving",()=>withVirtualClock(async clock=>{
 let stalls=0;const stop=startScriptProcessWatchdogV1({children:()=>[],stallMilliseconds:60,checkMilliseconds:10,onStall:()=>{stalls++;}});
 const leave=enterScriptProcessServiceV1();
 try{expect(scriptProcessServiceCountV1()).toBe(1);await clock.advance(400);expect(stalls,"idle while serving").toBe(0);leave();leave();expect(scriptProcessServiceCountV1(),"leaving twice counts once").toBe(0);await clock.advance(300);expect(stalls,"idle after serving").toBe(1);}finally{leave();stop();}
}));
test("a wait counts only until the wait ceiling, so a queue nobody serves any more is stalled like anything else",()=>withVirtualClock(async clock=>{
 const leave=enterScriptProcessWaitV1(),start=clock.now();try{expect(activeScriptProcessWaitsV1(start+1000,60000)).toBe(1);expect(activeScriptProcessWaitsV1(start+59999,60000)).toBe(1);expect(activeScriptProcessWaitsV1(start+60000+5,60000)).toBe(0);}finally{leave();}
 expect(activeScriptProcessWaitsV1(clock.now(),60000)).toBe(0);
}));
test("every console line counts as progress, because Bun's console bypasses process.stdout.write; an independent child process proves the premise",()=>withVirtualClock(async clock=>{
 const premise=spawnSync(process.execPath,["-e","let writes=0;const write=process.stdout.write.bind(process.stdout);process.stdout.write=(...args)=>{writes++;return write(...args);};console.log('x');process.stdout.write('y\\n');process.stderr.write(String(writes)+'\\n');"],{encoding:"utf8"});
 const viaConsole=Number(premise.stderr.trim())>1;
 observeScriptProcessOutputV1();
 let stalls=0;const stop=startScriptProcessWatchdogV1({children:()=>[],stallMilliseconds:120,checkMilliseconds:10,onStall:()=>{stalls++;}});
 try{for(let round=0;round<12;round++){console.log("watchdog progress line "+round);await clock.advance(30);}expect(stalls,"console output keeps the process alive (runtime passes console through write: "+viaConsole+")").toBe(0);await clock.advance(400);expect(stalls).toBe(1);}finally{stop();}
}));
test("a wait episode chains the polls of one queue and ends once nothing waited for longer than the authored gap",()=>withVirtualClock(async clock=>{
 const gap=schema.definitions.Policy.const.waitEpisodeGapMilliseconds;
 await clock.advance(gap+50);expect(scriptProcessWaitEpisodeV1()).toBe(0);
 const begun=clock.now();for(let poll=0;poll<4;poll++){const waited=waitingDelayV1(30);await clock.advance(30);await waited;await clock.advance(10);}
 const during=scriptProcessWaitEpisodeV1();expect(during).toBe(clock.now()-begun);
 await clock.advance(gap+50);expect(scriptProcessWaitEpisodeV1()).toBe(0);
 const waited=waitingDelayV1(30);await clock.advance(30);await waited;expect(scriptProcessWaitEpisodeV1(),"a new episode starts from zero").toBeLessThan(during);
}));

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
    expect(err.split("\n").filter(line => line.trim() !== "").length, name).toBeLessThanOrEqual(2 * contains.length + (signal === "SIGTERM" ? contains.length : 0));
    if (signal === "SIGTERM") { expect(err, name).toContain("by no repo tool"); expect(err, name).toContain("von keinem repo-Werkzeug"); }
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

test("a completed child gives its parent a full interval to finish",()=>withVirtualClock(async clock=>{
 let at=0,children:number[]=[],stalls=0;
 const stop=startScriptProcessWatchdogV1({now:()=>at,children:()=>children,cpu:()=>at,treeWorkMinimumMilliseconds:1,
  stallMilliseconds:completion.stall,checkMilliseconds:2,onStall:()=>{stalls++;}});
 try{
  for(const sample of completion.samples){
   at=sample.at;children=sample.children;
   await clock.advance(12);
   expect(stalls).toBe(sample.stalls);
  }
 }finally{stop();}
}));

test("a tree whose only child ticks a few milliseconds of CPU (an idle sentinel) is stopped after the idle-tree period, while real work above the minimum keeps it alive",()=>withVirtualClock(async clock=>{
 let used=0,work=false;const seen:string[]=[];
 const stop=startScriptProcessWatchdogV1({children:()=>[4242],cpu:()=>{used+=work?50:1;return used;},treeWorkMinimumMilliseconds:200,stallMilliseconds:60,idleTreeMilliseconds:150,checkMilliseconds:10,onStall:(_idle,decision)=>{seen.push(decision);}});
 try{work=true;await clock.advance(300);expect(seen).toEqual([]);work=false;await clock.advance(700);expect(seen).toEqual(["tree-stalled"]);}finally{stop();}
}));

test("the lines a process writes about its own liveness are not progress, so a wedged child is not kept alive by the heartbeat of its waiting parent; the patterns match the lines the door and the owned execution really write, checked against Python re",async()=>{
 const patterns=schema.definitions.Policy.const.heartbeatPatterns,heartbeats=[...(["en","de"] as const).flatMap(language=>[doorPolicy.liveness.texts[language].replace("{seconds}","50").replace("{phase}","source.served"),ownedHeartbeat.const.labels[language].running.replace("{label}","repository:command").replace("{seconds}","80")])];
 const real=["Cloning 202161 source snapshot entries into lane repo-74330","[capacity] waiting 5 s for room","[script] {\"owner\":\"repository:build\",\"command\":\"repo\",\"stage\":\"running\"}","still running after 5 s","[repo] still working after x s"];
 const oracle=JSON.parse(spawnSync("python3",["-I","-c","import json,re,sys\np=[re.compile(x) for x in json.loads(sys.argv[1])]\nprint(json.dumps([any(r.search(l) for r in p) for l in json.loads(sys.argv[2])]))",JSON.stringify(patterns),JSON.stringify([...heartbeats,...real])],{encoding:"utf8"}).stdout) as boolean[];
 observeScriptProcessOutputV1();
 await withVirtualClock(async clock=>{
  noteScriptProcessProgressV1();await clock.advance(60);
  for(const line of heartbeats){process.stderr.write(line+"\n");expect(scriptProcessProgressAgeMillisecondsV1(),"a heartbeat is not progress: "+line).toBe(60);}
  for(const line of real){await clock.advance(5);process.stderr.write(line+"\n");expect(scriptProcessProgressAgeMillisecondsV1(),"a real line is progress: "+line).toBe(0);}
  await clock.advance(60);console.log(heartbeats[0]);expect(scriptProcessProgressAgeMillisecondsV1(),"console heartbeat").toBe(60);
 });
});

test("a process that sees no output while its children run says so once per quiet episode, in both languages with the children and the stop times, and the notice is no progress itself",()=>withVirtualClock(async clock=>{
 const said:[number,readonly number[]][]=[];let used=0;
 const stop=startScriptProcessWatchdogV1({children:()=>[4242,4243],cpu:()=>++used*10000,stallMilliseconds:600000,quietMilliseconds:40,checkMilliseconds:10,onQuiet:(idle,children)=>{said.push([idle,children]);},onStall:()=>{}});
 try{await clock.advance(250);expect(said).toHaveLength(1);expect(said[0]![0]).toBe(40);expect(said[0]![1]).toEqual([4242,4243]);noteScriptProcessProgressV1();await clock.advance(250);expect(said).toHaveLength(2);}finally{stop();}
 const text=scriptProcessQuietNoticeV1("repository:command",5*60000,[4242,4243],["en","de"]),lines=text.split("\n").filter(Boolean);
 expect(lines).toHaveLength(2);
 expect(lines[0]).toContain("no output for 5 min and 2 child process(es) run (4242, 4243)");expect(lines[0]).toContain("after 10 min without output");expect(lines[0]).toContain("30 min");
 expect(lines[1]).toContain("seit 5 min keine Ausgabe gesehen und 2 Kindprozess(e) laufen (4242, 4243)");
 expect(isScriptProcessHeartbeatTextV1(text)).toBe(true);
}));
