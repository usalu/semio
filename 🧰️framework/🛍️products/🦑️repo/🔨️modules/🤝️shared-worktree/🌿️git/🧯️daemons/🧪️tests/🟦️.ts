/** 🧯️ Contract: every helper daemon is attributed to the repo it serves by evidence of the daemon itself (socket on macOS and Linux, named pipe on Windows), on every platform with the same typed model, an idle daemon above the declared bound is retired through git's own stop after a verified idle check, a daemon with a client is never stopped, and every stop is recorded with its reason. The Python oracle decides every fixture vector independently; a real git daemon proves the socket attribution and the client check against `lsof -t`.
 * @see ./🐍️oracle/🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {requirePinnedTestToolV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {fsmonitorRunsV1} from "../../🟦️.ts";
import {HELPER_DAEMON_BOUNDS_V1,censusHelperDaemonsV1,formatHelperDaemonV1,formatHelperRetirementV1,helperActivityV1,helperClientsV1,helperIdleVerdictV1,helperMemoryTextV1,helperRetirementOfV1,helperSampleFromTextsV1,readHelperRetirementsV1,recordHelperRetirementV1,retireIdleHelperDaemonsV1,systemHelperPortsV1,windowsHelperTableV1,type HelperDaemonV1,type HelperPortsV1,type HelperRetirementV1} from "../🟦️.ts";
import {HELPER_REAPING_V1,helperAgeV1,helperReapPlanV1,reapHelperDaemonsV1,systemHelperReapPortsV1,type HelperGroupV1,type HelperReapPortsV1} from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

setDefaultTimeout(120_000);
const MiB=1_048_576,fixturePath=fileURLToPath(new URL("./🧫️fixtures/🔣️.json",import.meta.url)),oraclePath=fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url));
const oracle=(()=>{const done=spawnSync(requirePinnedTestToolV1("python"),["-I",oraclePath,fixturePath],{encoding:"utf8",maxBuffer:1<<24});expect(done.status,done.stderr).toBe(0);return JSON.parse(done.stdout) as Record<string,Record<string,unknown>>;})();
const scratch:string[]=[],darwin=process.platform==="darwin"?test:test.skip;
const git=(cwd:string,...args:string[])=>Bun.spawnSync(["git","-C",cwd,...args],{stdin:"ignore",stdout:"ignore",stderr:"ignore",env:{...process.env,GIT_CONFIG_GLOBAL:"/dev/null",GIT_CONFIG_NOSYSTEM:"1"}});
const repository=():string=>{const root=realpathSync(mkdtempSync(join(process.platform==="darwin"&&tmpdir().length>40?"/tmp":tmpdir(),"hd-")));scratch.push(root);git(root,"init","-q");return root;};
afterAll(()=>{for(const root of scratch){git(root,"fsmonitor--daemon","stop");rmSync(root,{recursive:true,force:true});}});

test("the declared bound is a quarter gigabyte checked every five minutes over an idle window of ten seconds",()=>{
 expect(HELPER_DAEMON_BOUNDS_V1).toMatchObject({maximumBytes:268_435_456,checkMilliseconds:300_000,idleWindowMilliseconds:10_000});
});

test("client counts, process activity and idle verdicts of every fixture vector equal the expectation and the independent Python oracle",()=>{
 for(const vector of fixture.clients){expect([vector.id,helperClientsV1(vector.text)??null]).toEqual([vector.id,vector.expect]);expect([vector.id,oracle.clients![vector.id]]).toEqual([vector.id,vector.expect]);}
 for(const vector of fixture.activity){expect([vector.id,helperActivityV1(vector.text)??null]).toEqual([vector.id,vector.expect]);expect([vector.id,oracle.activity![vector.id]]).toEqual([vector.id,vector.expect]);}
 for(const vector of fixture.verdicts){
  const sample=(row:{clients:number|null;activity:{sleeping:boolean;cpuMilliseconds:number}|null})=>({clients:row.clients??undefined,activity:row.activity??undefined});
  expect([vector.id,helperIdleVerdictV1(sample(vector.before),sample(vector.after))]).toEqual([vector.id,vector.expect]);
  expect([vector.id,oracle.verdicts![vector.id]]).toEqual([vector.id,vector.expect]);
 }
});

test("daemons are attributed by their socket and never by their working directory, which is never asked",async()=>{
 for(const vector of fixture.attribution){
  const calls:string[]=[];
  const run=async(command:string,args:readonly string[]):Promise<string>=>{
   calls.push([command,...args].join(" "));
   if(command==="ps")return vector.ps;
   if(command==="lsof")return (vector.lsof as Record<string,string>)[args[args.indexOf("-p")+1]!]??"";
   throw Error(`unexpected ${command}`);
  };
  const found=await systemHelperPortsV1("darwin",{run,measure:async()=>1}).daemons();
  expect([vector.id,found.map(row=>({pid:row.pid,repo:row.repo??null}))]).toEqual([vector.id,vector.expect]);
  expect([vector.id,oracle.attribution![vector.id]]).toEqual([vector.id,vector.expect]);
  expect(calls.every(call=>call==="ps -axo pid=,command="||/^lsof -a -p \d+ (?:-U -Fn|-Fftn)$/u.test(call))).toBe(true);
 for(const [pid,cwd] of Object.entries(vector.cwd as Record<string,string>)){const want=vector.expect.find(item=>item.pid===Number(pid))?.repo??null,got=found.find(row=>row.pid===Number(pid))?.repo??null;expect([vector.id,pid,got]).toEqual([vector.id,pid,want]);if(want!==cwd)expect(got).not.toBe(cwd);}
 }
 const unix=systemHelperPortsV1("linux",{run:async(command:string,args:readonly string[])=>{if(command==="ps"&&args[0]==="-axo")return "  31 /usr/bin/git fsmonitor--daemon run --detach\n";if(command==="lsof")return "p31\nf5\nn/home/u/semio/.git/fsmonitor--daemon.ipc\n";throw Error(`unexpected ${command}`);},measure:async()=>3});
 expect(await unix.daemons()).toEqual([{kind:"git-fsmonitor",pid:31,repo:"/home/u/semio",bytes:3*MiB}]);
});

test("the Windows collector table, its attribution by pipe owner, its clients and its activity equal the fixture and the independent Python oracle",()=>{
 for(const vector of fixture.windows){
  const text=("text" in vector?vector.text:JSON.stringify(vector.listing)) as string,table=windowsHelperTableV1(text);
  const result={daemons:table.daemons.map(row=>({pid:row.pid,repo:row.repo??null,bytes:row.bytes})),samples:Object.fromEntries([...table.samples].map(([pid,sample])=>[String(pid),{clients:sample.clients??null,activity:sample.activity??null}]))};
  expect([vector.id,result]).toEqual([vector.id,vector.expect] as never);
  expect([vector.id,oracle.windows![vector.id]]).toEqual([vector.id,vector.expect]);
 }
});

test("the Windows ports retire an idle daemon, keep one with a client, a busy or an unattributed one, and each scenario equals the independent Python oracle",async()=>{
 for(const vector of fixture.windowsScenarios){
  let call=0;const stops:string[]=[],records:HelperRetirementV1[]=[];
  const run=async(command:string,args:readonly string[]):Promise<string>=>{
   expect([command,args.slice(0,3)]).toEqual(["powershell.exe",["-NoProfile","-NonInteractive","-Command"]]);
   expect(args[3]).toContain("SemioHelperProbe");
   return JSON.stringify(vector.listings[Math.min(call++,vector.listings.length-1)]);
  };
  const ports=systemHelperPortsV1("win32",{run,runs:async()=>vector.runs,stop:async repo=>{stops.push(repo);return vector.stop;},now:()=>1_700_000_000_000,sleep:async()=>undefined});
  const pass=await retireIdleHelperDaemonsV1({maximumBytes:vector.maximumBytes,windowMilliseconds:vector.windowMilliseconds,ports,record:async row=>{records.push(row);}});
  const result={retired:pass.retired.map(row=>row.pid),kept:Object.fromEntries(pass.kept.map(row=>[String(row.pid),row.keep]))};
  expect([vector.id,result]).toEqual([vector.id,vector.expect] as never);
  expect([vector.id,oracle.windowsScenarios![vector.id]]).toEqual([vector.id,vector.expect]);
  expect([vector.id,stops.length]).toEqual([vector.id,vector.expect.retired.length+(vector.id==="win-stop-refused"?1:0)]);
  if(stops.length>0)expect(stops).toEqual(["C:\\Users\\u\\semio"]);
  expect([vector.id,records.map(row=>row.pid)]).toEqual([vector.id,stops.length>0?[21]:[]]);
 }
});

test("a failing collector lists no Windows daemon and a daemon missing from a later table has an unread sample",async()=>{
 const failing=systemHelperPortsV1("win32",{run:async()=>{throw Error("no powershell");}});
 expect(await censusHelperDaemonsV1(failing)).toEqual([]);
 expect(await failing.sample({pid:21,repo:"C:\\r"}).catch(()=>"rejected")).toBe("rejected");
 const empty=systemHelperPortsV1("win32",{run:async()=>JSON.stringify({git:[]})});
 expect(await empty.sample({pid:21,repo:"C:\\r"})).toEqual({clients:undefined,activity:undefined});
});

test("memory texts, record rows and the status lines of every fixture vector equal the expectation and the independent Python oracle",()=>{
 for(const vector of fixture.memory){expect([vector.bytes,helperMemoryTextV1(vector.bytes)]).toEqual([vector.bytes,vector.expect]);expect([vector.bytes,oracle.memory![String(vector.bytes)]]).toEqual([vector.bytes,vector.expect]);}
 for(const vector of fixture.retirements){
  const rows=vector.text.split("\n").flatMap(line=>{try{const row=helperRetirementOfV1(JSON.parse(line));return row===undefined?[]:[row];}catch{return [];}});
  expect([vector.id,rows]).toEqual([vector.id,vector.expect] as never);
  expect([vector.id,oracle.retirements![vector.id]]).toEqual([vector.id,vector.expect]);
 }
 for(const vector of fixture.lines){
  const language=vector.language as "en"|"de",text="daemon" in vector?formatHelperDaemonV1(language,{kind:"git-fsmonitor",pid:vector.daemon!.pid,repo:vector.daemon!.repo,bytes:vector.daemon!.bytes} as HelperDaemonV1):formatHelperRetirementV1(language,vector.retirement as HelperRetirementV1);
  expect([vector.id,text]).toEqual([vector.id,vector.expect]);
 }
});

const fakePorts=(vector:(typeof fixture.scenarios)[number],stops:string[]):HelperPortsV1=>{
 const seen=new Map<number,number>(),by=new Map(vector.daemons.map(daemon=>[daemon.pid,daemon]));
 return {
  daemons:async()=>vector.daemons.map(daemon=>({kind:"git-fsmonitor" as const,pid:daemon.pid,repo:daemon.repo??undefined,bytes:daemon.bytes})),
  sample:async({pid})=>{const at=seen.get(pid)??0,daemon=by.get(pid)!,pick=(list:readonly string[])=>list[Math.min(at,list.length-1)]!;seen.set(pid,at+1);return helperSampleFromTextsV1(pick(daemon.sockets),pick(daemon.activity));},
  runs:async repo=>vector.daemons.find(daemon=>daemon.repo===repo)!.runs,
  stop:async repo=>{stops.push(repo);return vector.daemons.find(daemon=>daemon.repo===repo)!.stop;},
  now:()=>1_700_000_000_000,
  sleep:async()=>undefined
 };
};

test("fake daemons: an idle one above the bound is retired, one with a client is never stopped, and each scenario equals the independent Python oracle",async()=>{
 for(const vector of fixture.scenarios){
  const stops:string[]=[],records:HelperRetirementV1[]=[];
  const pass=await retireIdleHelperDaemonsV1({maximumBytes:vector.maximumBytes,windowMilliseconds:vector.windowMilliseconds,ports:fakePorts(vector,stops),record:async row=>{records.push(row);}});
  const result={retired:pass.retired.map(row=>row.pid),kept:Object.fromEntries(pass.kept.map(row=>[String(row.pid),row.keep]))};
  expect([vector.id,result]).toEqual([vector.id,vector.expect] as never);
  expect([vector.id,oracle.scenarios![vector.id]]).toEqual([vector.id,vector.expect]);
  const withClient=vector.daemons.filter(daemon=>daemon.sockets.some(text=>(helperClientsV1(text)??0)>0)).map(daemon=>daemon.repo);
  expect([vector.id,stops.filter(repo=>withClient.includes(repo))]).toEqual([vector.id,[]]);
  expect([vector.id,stops.length]).toEqual([vector.id,vector.expect.retired.length+(vector.id==="stop-refused"?1:0)]);
  expect(records.map(row=>row.pid).sort()).toEqual(vector.id==="stop-refused"?[24]:vector.expect.retired);
  for(const row of records)expect(row).toMatchObject({kind:"git-fsmonitor",boundBytes:vector.maximumBytes,idleMs:vector.windowMilliseconds,reason:vector.id==="stop-refused"?"stop-refused":"idle-above-bound",atMs:1_700_000_000_000});
 }
});

test("a pass that is aborted in the idle window stops nothing and records nothing",async()=>{
 const vector=fixture.scenarios.find(row=>row.id==="idle-2gib-retired")!,stops:string[]=[],records:HelperRetirementV1[]=[],controller=new AbortController();
 const ports={...fakePorts(vector,stops),sleep:async()=>{controller.abort();}};
 const pass=await retireIdleHelperDaemonsV1({maximumBytes:vector.maximumBytes,windowMilliseconds:vector.windowMilliseconds,ports,record:async row=>{records.push(row);},signal:controller.signal});
 expect([pass.retired,pass.kept,stops,records]).toEqual([[],[],[],[]]);
});

test("the census lists every daemon with its repo and bytes, the largest first, and survives a failing listing",async()=>{
 const vector=fixture.scenarios.find(row=>row.id==="two-repos-one-busy")!,census=await censusHelperDaemonsV1(fakePorts(vector,[]));
 expect(census.map(row=>[row.pid,row.repo,row.bytes])).toEqual([[23,"/Users/u/b",2600*MiB],[22,"/Users/u/a",2500*MiB]]);
 expect(await censusHelperDaemonsV1({...fakePorts(vector,[]),daemons:async()=>{throw Error("listing failed");}})).toEqual([]);
});

test("a retirement is recorded with its reason, read back in order, bounded to the declared record size, and said in English and German",async()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"hr-")));scratch.push(directory);
 const row=(pid:number):HelperRetirementV1=>({atMs:1000+pid,kind:"git-fsmonitor",repo:"/Users/u/semio",pid,bytes:2*1_073_741_824,boundBytes:256*MiB,idleMs:10_000,reason:"idle-above-bound"});
 expect(await readHelperRetirementsV1(directory)).toEqual([]);
 for(let pid=2;pid<2+HELPER_DAEMON_BOUNDS_V1.recordLimit+5;pid++)await recordHelperRetirementV1(directory,row(pid));
 const rows=await readHelperRetirementsV1(directory);
 expect([rows.length,rows[0]!.pid,rows.at(-1)!.pid]).toEqual([HELPER_DAEMON_BOUNDS_V1.recordLimit,7,206]);
 expect(rows.at(-1)).toEqual(row(206));
 expect(formatHelperRetirementV1("en",row(9))).toBe("helper git fsmonitor retired (repo /Users/u/semio): 2.0 GB above the bound of 256 MB, idle 10 s, reason idle above the memory bound");
 expect(formatHelperRetirementV1("de",row(9))).toBe("Hilfsdaemon git fsmonitor beendet (Repo /Users/u/semio): 2.0 GB ueber der Grenze von 256 MB, 10 s Leerlauf, Grund ruhend ueber der Speichergrenze");
});

test("the declared reaping checks every minute, settles for thirty seconds, confirms an orphan after five and gives a termination five seconds",()=>{
 expect(HELPER_REAPING_V1).toEqual({checkMilliseconds:60_000,settleMilliseconds:30_000,confirmMilliseconds:5_000,graceMilliseconds:5_000});
});

test("process ages and reaping plans of every fixture vector equal the expectation and the independent Python oracle",()=>{
 for(const vector of fixture.ages){expect([vector.id,helperAgeV1(vector.text)??null]).toEqual([vector.id,vector.expect]);expect([vector.id,oracle.ages![vector.id]]).toEqual([vector.id,vector.expect]);}
 for(const vector of fixture.reaping.plans){
  const group:HelperGroupV1={repo:vector.group.repo,runs:vector.group.runs??undefined,daemons:vector.group.daemons.map(daemon=>({pid:daemon.pid,ageMs:daemon.ageMs??undefined}))};
  const plan=helperReapPlanV1(group,fixture.reaping.settleMilliseconds),shown={repo:plan.repo,keep:plan.keep??null,reap:plan.reap,...plan.defer===undefined?{}:{defer:plan.defer}};
  expect([vector.id,shown]).toEqual([vector.id,vector.expect] as never);
  expect([vector.id,oracle.plans![vector.id]]).toEqual([vector.id,vector.expect]);
 }
});

const reapMachine=(groups:Readonly<Record<string,{runs:readonly boolean[];ages:Readonly<Record<number,readonly (number|undefined)[]>>}>>)=>{
 const ended:number[]=[],slept:number[]=[],reads=new Map<string,number>(),calls=new Map<number,number>();
 const ports:HelperReapPortsV1={
  daemons:async()=>Object.entries(groups).flatMap(([repo,group])=>Object.keys(group.ages).map(pid=>({kind:"git-fsmonitor" as const,pid:Number(pid),repo,bytes:null}))).concat([{kind:"git-fsmonitor",pid:900,repo:undefined as never,bytes:null}]),
  runs:async repo=>{const at=reads.get(repo)??0;reads.set(repo,at+1);const list=groups[repo]!.runs;return list[Math.min(at,list.length-1)]!;},
  age:async pid=>{const at=calls.get(pid)??0;calls.set(pid,at+1);const list=Object.values(groups).flatMap(group=>pid in group.ages?[group.ages[pid]!]:[])[0]!;return list[Math.min(at,list.length-1)];},
  terminate:async pid=>{ended.push(pid);return true;},
  sleep:async milliseconds=>{slept.push(milliseconds);}
 };
 return {ports,ended,slept};
};

test("the reaping ends the superseded daemons of a repo, keeps the newest, never touches an unattributed daemon and defers a settling or unreadable group",async()=>{
 const {ports,ended,slept}=reapMachine({
  "/dup":{runs:[true],ages:{10:[600_000],11:[300_000],12:[100_000]}},
  "/young":{runs:[true],ages:{20:[600_000],21:[1_000]}},
  "/blind":{runs:[true],ages:{30:[600_000],31:[undefined]}},
  "/one":{runs:[true],ages:{40:[600_000]}}
 });
 const pass=await reapHelperDaemonsV1({ports,confirmMilliseconds:5,graceMilliseconds:5});
 expect(ended.sort((left,right)=>left-right)).toEqual([10,11]);
 expect(pass.reaped).toEqual([{repo:"/dup",pid:10,reason:"superseded"},{repo:"/dup",pid:11,reason:"superseded"}]);
 expect(pass.failed).toEqual([]);
 expect(pass.deferred).toEqual([{repo:"/blind",defer:"unverified"},{repo:"/one",defer:"single"},{repo:"/young",defer:"settling"}]);
 expect(slept).toEqual([]);
});

test("an orphan verdict is confirmed after the delay with fresh readings: a daemon that git reports running afterwards is a duplicate, not an orphan",async()=>{
 const stable=reapMachine({"/gone":{runs:[false],ages:{10:[600_000],11:[300_000]}}});
 const first=await reapHelperDaemonsV1({ports:stable.ports,confirmMilliseconds:5_000});
 expect([stable.slept,stable.ended.sort((left,right)=>left-right),first.reaped.map(row=>row.reason)]).toEqual([[5_000],[10,11],["orphan","orphan"]]);
 const flaky=reapMachine({"/slow":{runs:[false,true],ages:{10:[600_000],11:[300_000]}}});
 const second=await reapHelperDaemonsV1({ports:flaky.ports,confirmMilliseconds:5_000});
 expect([flaky.slept,flaky.ended,second.reaped.map(row=>[row.pid,row.reason])]).toEqual([[5_000],[10],[[10,"superseded"]]]);
 const young=reapMachine({"/new":{runs:[false],ages:{10:[600_000],11:[2_000]}}});
 expect((await reapHelperDaemonsV1({ports:young.ports})).reaped).toEqual([]);
 expect(young.slept).toEqual([]);
});

test("a termination that fails is listed, an abort ends no daemon and a failing census reaps nothing",async()=>{
 const {ports}=reapMachine({"/dup":{runs:[true],ages:{10:[600_000],11:[300_000]}}});
 expect(await reapHelperDaemonsV1({ports:{...ports,terminate:async()=>false}})).toMatchObject({reaped:[],failed:[{repo:"/dup",pid:10}]});
 expect(await reapHelperDaemonsV1({ports:{...ports,terminate:async()=>{throw Error("denied");}}})).toMatchObject({reaped:[],failed:[{repo:"/dup",pid:10}]});
 const controller=new AbortController();controller.abort();
 expect((await reapHelperDaemonsV1({ports,signal:controller.signal})).reaped).toEqual([]);
 expect(await reapHelperDaemonsV1({ports:{...ports,daemons:async()=>{throw Error("no ps");}}})).toEqual({reaped:[],failed:[],deferred:[]});
});

test("the system reaping ports read the age from ps, signal only a process that is still as old as judged, escalate to SIGKILL after the grace and never signal on Windows",async()=>{
 const ages:Record<number,string[]>={},signals:string[]=[];
 const run=async(command:string,args:readonly string[]):Promise<string>=>{
  expect([command,args.slice(0,2)]).toEqual(["ps",["-o","etime="]]);
  const pid=Number(args[3]),list=ages[pid]??[],text=list.length>1?list.shift()!:list[0];
  if(text===undefined)throw Error("no such process");
  return text;
 };
 const kill=(pid:number,signal:string)=>{signals.push(`${signal} ${pid}`);if(signal==="SIGKILL")ages[pid]=[];};
 const ports=systemHelperReapPortsV1("darwin",{run,kill,sleep:async()=>undefined});
 ages[1]=["10:00"];expect(await ports.age(1)).toBe(600_000);
 ages[2]=["10:00","10:00","10:00"];ages[2]!.push("10:00");
 expect(await ports.terminate(2,600_000,100)).toBe(true);
 expect(signals).toEqual(["SIGTERM 2","SIGKILL 2"]);
 signals.length=0;ages[3]=["00:05"];expect(await ports.terminate(3,600_000,100)).toBe(false);expect(signals).toEqual([]);
 ages[4]=[];expect(await ports.terminate(4,600_000,100)).toBe(true);expect(signals).toEqual([]);
 const windows=systemHelperReapPortsV1("win32",{run,kill,sleep:async()=>undefined});
 expect(await windows.age(1)).toBeUndefined();expect(await windows.terminate(1,0,0)).toBe(true);expect(signals).toEqual([]);
});

darwin("a real superseded daemon whose socket file was replaced and a real orphan whose socket file was removed are ended, and the daemon that serves stays",async()=>{
 const root=repository(),socket=`${root}/.git/fsmonitor--daemon.ipc`,start=()=>expect(git(root,"-c","core.fsmonitor=true","fsmonitor--daemon","start").exitCode).toBe(0);
 const holders=():number[]=>spawnSync("lsof",["-t",socket],{encoding:"utf8"}).stdout.split("\n").filter(Boolean).map(Number);
 const live=(pid:number)=>spawnSync("ps",["-o","etime=","-p",String(pid)],{encoding:"utf8"}).stdout.trim()!=="";
 start();
 const [first]=holders();
 rmSync(socket);
 expect(await fsmonitorRunsV1(root)).toBe(false);
 await Bun.sleep(1500);
 start();
 const second=holders().find(pid=>pid!==first)!;
 expect([live(first!),live(second),await fsmonitorRunsV1(root)]).toEqual([true,true,true]);
 const system=systemHelperReapPortsV1(),ports:HelperReapPortsV1={...system,daemons:async()=>(await system.daemons()).filter(row=>row.repo===root)};
 const pass=await reapHelperDaemonsV1({ports,settleMilliseconds:0,confirmMilliseconds:200});
 expect(pass.reaped.map(row=>[row.pid,row.reason])).toEqual([[first,"superseded"]]);
 expect([live(first!),live(second),await fsmonitorRunsV1(root)]).toEqual([false,true,true]);
 rmSync(socket);
 expect(await fsmonitorRunsV1(root)).toBe(false);
 const orphans=await reapHelperDaemonsV1({ports,settleMilliseconds:0,confirmMilliseconds:200});
 expect(orphans.reaped.map(row=>[row.pid,row.reason])).toEqual([[second,"orphan"]]);
 expect(live(second)).toBe(false);
});

darwin("a real git daemon is attributed to the repo of its socket (checked against lsof by path), kept while a client holds the socket, and retired once the client is gone",async()=>{
 const root=repository();
 expect(git(root,"-c","core.fsmonitor=true","fsmonitor--daemon","start").exitCode).toBe(0);
 expect(await fsmonitorRunsV1(root)).toBe(true);
 const socket=`${root}/.git/fsmonitor--daemon.ipc`,holder=spawnSync("lsof",["-t",socket],{encoding:"utf8"}).stdout.trim().split("\n").map(Number),system=systemHelperPortsV1(),stops:string[]=[],pid=holder[0]!;
 const ports:HelperPortsV1={...system,daemons:async()=>(await system.daemons()).filter(row=>row.repo===root),stop:async repo=>{stops.push(repo);return system.stop(repo);}};
 const census=await censusHelperDaemonsV1(ports);
 expect(census.map(row=>[row.pid,row.repo])).toEqual([[pid,root]]);
 expect(census[0]!.bytes).toBeGreaterThan(0);
 await Bun.sleep(300);
 expect((await ports.sample({pid,repo:root})).clients).toBe(0);
 const client=await Bun.connect({unix:socket,socket:{data(){},open(){}}});
 await Bun.sleep(300);
 expect((await ports.sample({pid,repo:root})).clients).toBe(1);
 const records:HelperRetirementV1[]=[],options={maximumBytes:0,windowMilliseconds:400,ports,record:async(row:HelperRetirementV1)=>{records.push(row);}};
 const held=await retireIdleHelperDaemonsV1(options);
 expect([held.retired,held.kept.map(row=>[row.pid,row.keep]),stops]).toEqual([[],[[pid,"client"]],[]]);
 expect(await fsmonitorRunsV1(root)).toBe(true);
 client.end();
 await Bun.sleep(500);
 let freed=await retireIdleHelperDaemonsV1(options);
 for(let attempt=0;attempt<6&&freed.retired.length===0;attempt++){await Bun.sleep(500);freed=await retireIdleHelperDaemonsV1(options);}
 expect(freed.retired.map(row=>[row.pid,row.repo,row.reason])).toEqual([[pid,root,"idle-above-bound"]]);
 expect(records.map(row=>row.pid)).toEqual([pid]);
 expect(stops).toEqual([root]);
 expect(await fsmonitorRunsV1(root)).toBe(false);
});
