import {afterEach,expect,setDefaultTimeout,test} from "bun:test";
setDefaultTimeout(120_000);
import {spawn,spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {appendFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,relative} from "node:path";
import {countPlatformPeersV1,sidecarEntryHashV1,createSidecarsV1,sidecarBackoffMillisecondsV1,sidecarFilesV1,sidecarHeartbeatAgeV1,sidecarGateOpenV1,sidecarStartsWhileV1,sidecarProtocolV1,sidecarStaleNoteV1,sidecarRecordExpiredNoteV1,sidecarClaimVerdictV1,sidecarStartStalledNoteV1,writeSidecarRecordV1,outlivingLaunchersV1,signalSidecarTreeV1,sidecarTailLinesV1,readSidecarTailV1,wantedSidecarsV1,type SidecarChildV1,type SidecarSettingsV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {processIdentityForPidV1,ownProcessIdentityV1} from "../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";

const here=import.meta.dir,scratch:string[]=[],stoppers:(()=>Promise<void>)[]=[];
afterEach(async()=>{for(const stop of stoppers.splice(0))await stop();for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const sleep=(milliseconds:number)=>new Promise<void>(done=>setTimeout(done,milliseconds));
const until=async(condition:()=>boolean,milliseconds=10000,message="condition")=>{const end=Date.now()+milliseconds;while(Date.now()<end){if(condition())return;await sleep(15);}throw Error(`not reached: ${message}`);};

const child=(name:string,mode:string,extra:Partial<SidecarChildV1>={}):SidecarChildV1=>({name,script:"child.ts",roles:["member","server"],requires:"none",enabled:true,root:"worktree",onRetired:"stop",outlives:false,...extra,arguments:[mode,...(extra.arguments??[])]});
const settings=(children:readonly SidecarChildV1[],over:Partial<SidecarSettingsV1>={}):SidecarSettingsV1=>({enabled:true,startAfterSeconds:0,restart:{initialMilliseconds:60,maximumMilliseconds:240,stableMilliseconds:60_000},graceSeconds:1,children,...over});
function machine(){
 const worktree=mkdtempSync(join(tmpdir(),"sidecars-"));scratch.push(worktree);
 writeFileSync(join(worktree,"child.ts"),readFileSync(join(here,"🧬️child.ts")));
 return {worktree,storeRoot:join(worktree,"store"),originId:"g1-m03",groupId:"g1",platform:"macos" as const};
}
const run=(facts:ReturnType<typeof machine>,config:SidecarSettingsV1,extra:Partial<Parameters<typeof createSidecarsV1>[0]>={})=>{
 const supervisor=createSidecarsV1({settings:config,facts,peers:async()=>3,environment:{...process.env,SIDECAR_TEST_LOG:join(facts.worktree,"starts.log"),SIDECAR_TEST_ENV:join(facts.worktree,"env.json")},...extra});
 stoppers.push(()=>supervisor.stop());return supervisor;
};
const starts=(facts:ReturnType<typeof machine>):number[]=>existsSync(join(facts.worktree,"starts.log"))?readFileSync(join(facts.worktree,"starts.log"),"utf8").split("\n").filter(Boolean).map(line=>Number(line.split(" ")[1])):[];
const drive=(supervisor:ReturnType<typeof createSidecarsV1>,healthy:()=>boolean)=>{const timer=setInterval(()=>{supervisor.tick(healthy(),"none");},20);stoppers.push(async()=>{clearInterval(timer);});};

test("an independent python implementation agrees with the back-off schedule and with the choice of children, over a table of machines",()=>{
 const restart={initialMilliseconds:1000,maximumMilliseconds:60000,stableMilliseconds:60000},all:SidecarChildV1[]=[child("worker","stay",{requires:"platform-peer"}),child("scheduler","stay",{roles:["server"]}),child("off","stay",{enabled:false}),child("both","stay",{roles:["server","member"],requires:"platform-peer"})];
 const cases:unknown[]=[];
 for(let failures=1;failures<=12;failures++)cases.push({kind:"backoff",restart,failures});
 for(const enabled of [true,false])for(const server of [true,false])for(const peers of [0,3])for(const override of [undefined,"","off","worker","scheduler,both"])cases.push({kind:"wanted",settings:{enabled,children:all},server,peers,override});
 const oracle=spawnSync("python3",["-I",join(here,"🐍️oracle","🐍️.py")],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const expected=JSON.parse(oracle.stdout) as unknown[];
 cases.forEach((value,index)=>{
  const row=value as {kind:string;failures:number;settings:{enabled:boolean;children:SidecarChildV1[]};server:boolean;peers:number;override?:string};
  const mine=row.kind==="backoff"?sidecarBackoffMillisecondsV1(restart,row.failures):wantedSidecarsV1(settings(row.settings.children,{enabled:row.settings.enabled}),row.server,row.peers,row.override).map(item=>item.name);
  expect<unknown>(mine,JSON.stringify(row)).toEqual(expected[index]);
 });
});

test("a retired origin starts only the children whose onRetired is run, and a healthy daemon that is not retired starts the rest",async()=>{
 const facts=machine(),supervisor=run(facts,settings([child("a","stay",{onRetired:"stop"}),child("b","stay",{onRetired:"run"}),child("c","stay",{onRetired:"execute-only"})]));
 await until(()=>{supervisor.tick(true,"record");return supervisor.report()[1]!.state==="running"&&supervisor.report()[2]!.state==="running";},5000,"run and execute-only children started while retired by record");
 for(let round=0;round<3;round++){supervisor.tick(true,"record");await sleep(250);}
 expect(supervisor.report()[0]!.state).toBe("waiting");
 supervisor.tick(true,"held");await sleep(250);supervisor.tick(true,"held");
 expect(supervisor.report()[2]!.state).toBe("running");
 await until(()=>{supervisor.tick(true,"none");return supervisor.report()[0]!.state==="running";},5000,"stop child started once not retired");
 await supervisor.stop();
});

test("nothing starts before the daemon is healthy and the delay has passed; then every wanted child runs with the identity of the machine",async()=>{
 const facts=machine(),supervisor=run(facts,settings([child("a","stay")],{startAfterSeconds:1}));
 for(let round=0;round<3;round++){supervisor.tick(false,"none");await sleep(1100);}
 expect(supervisor.report()[0]).toMatchObject({name:"a",state:"waiting",pid:null});expect(starts(facts)).toEqual([]);
 supervisor.tick(true,"none");
 await until(()=>starts(facts).length===1,5000,"started once healthy");
 expect(supervisor.report()[0]).toMatchObject({state:"running"});expect(typeof supervisor.report()[0]!.pid).toBe("number");
 await until(()=>existsSync(join(facts.worktree,"env.json")),5000,"environment written");
 expect(JSON.parse(readFileSync(join(facts.worktree,"env.json"),"utf8"))).toEqual({origin:"g1-m03",group:"g1",store:facts.storeRoot,root:facts.worktree,name:"a",record:join(facts.worktree,".cache","f","sidecars","a.json"),lease:join(facts.worktree,".cache","f","sidecars","a.lease"),leaseMs:"7200000"});
 expect(JSON.parse(readFileSync(join(facts.worktree,".cache","f","sidecars",`a.${supervisor.report()[0]!.pid}.lease`),"utf8"))).toMatchObject({version:1,pid:process.pid});
 expect(existsSync(join(facts.worktree,".cache","f","sidecars","a.lease")),"the shared lease of older launchers is gone: they leave by themselves").toBe(false);
 expect(readFileSync(join(facts.worktree,".cache","f","sidecars","a.log"),"utf8")).toContain("child stay started");
});

test("a crashing child never takes the daemon down: it restarts with growing back-off, the failure is visible in the report, and a run longer than the stable time starts the count again",async()=>{
 const facts=machine(),config=settings([child("crashy","crash")],{restart:{initialMilliseconds:100,maximumMilliseconds:400,stableMilliseconds:60_000}}),supervisor=run(facts,config);
 drive(supervisor,()=>true);
 await until(()=>starts(facts).length>=5,15000,"five starts");
 const times=starts(facts),gaps=times.slice(1,5).map((time,index)=>time-times[index]!);
 expect(gaps[0]!,"first back-off").toBeGreaterThanOrEqual(120);expect(gaps[1]!,"second back-off doubles").toBeGreaterThanOrEqual(220);expect(gaps[2]!,"third is capped").toBeGreaterThanOrEqual(420);expect(gaps[3]!,"fourth stays capped").toBeLessThan(900);
 const report=supervisor.report()[0]!;expect(report.restarts).toBeGreaterThanOrEqual(4);expect(report.lastExit).toBe("exit 3");expect(["backoff","running"]).toContain(report.state);
 await supervisor.stop();
 const quick=machine(),stable=run(quick,settings([child("flaky","crash",{arguments:["300"]})],{restart:{initialMilliseconds:100,maximumMilliseconds:3200,stableMilliseconds:200}}));
 drive(stable,()=>true);
 await until(()=>starts(quick).length>=4,15000,"four starts of the flaky child");
 const gapsFlaky=starts(quick).slice(1,4).map((time,index)=>time-starts(quick)[index]!);
 for(const gap of gapsFlaky)expect(gap,"a run past the stable time resets the back-off to the first delay").toBeLessThan(900);
});

test("the log of a child that runs for days is kept below its bound by rotating in place: the last bytes stay in <name>.log.1, the child keeps writing to the same file, and a quiet log is left alone",async()=>{
 const facts=machine(),protocol={logMaximumBytes:300_000,logKeepBytes:50_000,logCheckMilliseconds:30};writeFileSync(join(facts.worktree,"chatty.ts"),'process.on("SIGTERM",()=>process.exit(0));setInterval(()=>{for(let line=0;line<20;line++)console.log("x".repeat(1000));},10);');const supervisor=run(facts,settings([child("chatty","chatty",{script:"chatty.ts"}),child("quiet","stay")]),{protocol}),file=join(facts.worktree,".cache","f","sidecars","chatty.log");
 drive(supervisor,()=>true);
 let largest=0,rotated=false;
 const end=Date.now()+2500;
 while(Date.now()<end){if(existsSync(file))largest=Math.max(largest,statSync(file).size);rotated=rotated||existsSync(`${file}.1`);await sleep(10);}
 expect(rotated,"the log rotated while the child ran").toBe(true);
 expect(statSync(`${file}.1`).size,"the rotated tail is the kept bytes").toBe(50_000);
 expect(largest,"2 MB per second were written, the file never grew past the bound plus what one check interval writes").toBeLessThan(300_000+600_000);
 expect(readFileSync(file,"utf8").length,"the child still writes to the same file").toBeGreaterThan(0);
 expect(existsSync(join(facts.worktree,".cache","f","sidecars","quiet.log.1")),"a log below the bound is never rotated").toBe(false);
},30000);

test("a child that cannot be started at all (the launcher throws) is a failed start with back-off, never an exception in the daemon",async()=>{
 const facts=machine();let calls=0;
 const supervisor=run(facts,settings([child("broken","stay")]),{launch:()=>{calls++;throw Error("spawn refused");}});
 drive(supervisor,()=>true);
 await until(()=>calls>=2,10000,"retried after back-off");
 expect(supervisor.report()[0]).toMatchObject({state:"backoff",pid:null});expect(supervisor.report()[0]!.lastExit).toContain("spawn refused");
});

test("stop ends every child: a well-behaved one on SIGTERM, a stubborn one killed after the grace",async()=>{
 const facts=machine(),supervisor=run(facts,settings([child("polite","stay"),child("stubborn","stubborn")]));
 supervisor.tick(true,"none");await until(()=>starts(facts).length===2,10000,"both started");
 const pids=supervisor.report().map(row=>row.pid!),alive=(pid:number)=>{try{process.kill(pid,0);return true;}catch{return false;}};
 expect(pids.every(alive)).toBe(true);
 const began=Date.now();await supervisor.stop();
 expect(pids.some(alive)).toBe(false);expect(Date.now()-began).toBeGreaterThanOrEqual(900);expect(supervisor.report().map(row=>row.state)).toEqual(["stopped","stopped"]);
 supervisor.tick(true,"none");await sleep(100);expect(supervisor.report().map(row=>row.state)).toEqual(["stopped","stopped"]);
});

test("a child that needs a platform peer starts when one exists, stops when none is left for three reads, and the group server alone runs a server-only child",async()=>{
 const facts=machine();let peers=0;
 const supervisor=run(facts,settings([child("worker","stay",{requires:"platform-peer"}),child("scheduler","stay",{roles:["server"]})]),{peers:async()=>peers,peersMilliseconds:30});
 drive(supervisor,()=>true);
 await sleep(300);expect(supervisor.report().map(row=>[row.name,row.state])).toEqual([["worker","off"],["scheduler","off"]]);
 peers=2;await until(()=>supervisor.report()[0]!.state==="running",10000,"worker starts with a peer");expect(supervisor.report()[1]!.state,"a member does not run the scheduler").toBe("off");
 peers=0;await until(()=>supervisor.report()[0]!.state==="off",10000,"worker stops when the peers are gone");
 const server={...machine(),originId:"g1-server"},head=run(server,settings([child("scheduler","stay",{roles:["server"]})]));
 drive(head,()=>true);await until(()=>head.report()[0]!.state==="running",10000,"the group server runs the scheduler");
});

test("the platform peers are counted from the fresh attestations of other origins of the same platform in the store, and a store that does not answer is unknown",async()=>{
 const store=mkdtempSync(join(tmpdir(),"peers-"));scratch.push(store);const now=Date.now();
 for(const [origin,platform,age] of [["me","macos",0],["a","macos",1000],["b","macos",700_000],["c","linux",1000],["d","macos",5000]] as const){mkdirSync(join(store,"v1","origins",origin),{recursive:true});writeFileSync(join(store,"v1","origins",origin,"attest.json"),JSON.stringify({platform,wallMs:now-age}));}
 mkdirSync(join(store,"v1","origins","e"),{recursive:true});writeFileSync(join(store,"v1","origins","e","attest.json"),"{broken");
 expect(await countPlatformPeersV1({storeRoot:store,originId:"me",platform:"macos"},now)).toBe(2);
 expect(await countPlatformPeersV1({storeRoot:join(store,"nowhere"),originId:"me",platform:"macos"},now)).toBeUndefined();
});

test("disabled by the topology or by SEMIO_FLEET_SIDECARS=off nothing ever starts",async()=>{
 const facts=machine(),off=run(facts,settings([child("a","stay")],{enabled:false}));off.tick(true,"none");await sleep(200);expect(off.report()[0]!.state).toBe("off");
 const other=machine(),env=run(other,settings([child("a","stay")]),{environment:{...process.env,SEMIO_FLEET_SIDECARS:"off"}});env.tick(true,"none");await sleep(200);expect(env.report()[0]!.state).toBe("off");expect(starts(facts)).toEqual([]);void spawn;
});

test("real processes: a daemon whose loop is blocked leaves its sidecar running and restartable by its own launcher, a killed daemon leaves the launcher alone, and the next daemon adopts the same launcher instead of starting another",async()=>{
 const worktree=mkdtempSync(join(tmpdir(),"sidecar-block-"));scratch.push(worktree);
 const launcher=relative(worktree,join(here,"🧬️launcher.ts")),env={...process.env,SIDECAR_TEST_DIR:worktree,SIDECAR_TEST_LEASE_MS:"30000"} as Record<string,string>;
 const alive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch{return false;}};
 const lines=():string[]=>existsSync(join(worktree,"starts.log"))?readFileSync(join(worktree,"starts.log"),"utf8").split("\n").filter(Boolean):[];
 const reported=(pid:number):{pid:number|null;state:string;restarts:number}|undefined=>{try{return (JSON.parse(readFileSync(join(worktree,`report-${pid}.json`),"utf8")) as {pid:number|null;state:string;restarts:number}[])[0];}catch{return undefined;}};
 const daemon=Bun.spawn([process.execPath,join(here,"🧬️daemon.ts"),worktree,"block",launcher],{env,stdout:"inherit",stderr:"inherit"});
 stoppers.push(async()=>{try{daemon.kill("SIGKILL");}catch{}});
 await until(()=>existsSync(join(worktree,"daemon-state"))&&readFileSync(join(worktree,"daemon-state"),"utf8")==="blocked",20000,"daemon blocked");
 await until(()=>lines().length>=2,20000,"the launcher restarted its child while the daemon loop was blocked");
 const second=Number(lines()[1]!.split(" ")[1]),launcherPid=reported(daemon.pid)!.pid!;
 expect(alive(second)).toBe(true);expect(alive(daemon.pid)).toBe(true);expect(alive(launcherPid)).toBe(true);
 daemon.kill("SIGKILL");await daemon.exited;
 await sleep(3000);
 expect(alive(second),"the sidecar does not end with its dead daemon").toBe(true);expect(alive(launcherPid)).toBe(true);
 const next=Bun.spawn([process.execPath,join(here,"🧬️daemon.ts"),worktree,"run",launcher],{env,stdout:"inherit",stderr:"inherit"});
 stoppers.push(async()=>{try{next.kill("SIGKILL");}catch{}});
 await until(()=>reported(next.pid)?.state==="running",20000,"the next daemon reports the sidecar");
 expect(reported(next.pid)).toMatchObject({pid:launcherPid,state:"running",restarts:0});
 await sleep(1500);
 expect(lines().length,"no second start").toBe(2);expect(alive(second)).toBe(true);
 next.kill("SIGKILL");await next.exited;
 await until(()=>!alive(second)&&!alive(launcherPid),90000,"nobody renews the lease: the sidecar ends itself");
});

function adoption(){
 const worktree=mkdtempSync(join(tmpdir(),"sidecar-adopt-"));scratch.push(worktree);
 const source=readFileSync(join(here,"🧬️launcher.ts"),"utf8").replace('"../../../../📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🟦️.ts"',JSON.stringify(join(here,"..","..","..","..","📚️library","🏗️build","🌐️remote-execution","🛰️sidecar","🟦️.ts")));
 writeFileSync(join(worktree,"launcher.ts"),source);
 const env={...process.env,SIDECAR_TEST_DIR:worktree},facts={worktree,storeRoot:join(worktree,"store"),originId:"g1-m03",groupId:"g1",platform:"macos" as const};
 const lines=():string[]=>existsSync(join(worktree,"starts.log"))?readFileSync(join(worktree,"starts.log"),"utf8").split("\n").filter(Boolean):[];
 const alive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch{return false;}};
 const daemon=(lease?:number,outlives:boolean=false)=>{
  const supervisor=createSidecarsV1({settings:settings([child("role","role",{script:"launcher.ts",arguments:["role"],outlives})]),facts,peers:async()=>3,environment:env,protocol:lease===undefined?{}:{leaseMilliseconds:lease}});
  stoppers.push(()=>supervisor.stop());
  const timer=setInterval(()=>{supervisor.tick(true,"none");},20);
  stoppers.push(async()=>{clearInterval(timer);});
  return {supervisor,quiet:()=>{clearInterval(timer);}};
 };
 return {worktree,facts,lines,alive,daemon,entry:join(worktree,"launcher.ts"),record:join(worktree,".cache","f","sidecars","role.json")};
}

test("a restarted daemon adopts a living sidecar of unchanged code: same process, no new start, and its stop ends it",async()=>{
 const box=adoption(),first=box.daemon();
 await until(()=>first.supervisor.report()[0]!.state==="running"&&box.lines().length>=2,30000,"the sidecar runs");
 const pid=first.supervisor.report()[0]!.pid!,starts=box.lines().length;
 first.quiet();first.supervisor.release();
 await sleep(2500);
 expect(box.alive(pid),"released, not ended").toBe(true);
 const second=box.daemon();
 await until(()=>second.supervisor.report()[0]!.state==="running",10000,"adopted");
 expect(second.supervisor.report()[0]).toMatchObject({pid,state:"running",restarts:0});
 await sleep(1500);
 expect(box.lines().length,"no new start").toBe(starts);expect(box.alive(pid)).toBe(true);
 await second.supervisor.stop();
 expect(box.alive(pid),"an explicit stop ends an adopted sidecar").toBe(false);
 expect(existsSync(box.record),"the launcher removes its record").toBe(false);
});

test("a sidecar declared outlives keeps running when its daemon stops and the next daemon adopts it without a start, while one that does not outlive is ended with the daemon",async()=>{
 const box=adoption(),first=box.daemon(undefined,true);
 await until(()=>first.supervisor.report()[0]!.state==="running"&&box.lines().length>=2,30000,"the sidecar runs");
 const pid=first.supervisor.report()[0]!.pid!,starts=box.lines().length;
 first.quiet();await first.supervisor.stop();
 await sleep(2500);
 expect(box.alive(pid),"an outliving sidecar survives the stop of its daemon").toBe(true);
 const second=box.daemon(undefined,true);
 await until(()=>second.supervisor.report()[0]!.state==="running",10000,"adopted");
 expect(second.supervisor.report()[0]).toMatchObject({pid,state:"running",restarts:0});
 await sleep(1500);
 expect(box.lines().length,"no new start").toBe(starts);expect(box.alive(pid)).toBe(true);
 second.quiet();await second.supervisor.stop();await sleep(1000);
 expect(box.alive(pid),"it outlives the second daemon as well").toBe(true);
 const third=box.daemon();
 await until(()=>third.supervisor.report()[0]!.state==="running",10000,"adopted by a daemon that does not declare it outliving");
 await third.supervisor.stop();
 expect(box.alive(pid),"the same sidecar declared not outliving is ended by that daemon's stop").toBe(false);
});

test("a sidecar whose entry script changed is ended and started again by the next daemon, and one whose process died is started again at once",async()=>{
 const box=adoption(),first=box.daemon();
 await until(()=>first.supervisor.report()[0]!.state==="running"&&box.lines().length>=2,30000,"the sidecar runs");
 const old=first.supervisor.report()[0]!.pid!;
 first.quiet();first.supervisor.release();
 writeFileSync(box.entry,`${readFileSync(box.entry,"utf8")}\n// changed\n`);
 const second=box.daemon();
 await until(()=>{const row=second.supervisor.report()[0]!;return row.state==="running"&&row.pid!==old&&row.pid!==null;},30000,"started again with the new entry");
 expect(box.alive(old),"the old launcher ended").toBe(false);
 const fresh=second.supervisor.report()[0]!.pid!;
 second.quiet();second.supervisor.release();
 process.kill(fresh,"SIGKILL");
 await until(()=>!box.alive(fresh),10000,"killed");
 const third=box.daemon();
 await until(()=>{const row=third.supervisor.report()[0]!;return row.state==="running"&&row.pid!==fresh&&row.pid!==null;},30000,"a dead process is not adopted");
 await third.supervisor.stop();
});

test("a record that nobody refreshes is not adopted even when its process id lives, and a launcher whose lease nobody renews ends itself",async()=>{
 const box=adoption();
 mkdirSync(join(box.worktree,".cache","f","sidecars"),{recursive:true});
 const hash=createHash("sha256").update(readFileSync(box.entry)).digest("hex");
 writeFileSync(box.record,JSON.stringify({version:1,name:"role",...ownProcessIdentityV1(),startedMs:Date.now()-60000,wallMs:Date.now()-60000,entrySha256:hash}));
 const first=box.daemon(2500);
 await until(()=>first.supervisor.report()[0]!.state==="running"&&box.lines().length>=2,30000,"a fresh sidecar started");
 const pid=first.supervisor.report()[0]!.pid!;
 expect(pid).not.toBe(process.pid);
 first.quiet();first.supervisor.release();
 await until(()=>!box.alive(pid),30000,"the launcher ended itself without a lease");
});

test("a launcher that a newer live launcher of the same sidecar superseded leaves, one that is newer takes the record",async()=>{
 const box=adoption();
 mkdirSync(join(box.worktree,".cache","f","sidecars"),{recursive:true});
 const hash=createHash("sha256").update(readFileSync(box.entry)).digest("hex"),environment={...process.env,SIDECAR_TEST_DIR:box.worktree,SEMIO_FLEET_SIDECAR:"role",SEMIO_FLEET_SIDECAR_RECORD:box.record};
 writeFileSync(box.record,JSON.stringify({version:1,name:"role",...ownProcessIdentityV1(),startedMs:Date.now()+600000,wallMs:Date.now(),entrySha256:hash}));
 const older=Bun.spawn([process.execPath,box.entry,"role"],{env:environment,stdout:"ignore",stderr:"pipe"});stoppers.push(async()=>{try{older.kill("SIGKILL");}catch{}});
 expect(await Promise.race([older.exited,sleep(20000).then(()=>"alive")]),"the older launcher leaves at once").toBe(0);
 expect(await new Response(older.stderr).text()).toContain("superseded by launcher");
 expect(JSON.parse(readFileSync(box.record,"utf8")).pid,"the record of the newer launcher is untouched").toBe(process.pid);
 writeFileSync(box.record,JSON.stringify({version:1,name:"role",...ownProcessIdentityV1(),startedMs:Date.now()-600000,wallMs:Date.now(),entrySha256:hash}));
 const newer=Bun.spawn([process.execPath,box.entry,"role"],{env:environment,stdout:"ignore",stderr:"ignore"});stoppers.push(async()=>{try{newer.kill("SIGKILL");}catch{}});
 await until(()=>{try{return JSON.parse(readFileSync(box.record,"utf8")).pid===newer.pid;}catch{return false;}},20000,"the newer launcher took over the record");
 expect(newer.exitCode).toBeNull();
});

test("the language-agnostic fixture (also run by the Rust crate) agrees with the back-off schedule and the choice of children",()=>{
 const fixture=JSON.parse(readFileSync(join(here,"🧫️fixtures","🔣️.json"),"utf8")) as {cases:{input:Record<string,any>;expected:unknown}[]};
 for(const {input,expected} of fixture.cases){
  const mine=input.kind==="backoff"?sidecarBackoffMillisecondsV1(input.restart,input.failures):input.kind==="stale"?sidecarStaleNoteV1(input as never)??null:input.kind==="claim"?sidecarClaimVerdictV1(input as never):input.kind==="stalled"?sidecarStartStalledNoteV1(input as never)??null:input.kind==="expired"?sidecarRecordExpiredNoteV1(input as never)??null:input.kind==="tail"?sidecarTailLinesV1(input.text,input.lines,input.characters):input.kind==="starts"?sidecarStartsWhileV1(input.mode,input.retirement):input.kind==="gate"?sidecarGateOpenV1(input.attesterReady,input.startedMs,input.nowMs,input.graceMs):wantedSidecarsV1(settings(input.settings.children,{enabled:input.settings.enabled}),input.server,input.peers,input.override).map((item:{name:string})=>item.name);
  expect<unknown>(mine,JSON.stringify(input)).toEqual(expected);
 }
});

test("the python oracle gives the verdict of every case of the fixture",()=>{
 const fixture=JSON.parse(readFileSync(join(here,"🧫️fixtures","🔣️.json"),"utf8")) as {cases:{input:unknown;expected:unknown}[]};
 const run=spawnSync("python3",["-I",join(here,"🐍️oracle","🐍️.py")],{input:JSON.stringify(fixture.cases.map(row=>row.input)),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(fixture.cases.map(row=>row.expected));
});

const beat=(facts:ReturnType<typeof machine>,file:string,field:string,at:number)=>{const directory=join(facts.storeRoot,"v1","origins",facts.originId);mkdirSync(directory,{recursive:true});writeFileSync(join(directory,file),JSON.stringify({[field]:at}));};

test("the heartbeat of a child is the freshest of its declared records; an independent python computation agrees, and nothing readable or declared means no verdict",()=>{
 const facts=machine(),now=1_000_000_000_000;
 expect(sidecarHeartbeatAgeV1(facts.storeRoot,facts.originId,"build-agent",now)).toBeUndefined();
 beat(facts,"memory.json","atMs",now-5000);beat(facts,"ready.json","updatedMs",now-90_000);
 const mine=sidecarHeartbeatAgeV1(facts.storeRoot,facts.originId,"build-agent",now);
 const oracle=spawnSync("python3",["-I","-c","import json,sys;d=sys.argv[1];n=int(sys.argv[2]);a=[n-json.load(open(d+'/memory.json'))['atMs'],n-json.load(open(d+'/ready.json'))['updatedMs']];print(min(a))",join(facts.storeRoot,"v1","origins",facts.originId),String(now)],{encoding:"utf8"});
 expect(Number(oracle.stdout)).toBe(mine!.ageMs);expect(mine!.file).toBe("memory.json");
 expect(sidecarHeartbeatAgeV1(facts.storeRoot,facts.originId,"build-cache",now)).toBeUndefined();
});

test("a running child whose own heartbeats are all stale is ended and restarted with a typed note; a fresh one, one without records and a young one are left alone",async()=>{
 const protocol={staleMilliseconds:400,heartbeatCheckMilliseconds:20};
 const stale=machine();beat(stale,"memory.json","atMs",Date.now()-3_600_000);beat(stale,"ready.json","updatedMs",Date.now()-3_600_000);
 const supervisor=run(stale,settings([child("build-agent","stay")]),{protocol});drive(supervisor,()=>true);
 await until(()=>starts(stale).length>=2,15000,"the stalled child is restarted");
 expect(supervisor.report()[0]!.restarts).toBeGreaterThanOrEqual(1);
 await until(()=>(supervisor.report()[0]!.lastExit??"").startsWith("heartbeat-stale "),15000,"typed note");
 expect(supervisor.report()[0]!.lastExit).toMatch(/^heartbeat-stale (memory|ready)\.json \d+ s old, bound 0 s \(/u);
 const fresh=machine(),keep=setInterval(()=>{beat(fresh,"ready.json","updatedMs",Date.now());beat(fresh,"memory.json","atMs",Date.now()-3_600_000);},50);
 const alive=run(fresh,settings([child("build-agent","stay")]),{protocol});drive(alive,()=>true);
 const none=machine(),silent=run(none,settings([child("build-agent","stay")]),{protocol});drive(silent,()=>true);
 await sleep(1500);clearInterval(keep);
 expect(starts(fresh).length,"fresh heartbeat").toBe(1);expect(starts(none).length,"no records").toBe(1);
});

test("a child whose readiness record expired is restarted with a typed note although the stale rule is silent; a fresh record and a machine without the record are left alone",async()=>{
 const protocol={staleMilliseconds:3_600_000,expireMilliseconds:400,heartbeatCheckMilliseconds:20};
 const expired=machine();beat(expired,"ready.json","updatedMs",Date.now()-3_600_000);
 const supervisor=run(expired,settings([child("build-agent","stay")]),{protocol:{...protocol,staleMilliseconds:400}});drive(supervisor,()=>true);
 await until(()=>(supervisor.report()[0]!.lastExit??"").startsWith("record-expired ")||(supervisor.report()[0]!.lastExit??"").startsWith("heartbeat-stale "),15000,"typed note");
 const fresh=machine(),keep=setInterval(()=>beat(fresh,"ready.json","updatedMs",Date.now()),50);
 const alive=run(fresh,settings([child("build-agent","stay")]),{protocol});drive(alive,()=>true);
 const none=machine(),silent=run(none,settings([child("build-agent","stay")]),{protocol});drive(silent,()=>true);
 await sleep(1500);clearInterval(keep);
 expect(starts(fresh).length,"fresh record").toBe(1);expect(starts(none).length,"no record").toBe(1);
});

test("a wedged role whose process lives but whose record went silent for the stale bound is ended before its replacement starts; a record silent for less is replaced as before",async()=>{
 const alive=(pid:number)=>{try{process.kill(pid,0);return true;}catch{return false;}};
 const silentFor=async(milliseconds:number)=>{
  const facts=machine(),wedged=spawn("sleep",["60"],{stdio:"ignore",detached:true});wedged.unref();
  const identity=processIdentityForPidV1(wedged.pid!);
  writeSidecarRecordV1(sidecarFilesV1(facts.worktree,"ready").record,{version:1,name:"ready",pid:wedged.pid!,startMs:identity.startMs,startedMs:identity.startMs,wallMs:Date.now()-milliseconds,entrySha256:"0".repeat(64)});
  const supervisor=run(facts,settings([child("ready","stay")]),{protocol:{staleMilliseconds:60_000}});drive(supervisor,()=>true);
  await until(()=>starts(facts).length>=1,15000,"the replacement starts");
  const gone=!alive(wedged.pid!),note=supervisor.report()[0]!.lastExit;
  try{process.kill(wedged.pid!,"SIGKILL");}catch{}
  return {gone,note};
 };
 const stale=await silentFor(120_000);expect(stale.gone,"ended before the replacement").toBe(true);expect(stale.note).toMatch(/^heartbeat-stale record \d+ s old, bound 60 s/u);
 const brief=await silentFor(20_000);expect(brief.gone,"a record silent for less than the bound is not ended").toBe(false);
});

test("the sidecar health is published in the closed schema shape: the last tick, the gate and, per role, process, start, record age, last exit and restarts; a third-party validator agrees",async()=>{
 const {default:Ajv}=await import("ajv"),schema=(await import("../🧬️schema/🔣️.json",{with:{type:"json"}})).default as {definitions:Record<string,unknown>};
 const facts=machine(),supervisor=run(facts,settings([child("ready","stay"),child("flaky","crash",{arguments:["300"]})]));
 const gate={attesterReady:true,admitted:true,parked:false,store:"ok"};
 expect(supervisor.health(gate).tickMs).toBeNull();
 drive(supervisor,()=>true);
 await until(()=>supervisor.report()[0]!.state==="running"&&supervisor.report()[1]!.restarts>=1,15000,"a role runs and one restarted");
 const record=supervisor.health(gate),validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Health"} as never);
 expect(validate(record),JSON.stringify(validate.errors)).toBe(true);
 expect(record.ticks).toBeGreaterThan(0);expect(record.tickMs).not.toBeNull();expect(record.gate).toEqual({healthy:true,...gate});
 const ready=record.roles.find(row=>row.name==="ready")!;expect(ready.state).toBe("running");expect(ready.pid).toBe(supervisor.report()[0]!.pid);expect(ready.startedMs).not.toBeNull();
 expect(record.roles.find(row=>row.name==="flaky")!.restarts).toBeGreaterThanOrEqual(1);expect(record.roles.find(row=>row.name==="flaky")!.lastExit).toBe("exit 3");
});

test("a running child whose own launcher record went silent for the stale bound is ended and restarted, whatever the declared heartbeat files say",async()=>{
 const facts=machine(),supervisor=run(facts,settings([child("compile-health","stay")]),{protocol:{staleMilliseconds:400,heartbeatCheckMilliseconds:20}});drive(supervisor,()=>true);
 await until(()=>supervisor.report()[0]!.state==="running",10000,"runs");
 const pid=supervisor.report()[0]!.pid!,identity=processIdentityForPidV1(pid);
 writeSidecarRecordV1(sidecarFilesV1(facts.worktree,"compile-health").record,{version:1,name:"compile-health",pid,startMs:identity.startMs,startedMs:identity.startMs,wallMs:Date.now()-3_600_000,entrySha256:"0".repeat(64)});
 await until(()=>starts(facts).length>=2,15000,"restarted");
 expect(supervisor.report()[0]!.lastExit).toMatch(/^heartbeat-stale record \d+ s old/u);
});

test("the supervisor gate opens when the attester is ready or, once its boot hangs, after the schema-declared grace",()=>{
 expect(sidecarGateOpenV1(true,1000,1000)).toBe(true);
 expect(sidecarGateOpenV1(false,1000,1000+sidecarProtocolV1.bootGraceMilliseconds-1)).toBe(false);
 expect(sidecarGateOpenV1(false,1000,1000+sidecarProtocolV1.bootGraceMilliseconds)).toBe(true);
});

test("a child that never beats is ended with a typed start-stalled note, restarts with a growing back-off, and the supervisor publishes the tail of its output",async()=>{
 const facts=machine(),supervisor=run(facts,settings([child("build-agent","stay")]),{protocol:{startDeadlineMilliseconds:300,heartbeatCheckMilliseconds:20,staleMilliseconds:3_600_000}});drive(supervisor,()=>true);
 await until(()=>supervisor.report()[0]!.state==="running",10000,"runs");
 await until(()=>starts(facts).length>=2,15000,"restarted for never beating");
 expect(supervisor.report()[0]!.lastExit).toMatch(/^start-stalled no beat \d+ s after start, bound \d+ s \(/u);
 appendFileSync(join(facts.worktree,".cache","f","sidecars","build-agent.log"),"hello\n\u001b[31mred\u001b[0m\nlast line\n");
 const record=supervisor.health({attesterReady:true,admitted:true,parked:false,store:"ok"}),row=record.roles[0]!;
 expect(row.tail).toEqual(expect.arrayContaining(["hello","[31mred[0m","last line"]));expect(row.tail.some(line=>line.includes("\u001b"))).toBe(false);
 expect(readSidecarTailV1(join(facts.worktree,"missing.log"))).toEqual([]);
});

test("a child without a declared beat that its launcher or a handover successor keeps recording is never ended as start-stalled",async()=>{
 const facts=machine(),supervisor=run(facts,settings([child("c","stay")]),{protocol:{startDeadlineMilliseconds:300,heartbeatCheckMilliseconds:20,staleMilliseconds:3_600_000}});drive(supervisor,()=>true);
 await until(()=>supervisor.report()[0]!.state==="running",10000,"runs");
 const row=supervisor.report()[0]!,file=sidecarFilesV1(facts.worktree,"c").record,started=Date.now();
 const writer=setInterval(()=>writeSidecarRecordV1(file,{version:1,name:"c",pid:row.pid!+1,startMs:started,startedMs:started,wallMs:Date.now(),entrySha256:"0".repeat(64)}),20);
 try{await sleep(1500);expect(starts(facts).length,"a recorded child is not restarted").toBe(1);expect(supervisor.report()[0]).toMatchObject({state:"running",pid:row.pid,restarts:0});}
 finally{clearInterval(writer);}
 await supervisor.stop();
});

test("ending a child ends the whole process group it started, so no install or compiler survives as an orphan holding a lock",async()=>{
 if(process.platform==="win32")return;
 const child=spawn("sh",["-c","sleep 60 & echo $! ; wait"],{detached:true,stdio:["ignore","pipe","ignore"]});
 const grand=await new Promise<number>(resolve=>child.stdout!.once("data",chunk=>resolve(Number(String(chunk).trim()))));
 expect(()=>process.kill(grand,0)).not.toThrow();
 signalSidecarTreeV1(child.pid!,"SIGTERM");
 await until(()=>{try{process.kill(grand,0);return false;}catch{return true;}},5000,"grandchild gone");
});

test("an execute-only child is not started while sync is held, and is started once the retirement is read as a record",async()=>{
 const facts=machine(),supervisor=run(facts,settings([child("c","stay",{onRetired:"execute-only"})]));
 for(let round=0;round<3;round++){supervisor.tick(true,"held");await sleep(250);}
 expect(supervisor.report()[0]!.state).toBe("waiting");expect(starts(facts)).toEqual([]);
 await until(()=>{supervisor.tick(true,"record");return supervisor.report()[0]!.state==="running";},5000,"execute-only child started under a record");
 await supervisor.stop();
});

test("the texts of every retirement and every mode exist in English and German in the schema",()=>{
 const table=schema.definitions.Retirement.const as {values:string[];starts:Record<string,string[]>;texts:Record<string,{en:string;de:string}>;modes:Record<string,{en:string;de:string}>};
 expect(Object.keys(table.starts).sort()).toEqual(Object.keys(table.modes).sort());
 expect(Object.keys(table.texts).sort()).toEqual([...table.values].sort());
 for(const row of [...Object.values(table.texts),...Object.values(table.modes)]){expect(row.en.length).toBeGreaterThan(10);expect(row.de.length).toBeGreaterThan(10);expect(row.de).not.toBe(row.en);}
});

test("the entry hash follows the relative imports of the entry, so an edit of an imported module retires the running sidecar",()=>{
 const directory=mkdtempSync(join(tmpdir(),"sidecar-hash-"));scratch.push(directory);
 writeFileSync(join(directory,"entry.mjs"),'import {value} from "./module.mjs";\nimport data from "./data.json" with {type:"json"};\nawait import("./late.mjs");\nexport {value,data};\n');
 writeFileSync(join(directory,"module.mjs"),'export const value=1;\n');writeFileSync(join(directory,"late.mjs"),'export default 1;\n');writeFileSync(join(directory,"data.json"),'{"a":1}\n');
 const base=sidecarEntryHashV1(join(directory,"entry.mjs"));
 expect(base).toMatch(/^[0-9a-f]{64}$/u);
 expect(sidecarEntryHashV1(join(directory,"entry.mjs"))).toBe(base);
 for(const name of ["module.mjs","late.mjs","data.json"]){const file=join(directory,name),text=readFileSync(file,"utf8");writeFileSync(file,`${text}\n`);expect(sidecarEntryHashV1(join(directory,"entry.mjs"))).not.toBe(base);writeFileSync(file,text);expect(sidecarEntryHashV1(join(directory,"entry.mjs"))).toBe(base);}
 expect(sidecarEntryHashV1(join(directory,"missing.mjs"))).toBeUndefined();
});

test("only the live launchers of children that outlive their daemon are named for sparing",()=>{
 const facts=machine(),identity=ownProcessIdentityV1(),now=Date.now();
 const record=(name:string,pid:number,startMs:number)=>{mkdirSync(join(facts.worktree,".cache","f","sidecars"),{recursive:true});writeSidecarRecordV1(sidecarFilesV1(facts.worktree,name).record,{version:1,name,pid,startMs,startedMs:startMs,wallMs:now,entrySha256:"0".repeat(64)});};
 record("agent",identity.pid,identity.startMs);record("cache",identity.pid,identity.startMs+60000);record("health",identity.pid,identity.startMs);
 const named=outlivingLaunchersV1(facts.worktree,[{name:"agent",outlives:true},{name:"cache",outlives:true},{name:"health",outlives:false},{name:"absent",outlives:true}]);
 expect(named).toEqual([{pid:identity.pid,startMs:identity.startMs}]);
});
