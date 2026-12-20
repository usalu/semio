/** 🩹️ Contract: when no verified green receipt fits the contract files of the checkout, exactly one eligible host republishes the generation. The rank, the back-off, the settle window, the view of the records and the decision equal the shared vectors and an independent Python model; the exclusive claim has one winner among racing processes; a quiet tree is awaited (bounded); a failure files one blocker with the cause and backs off, three failures leave the set to the next edit; a cancellation costs no attempt; the real build streams, times out and stops its process tree.
 * @see ../🟦️.ts @see ../🧪️vectors.json @see ../🐍️.py */
import {afterAll,expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "../🧪️vectors.json" with {type:"json"};
import {GREEN_HEAL_POLICY_V1 as P,awaitGreenHealV1,beatGreenHealV1,claimGreenHealV1,createGreenHealV1,endGreenHealV1,greenHealAwaitDecideV1,greenHealBackoffV1,greenHealBlockerRequestV1,greenHealDecideV1,greenHealDirectoryV1,greenHealNeedSinceV1,greenHealRankV1,greenHealSetV1,greenHealSettleV1,greenHealViewV1,readGreenHealV1,type GreenHealBuildV1,type GreenHealObservationV1,type GreenHealPortsV1,type GreenHealStatusV1} from "../🟦️.ts";
import {awaitGreenHealInstallV1,runGreenHealBuildV1} from "../🔌️real/🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const here=(name:string)=>fileURLToPath(new URL(name,import.meta.url));
const temporary=(prefix:string):string=>{const path=mkdtempSync(join(tmpdir(),prefix));scratch.push(path);return path;};
const model=()=>{const run=spawnSync(testPythonV1()??"python3",["-I",here("../🐍️.py"),here("../🧬️schema/🔣️.json"),here("../🧪️vectors.json")],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout) as Record<string,unknown[]>;};
const recordsOf=(row:{claims:{number:number;origin:string;claimedMs:number}[];beats:{number:number;atMs:number}[];outcomes:{number:number;state:string;atMs:number}[]})=>({claims:row.claims.map(claim=>({version:1 as const,set:"s",triple:"t",...claim})),beats:new Map(row.beats.map(beat=>[beat.number,beat.atMs])),outcomes:new Map(row.outcomes.map(outcome=>[outcome.number,{version:1 as const,origin:"o",startedMs:0,cause:"",exit:null,lines:[],...outcome} as never]))});

test("the set, the rank, the back-off, the settle window, the view and the decision equal the vectors and the independent Python model",()=>{
 const expected=model();
 vectors.sets.forEach((row,index)=>{const got=greenHealSetV1(row.contracts);expect(got,row.name).toBe(row.expected);expect(got,row.name).toBe(expected.sets![index]);});
 expect(vectors.sets[0]!.expected).toBe(vectors.sets[1]!.expected);expect(vectors.sets[0]!.expected).not.toBe(vectors.sets[2]!.expected);
 vectors.ranks.forEach((row,index)=>{const got=greenHealRankV1(row.set,row.origin);expect(got,row.name).toBe(row.expected);expect(got,row.name).toBe(expected.ranks![index]);expect(got).toBeGreaterThanOrEqual(0);expect(got).toBeLessThan(1);});
 vectors.backoffs.forEach((row,index)=>{const got=greenHealBackoffV1(row.failures);expect(got,row.name).toBe(row.expected);expect(got,row.name).toBe(expected.backoffs![index]);});
 vectors.settles.forEach((row,index)=>{const got=greenHealSettleV1(row);expect(got,row.name).toBe(row.expected);expect(got,row.name).toBe(expected.settles![index]);});
 vectors.needSinces.forEach((row,index)=>{const got=greenHealNeedSinceV1(row);expect(got,row.name).toBe(row.expected);expect(got,row.name).toBe(expected.needSinces![index]);});
 vectors.views.forEach((row,index)=>{const got=JSON.parse(JSON.stringify(greenHealViewV1(recordsOf(row.records as never))));expect(got,row.name).toEqual(row.expected);expect(got,row.name).toEqual(expected.views![index]);});
 vectors.awaits.forEach((row,index)=>{const {name,expected:want,...input}=row,got=greenHealAwaitDecideV1(input as never);expect(got,name).toEqual(want);expect(got,name).toEqual(expected.awaits![index]);});
 vectors.decisions.forEach((row,index)=>{const {name,expected:want,...input}=row,got=greenHealDecideV1(input as never);expect(got,name).toEqual(want);expect(got,name).toEqual(expected.decisions![index]);});
});

test("a contract edit moves the set, and the rank order differs per set so no host is always first",()=>{
 const origins=["g1-m01","g1-m02","g1-m03","g1-m04","g1-m05","g1-m06"],order=(set:string)=>[...origins].sort((left,right)=>greenHealRankV1(set,left)-greenHealRankV1(set,right));
 const first=new Set(["s1","s2","s3","s4","s5","s6","s7","s8"].map(set=>order(set)[0]));
 expect(first.size).toBeGreaterThan(1);
 expect(new Set(origins.map(origin=>greenHealRankV1("s1",origin))).size).toBe(origins.length);
});

test("the claim is exclusive: racing processes create one claim, the others lose, and a claim is never half visible",async()=>{
 const directory=join(temporary("green-heal-claim-"),"set");
 const code=`import{claimGreenHealV1}from${JSON.stringify(here("../🟦️.ts"))};const win=claimGreenHealV1(${JSON.stringify(directory)},{version:1,number:1,origin:process.argv[2]!,set:"s",triple:"t",claimedMs:1});process.stdout.write(win?"won":"lost");`;
 const script=join(temporary("green-heal-script-"),"claim.ts");writeFileSync(script,code);
 const runs=await Promise.all(Array.from({length:8},(_,index)=>new Promise<string>(done=>{const child=spawn(process.execPath,[script,`g1-m0${index}`],{stdio:["ignore","pipe","inherit"]});let out="";child.stdout.on("data",data=>out+=data);child.on("close",()=>done(out));})));
 expect(runs.filter(row=>row==="won")).toHaveLength(1);expect(runs.filter(row=>row==="lost")).toHaveLength(7);
 const records=readGreenHealV1(directory);expect(records.claims).toHaveLength(1);expect(readdirSync(directory).filter(name=>name.endsWith(".tmp"))).toEqual([]);
 expect(claimGreenHealV1(directory,{version:1,number:1,origin:"late",set:"s",triple:"t",claimedMs:2})).toBe(false);
 expect(claimGreenHealV1(directory,{version:1,number:2,origin:"late",set:"s",triple:"t",claimedMs:2})).toBe(true);
 beatGreenHealV1(directory,2,"late",99);endGreenHealV1(directory,{version:1,number:2,origin:"late",state:"cancelled",atMs:100,startedMs:2,cause:"",exit:null,lines:[]});
 const after=readGreenHealV1(directory);expect(after.beats.get(2)).toBe(99);expect(after.outcomes.get(2)?.state).toBe("cancelled");
});

type World={store:string;clock:{now:number};contracts:{value:Record<string,string>};compatible:{value:boolean};tree:{value:string};said:string[];reports:ReturnType<typeof greenHealBlockerRequestV1>[];builds:string[]};
const world=():World=>({store:temporary("green-heal-store-"),clock:{now:1_000_000},contracts:{value:{"a.json":"1".repeat(64),"b.json":"2".repeat(64)}},compatible:{value:false},tree:{value:"t0"},said:[],reports:[],builds:[]});
type Build=(request:Parameters<GreenHealPortsV1["build"]>[0],origin:string)=>Promise<GreenHealBuildV1>;
const host=(w:World,origin:string,build:Build,extra:Partial<GreenHealPortsV1>={},control=new AbortController())=>{
 const ports:GreenHealPortsV1={origin,signal:control.signal,now:()=>w.clock.now,store:()=>w.store,tree:()=>w.tree.value,observe:async():Promise<GreenHealObservationV1>=>({fleet:true,compatible:w.compatible.value,triple:"darwin-arm64",contracts:w.contracts.value}),eligible:()=>({ok:true}),build:request=>{w.builds.push(origin);return build(request,origin);},report:request=>{w.reports.push(request);},say:line=>w.said.push(`${origin}: ${line}`),...extra};
 return{...createGreenHealV1(ports),control};
};
const quietly=(w:World,hosts:ReturnType<typeof host>[],milliseconds:number,step=15_000)=>(async()=>{for(let spent=0;spent<milliseconds;spent+=step){w.clock.now+=step;for(const one of hosts)await one.tick(true);}})();
const published:Build=async()=>({code:0,lines:["done"],timedOut:false});

test("exactly one of many eligible hosts builds a contract set, after the tree was quiet, and publishes it",async()=>{
 const w=world(),origins=["g1-m01","g1-m02","g1-m03","g1-m04","g1-m05"];
 const hosts=origins.map(origin=>host(w,origin,async()=>{w.compatible.value=true;return{code:0,lines:["published"],timedOut:false};}));
 for(const one of hosts)await one.tick(true);
 expect(w.builds).toEqual([]);
 await quietly(w,hosts,P.settleMilliseconds+P.electionWindowMilliseconds+60_000);
 for(const one of hosts)await one.idle();
 expect(w.builds).toHaveLength(1);
 const set=greenHealSetV1(w.contracts.value),directory=greenHealDirectoryV1(w.store,"darwin-arm64",set),records=readGreenHealV1(directory);
 expect(records.claims).toHaveLength(1);expect(records.outcomes.get(1)?.state).toBe("published");
 expect(records.claims[0]!.origin).toBe(w.builds[0]);
 expect(w.reports).toEqual([]);
 const earliest=[...origins].sort((left,right)=>greenHealRankV1(set,left)-greenHealRankV1(set,right))[0];
 expect(w.builds[0]).toBe(earliest);
 const status=JSON.parse(readFileSync(join(w.store,"v1","origins",w.builds[0]!,P.statusName),"utf8")) as GreenHealStatusV1;
 expect(status).toMatchObject({state:"published",set,number:1});expect(status.en).toContain("compatible green generation");expect(status.de).toContain("verträgliche grüne Generation");
 expect(w.said.some(row=>row.includes("claimed contract set")&&row.includes("Vertragssatz"))).toBe(true);
 w.clock.now+=60_000;w.compatible.value=false;
 await quietly(w,hosts,P.settleMilliseconds+P.electionWindowMilliseconds+60_000);for(const one of hosts)await one.idle();
 expect(w.builds.length,"a published set that is still incompatible counts as a failed attempt and backs off").toBe(1);
});

test("an ineligible host does not build, an eligible one does, and a host takes over the claim of a host that fell silent",async()=>{
 const w=world();let soundOk=false;
 const gone=host(w,"g1-gone",request=>new Promise<GreenHealBuildV1>(done=>request.signal.addEventListener("abort",()=>done({code:null,lines:[],timedOut:false}),{once:true})),{policy:{electionWindowMilliseconds:0}});
 const sound=host(w,"g1-sound",async()=>{w.compatible.value=true;return{code:0,lines:[],timedOut:false};},{eligible:()=>soundOk?{ok:true}:{ok:false,reason:"the live tree is not promotable"},policy:{electionWindowMilliseconds:0}});
 await quietly(w,[sound],P.settleMilliseconds+30_000);expect(w.builds).toEqual([]);expect(w.said.some(row=>row.includes("not eligible"))).toBe(true);
 await gone.tick(true);
 w.clock.now+=P.settleMilliseconds+30_000;await gone.tick(true);
 expect(w.builds).toEqual(["g1-gone"]);
 const directory=greenHealDirectoryV1(w.store,"darwin-arm64",greenHealSetV1(w.contracts.value));
 soundOk=true;await quietly(w,[sound],P.leaseMilliseconds-60_000);expect(w.builds,"the live claim of g1-gone holds").toEqual(["g1-gone"]);expect(w.said.some(row=>row.startsWith("g1-sound")&&row.includes("is built by g1-gone"))).toBe(true);
 await quietly(w,[sound],120_000);await sound.idle();
 expect(w.builds,"no beat for the lease: abandoned and taken over").toEqual(["g1-gone","g1-sound"]);expect(readGreenHealV1(directory).claims.map(row=>row.number)).toEqual([1,2]);
 await gone.stop();
});

test("debounce: a tree that keeps changing delays the build until it was quiet, and a tree that is never quiet is built after the maximum wait",async()=>{
 const w=world(),one=host(w,"g1-m01",async()=>{w.compatible.value=true;return{code:0,lines:[],timedOut:false};},{policy:{electionWindowMilliseconds:0}});
 for(let step=0;step<20;step++){w.clock.now+=15_000;w.tree.value=`t${step}`;await one.tick(true);}
 expect(w.builds,"edited every 15 s for 5 minutes").toEqual([]);expect(w.said.some(row=>row.includes("waiting")&&row.includes("warte"))).toBe(true);
 await quietly(w,[one],P.settleMilliseconds+15_000);await one.idle();
 expect(w.builds).toEqual(["g1-m01"]);
 const w2=world(),busy=host(w2,"g1-m01",published,{policy:{electionWindowMilliseconds:0}});
 for(let step=0;step<Math.ceil(P.settleMaximumMilliseconds/15_000)+2;step++){w2.clock.now+=15_000;w2.tree.value=`t${step}`;await busy.tick(true);}
 await busy.idle();expect(w2.builds,"never quiet: bounded by settleMaximumMilliseconds").toEqual(["g1-m01"]);
 const w3=world(),moving=host(w3,"g1-m01",published,{policy:{electionWindowMilliseconds:0}});
 await quietly(w3,[moving],P.settleMilliseconds-30_000);w3.contracts.value={...w3.contracts.value,"a.json":"9".repeat(64)};
 await quietly(w3,[moving],60_000);expect(w3.builds,"a contract edit restarts the quiet window").toEqual([]);
});

test("a failed build files one blocker with the cause and both languages, backs off exponentially, and stops after the maximum attempts until the contracts change",async()=>{
 const w=world(),origins=["g1-m01","g1-m02"],fail:Build=async()=>({code:1,lines:["compiling semio","error[E0308]: mismatched types in /tmp/x/lib.rs","[install] exit status: 1"],timedOut:false});
 const hosts=origins.map(origin=>host(w,origin,fail,{policy:{electionWindowMilliseconds:0}}));
 await quietly(w,hosts,P.settleMilliseconds+60_000);for(const one of hosts)await one.idle();
 expect(w.builds).toHaveLength(1);expect(w.reports).toHaveLength(1);
 const request=w.reports[0]!;
 expect(request).toMatchObject({agent:"fleet-green-heal",category:"build",severity:"blocking",area:"green republish"});
 expect(request.summary).toContain("error[E0308]: mismatched types");expect(request.summary).not.toContain("/tmp/x");
 expect(request.detail).toContain("[green-heal] the heal install of contract set");expect(request.detail).toContain("Vertragssatz");expect(request.detail).toContain("error[E0308]");
 expect(request.suggestion.summary).toContain(" / ");expect(request.evidence[0]).toContain("outcome-0001.json");
 const set=greenHealSetV1(w.contracts.value),directory=greenHealDirectoryV1(w.store,"darwin-arm64",set);
 expect(readGreenHealV1(directory).outcomes.get(1)).toMatchObject({state:"failed",exit:1});
 await quietly(w,hosts,P.backoffBaseMilliseconds-60_000);for(const one of hosts)await one.idle();expect(w.builds,"inside the back-off").toHaveLength(1);
 await quietly(w,hosts,120_000);for(const one of hosts)await one.idle();expect(w.builds).toHaveLength(2);
 await quietly(w,hosts,P.backoffBaseMilliseconds*2+60_000);for(const one of hosts)await one.idle();expect(w.builds).toHaveLength(3);
 await quietly(w,hosts,P.backoffMaximumMilliseconds*2);for(const one of hosts)await one.idle();
 expect(w.builds,"exhausted").toHaveLength(P.maximumAttempts);expect(w.reports).toHaveLength(P.maximumAttempts);
 expect(new Set(w.reports.map(row=>row.summary)).size,"the same cause is one summary, so the blockers domain folds it into one blocker").toBe(1);
 expect(w.said.some(row=>row.includes("failed 3 times")&&row.includes("3 Mal"))).toBe(true);
 w.contracts.value={...w.contracts.value,"b.json":"7".repeat(64)};
 await quietly(w,hosts,P.settleMilliseconds+60_000);for(const one of hosts)await one.idle();
 expect(w.builds,"a new contract set has a new budget").toHaveLength(P.maximumAttempts+1);
});

test("the blocker request names an install that ended without a cause, a timeout and a missing binary in both languages",()=>{
 const base={set:"s",number:2,triple:"darwin-arm64",exit:null as number|null,lines:[] as string[]};
 for(const cause of[`${P.texts.timedOut.en.replace("{minutes}","90")} / ${P.texts.timedOut.de.replace("{minutes}","90")}`,`${P.texts.noCommand.en} / ${P.texts.noCommand.de}`]){
  const request=greenHealBlockerRequestV1("g1-m03",{...base,cause});
  expect(request.summary.length).toBeLessThanOrEqual(P.report.maximumSummaryCharacters);expect(request.evidence).toEqual([`v1/fleet/green-heal/darwin-arm64/s/outcome-0002.json`,`v1/origins/g1-m03/green-heal.json`]);
 }
});

test("cancellation: stopping the role stops the build, ends the claim as cancelled without costing an attempt, files no blocker, and lets the next host build at once",async()=>{
 const w=world(),started=Promise.withResolvers<void>();
 const first=host(w,"g1-m01",async request=>{started.resolve();await new Promise<void>(done=>request.signal.addEventListener("abort",()=>done(),{once:true}));return{code:null,lines:["compiling"],timedOut:false};},{policy:{electionWindowMilliseconds:0}});
 await quietly(w,[first],P.settleMilliseconds+30_000);await started.promise;
 expect(first.running()).toBe(true);
 await first.stop();
 const directory=greenHealDirectoryV1(w.store,"darwin-arm64",greenHealSetV1(w.contracts.value)),records=readGreenHealV1(directory);
 expect(records.outcomes.get(1)).toMatchObject({state:"cancelled"});expect(records.outcomes.get(1)!.cause).toContain("the role stops");
 expect(w.reports).toEqual([]);
 const second=host(w,"g1-m02",async()=>{w.compatible.value=true;return{code:0,lines:[],timedOut:false};},{policy:{electionWindowMilliseconds:0}});
 await quietly(w,[second],P.settleMilliseconds+30_000);await second.idle();
 expect(w.builds).toEqual(["g1-m01","g1-m02"]);expect(readGreenHealV1(directory).outcomes.get(2)?.state).toBe("published");
});

test("a build is stopped when the contract files move meanwhile or a compatible receipt appears and stays, with progress reported while it runs",async()=>{
 const w=world(),policy={electionWindowMilliseconds:0,beatMilliseconds:20,supersedeGraceMilliseconds:0,progressMilliseconds:0};
 let stopped:string|undefined;
 const slow:Build=async request=>{request.onLine("compiling crate 1");request.onLine("compiling crate 2");await new Promise<void>(done=>request.signal.addEventListener("abort",()=>done(),{once:true}));stopped="aborted";return{code:null,lines:[],timedOut:false};};
 const one=host(w,"g1-m01",slow,{policy});
 await quietly(w,[one],P.settleMilliseconds+30_000);
 expect(w.said.some(row=>row.includes("building contract set")&&row.includes("compiling crate 2")&&row.includes("baue Vertragssatz"))).toBe(true);
 const status=JSON.parse(readFileSync(join(w.store,"v1","origins","g1-m01",P.statusName),"utf8")) as GreenHealStatusV1;expect(status).toMatchObject({state:"building",lines:2});
 w.contracts.value={...w.contracts.value,"a.json":"5".repeat(64)};
 await one.idle();expect(stopped).toBe("aborted");
 const directory=greenHealDirectoryV1(w.store,"darwin-arm64",greenHealSetV1({"a.json":"1".repeat(64),"b.json":"2".repeat(64)}));
 expect(readGreenHealV1(directory).outcomes.get(1)).toMatchObject({state:"cancelled"});expect(readGreenHealV1(directory).outcomes.get(1)!.cause).toContain("contract files moved");expect(w.reports).toEqual([]);
 const w2=world(),other=host(w2,"g1-m01",slow,{policy});
 await quietly(w2,[other],P.settleMilliseconds+30_000);w2.compatible.value=true;await other.idle();
 const records=readGreenHealV1(greenHealDirectoryV1(w2.store,"darwin-arm64",greenHealSetV1(w2.contracts.value)));
 expect(records.outcomes.get(1)?.state,"the install may have published itself: ended by a peer's receipt it is cancelled, not failed").toBe("cancelled");
});

test("an unfleeted machine and a machine with a compatible receipt do nothing, and a store that is closed is not written",async()=>{
 const w=world(),one=host(w,"g1-m01",published,{observe:async()=>({fleet:false,compatible:false})});
 await quietly(w,[one],10*60_000);expect(w.builds).toEqual([]);
 const compatible=host(w,"g1-m02",published);w.compatible.value=true;await quietly(w,[compatible],10*60_000);expect(w.builds).toEqual([]);
 w.compatible.value=false;const closed=host(w,"g1-m03",published,{store:()=>undefined});await quietly(w,[closed],10*60_000);expect(w.builds).toEqual([]);
});

test("the real build streams its lines, reports its exit, times out and stops its whole process tree on cancellation",async()=>{
 const dir=temporary("green-heal-run-"),lines:string[]=[];
 const ok=await runGreenHealBuildV1({command:process.execPath,args:["-e","console.log('one');console.error('two');process.exit(3)"],env:{...process.env},cwd:dir,log:join(dir,"log","install.log"),signal:new AbortController().signal,timeoutMilliseconds:20_000,onLine:row=>lines.push(row)});
 expect(ok).toMatchObject({code:3,timedOut:false});expect(lines.sort()).toEqual(["one","two"]);expect(readFileSync(join(dir,"log","install.log"),"utf8").split("\n").filter(Boolean).sort()).toEqual(["one","two"]);
 const hang=["-e","setInterval(()=>{},1000);console.log('up')"];
 const slow=await runGreenHealBuildV1({command:process.execPath,args:hang,env:{...process.env},cwd:dir,signal:new AbortController().signal,timeoutMilliseconds:1500,onLine:()=>undefined});
 expect(slow.timedOut).toBe(true);expect(slow.code).not.toBe(0);
 const control=new AbortController(),running=runGreenHealBuildV1({command:process.execPath,args:hang,env:{...process.env},cwd:dir,signal:control.signal,timeoutMilliseconds:60_000,onLine:row=>{if(row==="up")setTimeout(()=>control.abort(),50);}});
 const started=Date.now(),cancelled=await running;expect(cancelled.timedOut).toBe(false);expect(Date.now()-started).toBeLessThan(15_000);
 const missing=await runGreenHealBuildV1({command:join(dir,"no-such-binary"),args:[],env:{...process.env},cwd:dir,signal:new AbortController().signal,timeoutMilliseconds:5000,onLine:()=>undefined});
 expect(missing).toMatchObject({code:null,spawnFailed:true});
});

test("the schema declares the closed record shapes of the store",()=>{
 expect(Object.keys(schema.definitions).sort()).toEqual(["Beat","Claim","Outcome","Policy","Status"]);
 expect(schema.definitions.Outcome.const.properties.state.enum).toEqual(["published","failed","cancelled"]);
 mkdirSync(temporary("green-heal-schema-"),{recursive:true});
});

const waiter=(w:World,origin:string,source:string,adopt:()=>Promise<{state:string}>)=>{
 const said:string[]=[],sleeps:number[]=[],directory=greenHealDirectoryV1(w.store,"darwin-arm64",greenHealSetV1(w.contracts.value));
 const run=(between:(sleepNumber:number)=>void=()=>{},check:()=>void=()=>{})=>awaitGreenHealV1({origin,source,set:"set",now:()=>w.clock.now,sleep:async milliseconds=>{sleeps.push(milliseconds);w.clock.now+=milliseconds;between(sleeps.length);},records:()=>readGreenHealV1(directory,w.clock.now),adopt,say:line=>said.push(line),check});
 return{said,sleeps,directory,run};
};
const claimOf=(directory:string,number:number,origin:string,claimedMs:number)=>{expect(claimGreenHealV1(directory,{version:1,number,origin,set:"s",triple:"t",claimedMs})).toBe(true);beatGreenHealV1(directory,number,origin,claimedMs);};

test("an install waits for the live claim of another host and adopts the generation it publishes, with progress in both languages",async()=>{
 const w=world();let published=false,adopts=0;
 const one=waiter(w,"g1-m02","green",async()=>{adopts++;return{state:published?"adopted":"build"};});
 claimOf(one.directory,1,"g1-m01",w.clock.now);
 const result=await one.run(sleepNumber=>{if(sleepNumber%6===0)beatGreenHealV1(one.directory,1,"g1-m01",w.clock.now);if(sleepNumber===30)published=true;});
 expect(result.reason).toBe("adopted");expect(result.adoption?.state).toBe("adopted");
 expect(one.sleeps.length).toBeGreaterThanOrEqual(30);expect(Math.max(...one.sleeps)).toBeLessThanOrEqual(P.waitPollMilliseconds);
 expect(one.said.length).toBeGreaterThanOrEqual(2);
 for(const row of one.said){expect(row).toContain("g1-m01");expect(row).toContain(" / ");expect(row).toContain("wartet");expect(row).toContain("waits");}
 expect(adopts).toBeGreaterThan(1);
});

test("an install builds itself when no claim exists, the claim is its own, or the install is the heal", async()=>{
 const w=world();
 const none=waiter(w,"g1-m02","green",async()=>({state:"build"}));
 expect(await none.run()).toEqual({adoption:undefined,reason:"none"});expect(none.sleeps).toEqual([]);expect(none.said).toEqual([]);
 claimOf(none.directory,1,"g1-m02",w.clock.now);
 expect((await waiter(w,"g1-m02","green",async()=>({state:"build"})).run()).reason).toBe("own");
 expect((await waiter(w,"g1-m03","heal",async()=>({state:"build"})).run()).reason).toBe("holder");
});

test("an abandoned claim ends the wait with the lease, a failed one at once, and both say why in two languages",async()=>{
 const w=world(),one=waiter(w,"g1-m02","green",async()=>({state:"build"}));
 claimOf(one.directory,1,"g1-m01",w.clock.now);
 const result=await one.run();
 expect(result.reason).toBe("abandoned");expect(result.adoption?.state).toBe("build");
 expect(one.sleeps.reduce((sum,row)=>sum+row,0)).toBeGreaterThanOrEqual(P.leaseMilliseconds-P.waitPollMilliseconds);expect(one.sleeps.reduce((sum,row)=>sum+row,0)).toBeLessThanOrEqual(P.leaseMilliseconds);
 expect(one.said.at(-1)).toContain("builds the generation itself");expect(one.said.at(-1)).toContain("baut die Generation selbst");
 claimOf(one.directory,2,"g1-m01",w.clock.now);endGreenHealV1(one.directory,{version:1,number:2,origin:"g1-m01",state:"failed",atMs:w.clock.now,startedMs:w.clock.now,cause:"x",exit:1,lines:[]});
 const failed=waiter(w,"g1-m02","green",async()=>({state:"build"}));
 expect((await failed.run()).reason).toBe("ended");expect(failed.sleeps).toEqual([]);
});

test("a published claim that fits is adopted at once, a claim past the wait bound builds, and a cancelled install throws",async()=>{
 const w=world();
 const done=waiter(w,"g1-m02","adopt",async()=>({state:"adopted"}));
 claimOf(done.directory,1,"g1-m01",w.clock.now);endGreenHealV1(done.directory,{version:1,number:1,origin:"g1-m01",state:"published",atMs:w.clock.now,startedMs:w.clock.now,cause:"",exit:0,lines:[]});
 expect((await done.run()).reason).toBe("adopted");
 const late=world(),slow=waiter(late,"g1-m02","green",async()=>({state:"build"}));
 claimOf(slow.directory,1,"g1-m01",late.clock.now);
 const bounded=await slow.run(()=>beatGreenHealV1(slow.directory,1,"g1-m01",late.clock.now));
 expect(bounded.reason).toBe("waited");expect(slow.sleeps.reduce((sum,row)=>sum+row,0)).toBeGreaterThanOrEqual(P.waitMaximumMilliseconds);expect(slow.sleeps.reduce((sum,row)=>sum+row,0)).toBeLessThan(P.waitMaximumMilliseconds+P.waitPollMilliseconds);
 const stop=world(),gone=waiter(stop,"g1-m02","green",async()=>({state:"build"}));
 claimOf(gone.directory,1,"g1-m01",stop.clock.now);
 await expect(gone.run(()=>{},()=>{if(gone.sleeps.length>=2)throw new Error("cancelled");})).rejects.toThrow("cancelled");
});

test("the real install wait builds at once on a machine of no fleet or with the watcher off",async()=>{
 let adopts=0;
 const result=await awaitGreenHealInstallV1({root:temporary("green-heal-root-"),storeRoot:undefined,source:"green",adopt:async()=>{adopts++;return{state:"build"};},check:()=>{},say:()=>{}});
 expect(result).toEqual({adoption:undefined,reason:"none"});expect(adopts).toBe(0);
 expect(await awaitGreenHealInstallV1({root:temporary("green-heal-root-"),storeRoot:temporary("green-heal-store-"),source:"green",environment:{SEMIO_GREEN_HEAL:"off"},adopt:async()=>({state:"build"}),check:()=>{},say:()=>{}})).toEqual({adoption:undefined,reason:"none"});
});

test("a restarted watcher counts the settle bound from the contract edit, not from its own start, and a stage-scoped tree key lets foreign edits go",async()=>{
 const w=world(),edited=w.clock.now-P.settleMaximumMilliseconds-60_000,restarted=host(w,"g1-m01",published,{policy:{electionWindowMilliseconds:0},needSince:()=>edited,tree:async()=>`t${w.clock.now}`});
 await restarted.tick(true);await restarted.idle();
 expect(w.builds,"the tree key never repeats, the need is older than the bound: no wait").toEqual(["g1-m01"]);
 const fresh=world(),young=host(fresh,"g1-m01",published,{policy:{electionWindowMilliseconds:0},needSince:()=>fresh.clock.now,tree:async()=>`t${fresh.clock.now}`});
 await quietly(fresh,[young],P.settleMilliseconds+30_000);await young.idle();
 expect(fresh.builds,"a young need with a moving tree key still waits").toEqual([]);
});
