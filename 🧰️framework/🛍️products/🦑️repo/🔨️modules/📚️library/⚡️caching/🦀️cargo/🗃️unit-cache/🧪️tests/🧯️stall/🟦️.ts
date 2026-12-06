/** 🧯️ Contract: a compiler that computes, is stopped by the host warden, is queued by the broker or is starved on an overloaded host is left alone; a compiler whose process tree is hung (no CPU progress for the policy window, extended on an overloaded host) is killed and its unit compiled again once on one front-end thread with a progress line, and only then fails the compilation with a bilingual message naming the typed cause and the process states.
 * @see ../../🧯️stall/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createServer} from "node:net";
import {fileURLToPath} from "node:url";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {wrapRustcV1} from "../../📜️script.ts";
import {osMemoryLevelV1,StallWatchV1,cpuSecondsOfV1,decideStallV1,hostOverloadedV1,parseProcessTableV1,processAncestorsV1,processStatesV1,processTreeV1,stallCauseV1,stallLimitsV1,superviseStallV1,type HostSampleV1,type ProcessRowV1} from "../../🧯️stall/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import corpus from "./🔣️.json";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const fixture=(source:string):string=>{const root=mkdtempSync(join(tmpdir(),"unit-stall-"));roots.push(root);const file=join(root,"compiler.ts");writeFileSync(file,source);return file;};
const row=(pid:number,ppid:number,state:string,cpuSeconds:number):ProcessRowV1=>({pid,ppid,state,cpuSeconds});
const alive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch{return false;}};
const python=(()=>{for(const name of ["python3","python"])if(spawnSync(name,["--version"]).status===0)return name;return undefined;})();
const wrap=async(file:string,milliseconds:string)=>{
 const lines:string[]=[],write=process.stderr.write.bind(process.stderr);
 process.stderr.write=((chunk:string|Uint8Array)=>{lines.push(String(chunk));return true;}) as typeof process.stderr.write;
 try{const status=await wrapRustcV1(["--crate-name","fake_unit","--out-dir","o","-Z","threads=0"],{SEMIO_UNIT_CACHE_INNER:JSON.stringify([process.execPath,file]),SEMIO_UNIT_CACHE_STALL_MILLISECONDS:milliseconds},process.cwd());return{status,lines:lines.join("")};}
 finally{process.stderr.write=write;}
};

test("the policy window and the operator override give the limits; zero turns the watchdog off",()=>{
 expect(schema.definitions.Policy.const.stall.idleMilliseconds).toBe(300000);
 expect(stallLimitsV1({})?.idleMilliseconds).toBe(300000);
 expect(schema.definitions.Policy.const.stall).toMatchObject({starvedFactor:4,retries:1,retryThreads:1});
 expect(stallLimitsV1({SEMIO_UNIT_CACHE_STALL_MILLISECONDS:"1000"})).toMatchObject({idleMilliseconds:1000,pollMilliseconds:200,starvedFactor:4});
 expect(stallLimitsV1({SEMIO_UNIT_CACHE_STALL_MILLISECONDS:"0"})).toBeUndefined();
});

test("the process table, its tree and its ancestors are read as ps and the Windows query print them",()=>{
 const rows=parseProcessTableV1("  1     0 Ss   0:01.50\n 10     1 T    1-02:03:04\n 20    10 S    00:00:09\n 30    20 S+   0:00.00\njunk\n","darwin");
 expect(rows.map(r=>[r.pid,r.state,r.cpuSeconds])).toEqual([[1,"Ss",1.5],[10,"T",93784],[20,"S",9],[30,"S+",0]]);
 expect(processTreeV1(rows,20).map(r=>r.pid)).toEqual([20,30]);
 expect(processAncestorsV1(rows,20).map(r=>r.pid)).toEqual([10,1]);
 expect(processStatesV1(processAncestorsV1(rows,20))).toBe("10:T,1:Ss");
 expect(parseProcessTableV1("5 1 12.5\n","win32")).toEqual([row(5,1,"-",12.5)]);
 expect(cpuSecondsOfV1("bad")).toBeUndefined();
});

test.skipIf(python===undefined)("the CPU time text of every shape equals the independent Python reading",()=>{
 const texts=["0:01.50","00:00:09","1-02:03:04","12:34","7"],script="import sys\nfor t in sys.argv[1:]:\n d,_,r=t.partition('-') if '-' in t else ('0','',t)\n p=[float(x) for x in r.split(':')]\n while len(p)<3:p.insert(0,0.0)\n print(int(d)*86400+p[0]*3600+p[1]*60+p[2])";
 const run=spawnSync(python!,["-c",script,...texts],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(texts.map(cpuSecondsOfV1)).toEqual(run.stdout.trim().split("\n").map(Number));
});

const calm={suspended:false,probe:async()=>({queued:false,overloaded:false})},stopped={suspended:true,probe:async()=>({queued:false,overloaded:false})};
test("the watch is hung only after the window without CPU growth; growth, a changed tree or a stopped process restart it",async()=>{
 const limits={idleMilliseconds:1000,pollMilliseconds:100,progressMilliseconds:50,starvedFactor:4},watch=new StallWatchV1(limits,0),tree=[row(1,0,"S",1)];
 expect(await watch.observe(tree,0,calm)).toBe("progress");
 expect(await watch.observe(tree,900,calm)).toBe("idle");
 expect(await watch.observe([row(1,0,"S",1.2)],950,calm)).toBe("progress");
 expect(await watch.observe([row(1,0,"S",1.2)],1900,calm)).toBe("idle");
 expect(await watch.observe([row(1,0,"S",1.2),row(2,1,"S",0)],1950,calm)).toBe("progress");
 expect(await watch.observe([row(1,0,"S",1.2),row(2,1,"S",0)],2950,calm)).toBe("hung");
 const warden=new StallWatchV1(limits,0);
 for(const now of[0,1500,3000])expect(await warden.observe([row(1,0,"T",1)],now,stopped)).toBe(now===0?"progress":"suspended");
 expect(await warden.observe([row(1,0,"S",1)],3900,calm)).toBe("idle");
 expect(await warden.observe([row(1,0,"S",1)],4000,calm)).toBe("hung");
});

test("the host is asked only for a tree that did not progress and is not stopped",async()=>{
 let asked=0;const world={suspended:false,probe:async()=>{asked++;return{queued:false,overloaded:false};}};
 const watch=new StallWatchV1({idleMilliseconds:1000,pollMilliseconds:100,progressMilliseconds:50,starvedFactor:4},0);
 await watch.observe([row(1,0,"S",1)],0,world);await watch.observe([row(1,0,"S",2)],10,world);
 expect(asked).toBe(0);
 await watch.observe([row(1,0,"S",2)],20,world);
 expect(asked).toBe(1);
 await watch.observe([row(1,0,"T",2)],30,{...world,suspended:true});
 expect(asked).toBe(1);
});

test("an overloaded host is told from its warden level, swap-out rate and load per core, and the cause names it",()=>{
 const host=(level:string|undefined,swap:number,load:number):HostSampleV1=>({level,swapOutMegabytesPerSecond:swap,loadPerCoreBasisPoints:load});
 expect(hostOverloadedV1(host("calm",0,0))).toBe(false);
 expect(hostOverloadedV1(host(undefined,0,14999))).toBe(false);
 expect(hostOverloadedV1(host("guard",0,0))).toBe(true);
 expect(hostOverloadedV1(host("danger",0,0))).toBe(true);
 expect(hostOverloadedV1(host("calm",50,0))).toBe(true);
 expect(hostOverloadedV1(host("calm",49.9,0))).toBe(false);
 expect(hostOverloadedV1(host(undefined,0,15000))).toBe(true);
 expect([stallCauseV1(false),stallCauseV1(true)]).toEqual(["hung","starved"]);
});

const causes=/\((?:hung: the host was not overloaded|starved: the host was overloaded)/u;
test.skipIf(process.platform==="win32")("a compiler that blocks at zero CPU is killed, its unit is compiled again once on one thread, and only then it fails with the policy status and a bilingual typed message",async()=>{
 const marker=join(tmpdir(),"unit-stall-pid-"+process.pid);
 const file=fixture(`import {appendFileSync} from "node:fs";appendFileSync(${JSON.stringify(marker)},process.pid+" "+process.argv.slice(2).join(" ")+"\\n");setInterval(()=>{},1<<30);`);
 const began=Date.now(),{status,lines}=await wrap(file,"600");
 const runs=(await Bun.file(marker).text()).trim().split("\n").map(line=>({pid:Number(line.split(" ")[0]),args:line.split(" ").slice(1)}));rmSync(marker,{force:true});
 expect(status).toBe(schema.definitions.Policy.const.stall.exitStatus);
 expect(Date.now()-began).toBeLessThan(25000);
 expect(runs).toHaveLength(2);
 expect(runs[0]!.args.join(" ")).not.toContain("threads=1");
 expect(runs[1]!.args.slice(-2)).toEqual(["-Z","threads=1"]);
 for(const run of runs)expect(alive(run.pid)).toBe(false);
 expect(lines).toContain("[unit-cache] fake_unit: the compiler (pid "+runs[0]!.pid+")");
 expect(lines).toContain(" / [unit-cache] fake_unit: Der Compiler (pid "+runs[0]!.pid+")");
 expect(lines).toContain("attempt 2 of 2");
 expect(lines).toContain("Versuch 2 von 2");
 expect(lines).toContain("[unit-cache] stalled: the compiler of fake_unit (pid "+runs[1]!.pid+")");
 expect(lines).toContain(" / [unit-cache] Stillstand: Der Compiler von fake_unit (pid "+runs[1]!.pid+")");
 expect(lines).toContain("killed after 2 attempt(s)");
 expect(lines).toMatch(causes);
 expect(lines).toMatch(new RegExp(`tree ${runs[1]!.pid}:\\S+, of its ancestors \\d+:`,"u"));
},60000);

test.skipIf(process.platform==="win32")("a compiler that hangs once and runs on one thread succeeds: the failure is not reported and the unit is compiled twice, once",async()=>{
 const marker=join(tmpdir(),"unit-stall-once-"+process.pid);
 const file=fixture(`import {appendFileSync} from "node:fs";appendFileSync(${JSON.stringify(marker)},process.pid+"\\n");if(process.argv.includes("threads=1"))process.exit(0);setInterval(()=>{},1<<30);`);
 const{status,lines}=await wrap(file,"600");
 const runs=(await Bun.file(marker).text()).trim().split("\n");rmSync(marker,{force:true});
 expect(status).toBe(0);
 expect(runs).toHaveLength(2);
 expect(lines).toContain("compiling the unit again on 1 front-end thread(s), attempt 2 of 2");
 expect(lines).not.toContain("stalled:");
},60000);

test.skipIf(process.platform==="win32")("a compiler that computes for longer than the window is not stalled",async()=>{
 const file=fixture(`const end=Date.now()+4000;while(Date.now()<end);`);
 const{status,lines}=await wrap(file,"2500");
 expect(status).toBe(0);
 expect(lines).not.toContain("stalled");
});

test.skipIf(python===undefined)("the decisions and the verdicts of the clock equal the independent Python oracle",async()=>{
 const run=spawnSync(python!,["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const oracle=JSON.parse(run.stdout) as {decisions:string[];sequences:string[][]};
 expect(corpus.decisions.map(entry=>decideStallV1(entry.facts,corpus.limits)) as string[]).toEqual(oracle.decisions);
 expect(oracle.decisions).toEqual(corpus.decisions.map(entry=>entry.expected));
 const verdicts:string[][]=[];
 for(const sequence of corpus.sequences){
  const watch=new StallWatchV1({idleMilliseconds:corpus.limits.idleMilliseconds,pollMilliseconds:100,progressMilliseconds:corpus.limits.progressMilliseconds,starvedFactor:corpus.limits.starvedFactor},0),states:string[]=[];
  for(const sample of sequence.samples){
   const tree=sample.tree.map(([pid,state,cpu])=>row(pid as number,0,state as string,cpu as number));
   states.push(await watch.observe(tree,sample.at,{suspended:tree.some(entry=>entry.state.startsWith("T")),probe:async()=>({queued:sample.queued===true,overloaded:sample.overloaded})}));
  }
  verdicts.push(states);
 }
 expect(verdicts).toEqual(oracle.sequences);
 expect(verdicts).toEqual(corpus.sequences.map(sequence=>sequence.expected));
});

test("the supervisor kills a hung tree with its cause, but never a tree the broker queues, the warden stopped or an overloaded host starves inside the extended window",async()=>{
 const sleeping=[row(7,1,"S",0)],stoppedTree=[row(7,1,"T",0)],host=(level:string|undefined,swap:number,load:number):HostSampleV1=>({level,swapOutMegabytesPerSecond:swap,loadPerCoreBasisPoints:load});
 const calmHost=host("calm",0,0),dangerHost=host("danger",0,0),swapHost=host("calm",50,0),loadHost=host(undefined,0,15000);
 const watch=async(tree:readonly ProcessRowV1[],ports:Readonly<{queued?:()=>Promise<boolean|undefined>;host:()=>Promise<HostSampleV1|undefined>}>,virtualMilliseconds:number)=>{
  let clock=0,killed=false,cause:string|undefined;
  const stop=superviseStallV1(7,{idleMilliseconds:200,pollMilliseconds:1,progressMilliseconds:50,starvedFactor:4},(_tree,_ancestors,why)=>{killed=true;cause=why;},{table:async()=>{clock+=50;return clock>virtualMilliseconds?[]:tree;},kill:()=>undefined,now:()=>clock,...ports});
  while(clock<=virtualMilliseconds&&!killed)await new Promise(done=>setTimeout(done,1));
  stop();return{killed,cause};
 };
 const away=async()=>{throw Error("away");};
 expect(await watch(sleeping,{queued:async()=>true,host:async()=>calmHost},700)).toEqual({killed:false,cause:undefined});
 expect(await watch(sleeping,{queued:async()=>false,host:async()=>calmHost},700)).toEqual({killed:true,cause:"hung"});
 expect(await watch(sleeping,{queued:async()=>undefined,host:async()=>calmHost},700)).toEqual({killed:true,cause:"hung"});
 expect(await watch(sleeping,{queued:away,host:away},700)).toEqual({killed:true,cause:"hung"});
 expect(await watch(sleeping,{host:async()=>undefined},700)).toEqual({killed:true,cause:"hung"});
 expect(await watch(stoppedTree,{queued:async()=>false,host:async()=>calmHost},700)).toEqual({killed:false,cause:undefined});
});

test("an overloaded host (warden level, swap-out rate or load per core) holds the supervisor for four windows and then kills the tree as starved",async()=>{
 const sleeping=[row(7,1,"S",0)],host=(level:string|undefined,swap:number,load:number):HostSampleV1=>({level,swapOutMegabytesPerSecond:swap,loadPerCoreBasisPoints:load});
 const watch=async(sample:HostSampleV1,virtualMilliseconds:number)=>{
  let clock=0,cause:string|undefined;
  const stop=superviseStallV1(7,{idleMilliseconds:200,pollMilliseconds:1,progressMilliseconds:50,starvedFactor:4},(_tree,_ancestors,why)=>{cause=why;},{table:async()=>{clock+=50;return clock>virtualMilliseconds?[]:sleeping;},kill:()=>undefined,now:()=>clock,queued:async()=>false,host:async()=>sample});
  while(clock<=virtualMilliseconds&&cause===undefined)await new Promise(done=>setTimeout(done,1));
  stop();return cause;
 };
 for(const sample of[host("danger",0,0),host("guard",0,0),host("calm",50,0),host(undefined,0,15000)]){
  expect(await watch(sample,750)).toBeUndefined();
  expect(await watch(sample,1600)).toBe("starved");
 }
 expect(await watch(host("calm",49.9,14999),700)).toBe("hung");
});

test.skipIf(process.platform==="win32")("a compiler that the memory broker holds in its queue is not killed for its silence, and is killed once it is admitted and then stalls",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"unit-stall-broker-")),endpoint=join(directory,"broker.sock"),asked:number[][]=[];roots.push(directory);
 let queued=true;
 const server=createServer(socket=>{
  let text="";
  socket.on("error",()=>undefined);
  socket.on("data",chunk=>{
   text+=chunk;const at=text.indexOf("\n");if(at<0)return;
   const message=JSON.parse(text.slice(0,at));
   if(message.op==="queue"){asked.push(message.pids);socket.end(JSON.stringify({v:1,op:"queued",waiting:queued})+"\n");}
   else socket.destroy();
  });
 });
 await new Promise<void>(done=>server.listen(endpoint,()=>done()));
 const marker=join(directory,"pid"),file=fixture(`import {appendFileSync} from "node:fs";appendFileSync(${JSON.stringify(marker)},process.pid+"\\n");setInterval(()=>{},1<<30);`);
 const lines:string[]=[],write=process.stderr.write.bind(process.stderr);
 process.stderr.write=((chunk:string|Uint8Array)=>{lines.push(String(chunk));return true;}) as typeof process.stderr.write;
 const began=Date.now();
 const release=setTimeout(()=>{queued=false;},2500);
 try{
  const status=await wrapRustcV1(["--crate-name","fake_unit","--out-dir","o","-Z","threads=0"],{SEMIO_UNIT_CACHE_INNER:JSON.stringify([process.execPath,file]),SEMIO_UNIT_CACHE_STALL_MILLISECONDS:"600",[schema.definitions.Policy.const.broker.environment]:endpoint,[schema.definitions.Policy.const.broker.pass]:"test-pass"},process.cwd());
  const waited=Date.now()-began;
  expect(status).toBe(schema.definitions.Policy.const.stall.exitStatus);
  expect(waited).toBeGreaterThanOrEqual(2500+600-200);
  expect(asked.length).toBeGreaterThan(3);
  const pids=(await Bun.file(marker).text()).trim().split("\n").map(Number);
  expect(asked.filter(list=>list.includes(pids[0]!)).length).toBeGreaterThan(3);
  expect(lines.join("")).toContain("stalled: the compiler of fake_unit");
 }finally{clearTimeout(release);process.stderr.write=write;server.close();}
},60000);

test("without a warden state the operating system's memory pressure counts as overload, so a compiler paged out is starved, not hung",()=>{
 const reads=(text:string|undefined)=>()=>text;
 expect([osMemoryLevelV1("darwin",reads("1\n")),osMemoryLevelV1("darwin",reads("2")),osMemoryLevelV1("darwin",reads("4")),osMemoryLevelV1("darwin",reads("x")),osMemoryLevelV1("darwin",reads(undefined))]).toEqual(["calm","guard","danger",undefined,undefined]);
 expect([osMemoryLevelV1("linux",reads("some avg10=0.00 avg60=0.00 avg300=0.00 total=1")),osMemoryLevelV1("linux",reads("some avg10=12.5 avg60=1 avg300=1 total=1")),osMemoryLevelV1("linux",reads("some avg10=55.0 avg60=1 avg300=1 total=1")),osMemoryLevelV1("win32",reads(undefined))]).toEqual(["calm","guard","danger",undefined]);
 expect(hostOverloadedV1({level:osMemoryLevelV1("darwin",reads("2")),swapOutMegabytesPerSecond:0,loadPerCoreBasisPoints:0})).toBe(true);
});
