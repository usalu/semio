import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {appendFileSync,mkdirSync,mkdtempSync,realpathSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import {breakRetryV1,cargoFingerprintV1,cargoSelectionV1,commandFingerprintV1,planFingerprintV1,runScheduledInvocationV1,FollowerRerunsExhaustedV1,runThroughBreaksV1,machineWideFollowV1,scheduledKeyV1,scheduledSerialLaneV1} from "../../../🧭️invocation/🗓️schedule/🟦️.ts";
import {staleImplementationV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {staleImplementationOfV1} from "../../../🧷️format-stamps/🟨️.mjs";
import {SCHEDULER_POLICY_V1,schedulerTextV1,type SchedulerPolicyV1} from "../../🟦️.ts";
import {createFileSchedulerStoreV1} from "../../💾️store/🟦️.ts";
import {runRepoInvocationV1} from "../../../🧭️invocation/🏃️run/🟦️.ts";
import {runCapacityCommandV1} from "../../../🌡️host-capacity/⌨️command/🟦️.ts";
import {buildCapacityJoinedExitV1,reportBuildCapacityJoinedV1,withBuildCapacityV1} from "../../../🌡️host-capacity/🟦️.ts";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {privateRepositoryWorkspaceV1} from "../../../../🧪️testing/🧫️private-repository/🟦️.ts";

const repository=await privateRepositoryWorkspaceV1(),root=realpathSync(fileURLToPath(new URL("../../../../../../../../../",import.meta.url))),oracle=join(import.meta.dir,"🐍️.py"),fixturePath=join(import.meta.dir,"🔣️.json");
const planOf=(row:(typeof fixture.requests)[number])=>({keys:row.keys as Record<string,string>,scoped:{tasks:fixture.scopes["core:build"].map(id=>({project:id.slice(0,id.lastIndexOf(":")),target:id.slice(id.lastIndexOf(":")+1)}))},generationKey:row.generationKey});
const computed=()=>Object.fromEntries(fixture.requests.map(row=>{const fingerprint=planFingerprintV1(planOf(row));return[row.id,{fingerprint,key:scheduledKeyV1(row.args,fingerprint)}];}));
type OracleV1={keys:Record<string,string>;fingerprints:Record<string,string>;retries:Record<string,string>;lanes:Record<string,string>;follows:Record<string,"reuse"|"rerun">};
/** 🧪️ Reads the printout of the Python oracle into its type: the tables are objects of strings and the follow verdicts are the two words the product returns; anything else fails here, at the loader. */
const readOracleV1=(text:string):OracleV1=>{
 const value:unknown=JSON.parse(text),table=(name:string,allowed?:readonly string[]):Record<string,string>=>{
  const rows=(value as Record<string,unknown>|null)?.[name];
  if(typeof rows!=="object"||rows===null||Array.isArray(rows))throw new TypeError("oracle table "+name+" is missing");
  for(const [key,entry] of Object.entries(rows))if(typeof entry!=="string"||(allowed!==undefined&&!allowed.includes(entry)))throw new TypeError("oracle table "+name+" row "+key+" has the wrong value");
  return rows as Record<string,string>;
 };
 return{keys:table("keys"),fingerprints:table("fingerprints"),retries:table("retries"),lanes:table("lanes"),follows:table("follows",["reuse","rerun"]) as OracleV1["follows"]};
};
const python=()=>{const result=spawnSync(requireTestToolV1("python"),["-I",oracle,fixturePath],{encoding:"utf8"});expect(result.status,result.stderr).toBe(0);return readOracleV1(result.stdout);};

test("the single-flight key and the input fingerprint of every request equal the independent Python oracle",()=>{
 const expected=python(),actual=computed();
 for(const row of fixture.requests){expect(actual[row.id]!.fingerprint,row.id).toBe(expected.fingerprints[row.id]!);expect(actual[row.id]!.key,row.id).toBe(expected.keys[row.id]!);}
});

test("requests of the same build and the same inputs share one key whatever the language, agent, output format or tree revision; any other difference gives another key",()=>{
 const actual=computed(),groupOf=new Map(fixture.groups.flatMap((group,index)=>group.map(id=>[id,index] as const)));
 for(const a of fixture.requests)for(const b of fixture.requests)expect(actual[a.id]!.key===actual[b.id]!.key,a.id+" / "+b.id).toBe(groupOf.get(a.id)===groupOf.get(b.id));
});

test("a failed run is retried only while attempts are left and only when the inputs changed since the failed run, equal to the Python oracle",()=>{
 const expected=python().retries;
 for(const row of fixture.retries){expect<string>(breakRetryV1({breakRetries:row.breakRetries},row),row.id).toBe(row.expected);expect(expected[row.id],row.id).toBe(row.expected);}
});

type Plan={fingerprint:string};
const policy={breakRetries:2,breakDelayMs:20000};
const through=(runs:readonly(()=>Promise<{exit:string;shared:boolean}>)[],plans:readonly string[],extra:{signal?:AbortSignal;sleeps?:number[]}={})=>{
 const lines:string[]=[],sleeps=extra.sleeps??[];let run=0,replan=0;
 const done=runThroughBreaksV1<Plan>({policy,first:{fingerprint:plans[0]!},fingerprintOf:plan=>plan.fingerprint,replan:async()=>({fingerprint:plans[Math.min(++replan,plans.length-1)]!}),run:()=>runs[Math.min(run++,runs.length-1)]!(),language:"en",write:line=>lines.push(line),...extra.signal?{signal:extra.signal}:{},sleep:async milliseconds=>{sleeps.push(milliseconds);}});
 return{done,lines,sleeps,planReads:()=>replan};
};
const ok=async()=>({exit:"ok",shared:false}),broken=async():Promise<{exit:string;shared:boolean}>=>{throw new Error("compile error in a half edited file");};

test("a build that fails while another agent's edit is in flight waits and runs again on the new inputs instead of failing, and says so in both languages",async()=>{
 const t=through([broken,broken,ok],["f1","f2","f3"]),result=await t.done;
 expect(result).toMatchObject({exit:"ok",attempts:2,plan:{fingerprint:"f3"}});
 expect(t.sleeps).toEqual([20000,20000]);
 expect(t.lines).toEqual([schedulerTextV1("en","breakRetry",{seconds:20,attempt:1,max:2}),schedulerTextV1("en","breakRetry",{seconds:20,attempt:2,max:2})]);
 expect(schedulerTextV1("de","breakRetry",{seconds:20,attempt:1,max:2})).toContain("20s");
});

test("a failure with unchanged inputs, exhausted attempts or a cancelled run is not retried and the original error is rethrown",async()=>{
 const same=through([broken],["f1","f1"]);await expect(same.done).rejects.toThrow("half edited file");expect(same.sleeps).toEqual([]);
 const exhausted=through([broken],["f1","f2","f3","f4"]);await expect(exhausted.done).rejects.toThrow("half edited file");expect(exhausted.sleeps).toEqual([20000,20000]);
 const cancelled=through([async()=>({exit:"cancelled",shared:false})],["f1","f2"]);expect(await cancelled.done).toMatchObject({exit:"cancelled",attempts:0});expect(cancelled.sleeps).toEqual([]);
 const controller=new AbortController(),aborted=through([broken],["f1","f2"],{signal:controller.signal});controller.abort();await expect(aborted.done).rejects.toThrow("half edited file");expect(aborted.sleeps).toEqual([]);
 expect({unchanged:same.planReads(),exhausted:exhausted.planReads(),cancelled:cancelled.planReads(),aborted:aborted.planReads()}).toEqual(fixture.retryPlanReads);
});

test("two launchers of one build with different languages and tree revisions run it once, the second sees the progress and the shared result",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"single-flight-")),policyOf:SchedulerPolicyV1={...SCHEDULER_POLICY_V1,pollMs:5,heartbeatTimeoutMs:60000};
 try{
  const store=createFileSchedulerStoreV1(directory,policyOf,{host:()=>({budgetMegabytes:100000})}),environment={HOME:directory,SEMIO_LANGUAGE:"en"} as NodeJS.ProcessEnv,first:string[]=[],second:string[]=[];let runs=0;
  const work=async(context:{progress:(p:{phase:string;done:number;total:number})=>void})=>{runs++;context.progress({phase:"compile",done:1,total:3});await new Promise(resolve=>setTimeout(resolve,300));};
  const a=runScheduledInvocationV1({args:["run","core:build","--language=en"],fingerprint:"f".repeat(64),workspace:"w",environment:{...environment},write:line=>first.push(line),work,store});
  await new Promise(resolve=>setTimeout(resolve,30));
  const b=runScheduledInvocationV1({args:["run","core:build","--language","en","--json"],fingerprint:"f".repeat(64),workspace:"w",environment:{...environment},write:line=>second.push(line),work,store});
  expect(await Promise.all([a,b])).toMatchObject([{exit:"ok",shared:false,ticket:expect.any(String)},{exit:"ok",shared:true,ticket:expect.any(String)}]);
  expect(runs).toBe(1);
  expect(second[0]).toBe(schedulerTextV1("en","joined"));expect(second.join("\n")).toContain(schedulerTextV1("en","watchProgress",{phase:"compile",done:1,total:3}));expect(first).toEqual([]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a joined launcher takes the numeric exit code and the output location the finished run recorded",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"single-flight-code-")),policyOf:SchedulerPolicyV1={...SCHEDULER_POLICY_V1,pollMs:5,heartbeatTimeoutMs:60000};
 try{
  const store=createFileSchedulerStoreV1(directory,policyOf,{host:()=>({budgetMegabytes:100000})}),environment={HOME:directory,SEMIO_LANGUAGE:"en"} as NodeJS.ProcessEnv;
  const ask=(work:()=>Promise<{code:number;output:string}>,extra:readonly string[])=>runScheduledInvocationV1({args:["run","core:build",...extra],fingerprint:"e".repeat(64),workspace:"w",environment:{...environment},write:()=>undefined,work,store});
  const slow=async()=>{await new Promise(resolve=>setTimeout(resolve,200));return{code:2,output:"/tmp/run-out"};};
  const [first,second]=await Promise.all([ask(slow,["--language=en"]),(async()=>{await new Promise(resolve=>setTimeout(resolve,30));return ask(slow,["--language=en","--json"]);})()]);
  expect(first).toMatchObject({shared:false,code:2,output:"/tmp/run-out"});
  expect(second).toMatchObject({shared:true,exit:"ok",code:2,output:"/tmp/run-out"});
  const joined={kind:"joined" as const,exit:second.exit,code:second.code,output:second.output,jobId:second.jobId};
  const lines:string[]=[];
  expect(buildCapacityJoinedExitV1(joined)).toBe(2);
  expect(reportBuildCapacityJoinedV1(joined,line=>lines.push(line))).toBe(2);
  expect(lines.join("\n")).toContain("/tmp/run-out");expect(lines.join("\n")).toContain(schedulerTextV1("de","sharedOutput",{code:2,output:"/tmp/run-out"}));
  const failing=async()=>{await new Promise(resolve=>setTimeout(resolve,200));throw Object.assign(Error("exit 3"),{code:3});};
  const [lost,watcher]=await Promise.allSettled([ask(failing as never,["--language=en","--x"]),(async()=>{await new Promise(resolve=>setTimeout(resolve,30));return ask(failing as never,["--language=en","--x","--json"]);})()]);
  expect(lost.status).toBe("rejected");expect(watcher.status).toBe("fulfilled");
  expect((watcher as PromiseFulfilledResult<{exit:string;code?:number}>).value).toMatchObject({exit:"failed",code:3});
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a joined launcher follows a readmitted leader: it restarts with the current implementation instead of failing with exit 1",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"single-flight-readmit-")),policyOf:SchedulerPolicyV1={...SCHEDULER_POLICY_V1,pollMs:5,heartbeatTimeoutMs:60000};
 try{
  const store=createFileSchedulerStoreV1(directory,policyOf,{host:()=>({budgetMegabytes:100000})}),environment={HOME:directory,SEMIO_LANGUAGE:"en"} as NodeJS.ProcessEnv,lines:string[]=[];
  const ask=(write:(line:string)=>void,extra:readonly string[])=>runScheduledInvocationV1({args:["run","core:build",...extra],fingerprint:"d".repeat(64),workspace:"w",environment:{...environment},write,work:async()=>{await new Promise(resolve=>setTimeout(resolve,200));throw staleImplementationV1("fresh process admission");},store});
  const [leader,follower]=await Promise.allSettled([ask(()=>undefined,["--language=en"]),(async()=>{await new Promise(resolve=>setTimeout(resolve,30));return ask(line=>lines.push(line),["--language=en","--json"]);})()]);
  expect(leader.status).toBe("rejected");expect(staleImplementationOfV1((leader as PromiseRejectedResult).reason)).toBeDefined();
  expect(follower.status).toBe("rejected");expect(staleImplementationOfV1((follower as PromiseRejectedResult).reason)).toBeDefined();
  expect(lines).toContain(schedulerTextV1("en","leaderReadmitted"));
 }finally{rmSync(directory,{recursive:true,force:true});}
});

const wired=(directory:string,keyOf:()=>string,revisionOf:()=>string)=>{
 const graph={version:1,projects:{app:{name:"app",root:"p/app",targets:{build:{execution:{kind:"noop"},dependsOn:[]}}}},dependencies:[]},document=JSON.stringify({graph}),hash=createHash("sha256").update(document).digest("hex"),plans=join(directory,"plans-wired");
 mkdirSync(plans,{recursive:true});writeFileSync(join(plans,hash+".json"),document);
 let planned=0;
 return{planned:()=>planned,ports:{probeConsentV1:async()=>({state:"unprotected" as const,folder:""}),requestPlanV1:async()=>{planned++;return{reply:{revision:revisionOf(),slice:{hash,size:Buffer.byteLength(document)},cacheHits:0},runtime:{directory,tag:"wired"},plan:{tasks:[{id:"app:build",dependsOn:[],stale:true,key:keyOf()}]}};}}};
};

test("two launchers of repo run app:build at different tree revisions and in different languages execute it once; the second one waits for the shared result",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"single-flight-run-")),policyOf:SchedulerPolicyV1={...SCHEDULER_POLICY_V1,pollMs:5,heartbeatTimeoutMs:60000};
 try{
  const store=createFileSchedulerStoreV1(join(directory,"queue"),policyOf,{host:()=>({budgetMegabytes:100000})}),environment=(language:string)=>({HOME:directory,SEMIO_BUILD_TOOL:"nx",SEMIO_LANGUAGE:language} as NodeJS.ProcessEnv);
  let revision=0,executed=0;const first=wired(directory,()=>"a".repeat(64),()=>String(++revision).padStart(64,"0")),lines:string[]=[];
  const execute=async()=>{executed++;await new Promise(resolve=>setTimeout(resolve,300));};
  const a=runRepoInvocationV1({root:repository.root,args:["run","app:build","--language=en"],environment:environment("en"),ports:first.ports,store,write:()=>undefined,execute});
  await new Promise(resolve=>setTimeout(resolve,40));
  const b=runRepoInvocationV1({root:repository.root,args:["run","app:build","--language=de","--agent=other"],environment:environment("de"),ports:first.ports,store,write:line=>lines.push(line),execute});
  await Promise.all([a,b]);
  expect(executed).toBe(1);expect(lines.some(line=>line===schedulerTextV1("de","joined"))).toBe(true);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a build run through repo that fails while its inputs change is planned and run again; with unchanged inputs it fails at once",async()=>{
 await repository.prepare("graph");
 const directory=mkdtempSync(join(tmpdir(),"single-flight-break-")),policyOf:SchedulerPolicyV1={...SCHEDULER_POLICY_V1,pollMs:5,heartbeatTimeoutMs:60000,breakDelayMs:5};
 try{
  const store=createFileSchedulerStoreV1(join(directory,"queue"),policyOf,{host:()=>({budgetMegabytes:100000})}),environment=()=>({HOME:directory,SEMIO_BUILD_TOOL:"nx",SEMIO_LANGUAGE:"en"} as NodeJS.ProcessEnv),lines:string[]=[];
  let key=0,executed=0;const changing=wired(directory,()=>String(++key).repeat(64).slice(0,64),()=>"r".repeat(64));
  await runRepoInvocationV1({root:repository.root,args:["run","app:build","--language=en"],environment:environment(),ports:changing.ports,store,write:line=>lines.push(line),execute:async()=>{if(++executed===1)throw new Error("half edited file");}});
  expect(executed).toBe(2);expect(lines).toContain(schedulerTextV1("en","breakRetry",{seconds:0,attempt:1,max:policyOf.breakRetries}));
  executed=0;const stable=wired(directory,()=>"c".repeat(64),()=>"r".repeat(64));
  await expect(runRepoInvocationV1({root:repository.root,args:["run","app:build","--language=en"],environment:environment(),ports:stable.ports,store,write:()=>undefined,execute:async()=>{executed++;throw new Error("real failure");}})).rejects.toThrow("real failure");
  expect(executed).toBe(1);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

const pythonFingerprint=(directory:string)=>{const result=spawnSync(requireTestToolV1("python"),["-I",oracle,"command",directory],{encoding:"utf8"});expect(result.status,result.stderr).toBe(0);return result.stdout.trim();};

test("the fingerprint of the working directory of a script-started command equals the Python oracle, changes with a file, ignores build output and is never shared when it cannot be proven",async()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"fingerprint-")));
 try{
  mkdirSync(join(directory,"src"));mkdirSync(join(directory,"target-x"));mkdirSync(join(directory,"node_modules"));
  writeFileSync(join(directory,"src","a.rs"),"fn a(){}");writeFileSync(join(directory,"target-x","o"),"1");
  utimesSync(join(directory,"src","a.rs"),new Date(1_700_000_000_000),new Date(1_700_000_000_000));
  const first=await commandFingerprintV1(directory);
  expect(first).toBe(pythonFingerprint(directory));
  writeFileSync(join(directory,"target-x","o"),"22");writeFileSync(join(directory,"node_modules","m"),"1");
  expect(await commandFingerprintV1(directory)).toBe(first);
  utimesSync(join(directory,"src","a.rs"),new Date(1_700_000_001_000),new Date(1_700_000_001_000));
  const edited=await commandFingerprintV1(directory);expect(edited).not.toBe(first);expect(edited).toBe(pythonFingerprint(directory));
  const small={...SCHEDULER_POLICY_V1,fingerprintEntries:1};writeFileSync(join(directory,"src","b.rs"),"fn b(){}");
  expect(await commandFingerprintV1(directory,small)).not.toBe(await commandFingerprintV1(directory,small));
  expect(await commandFingerprintV1(join(directory,"missing"))).not.toBe(await commandFingerprintV1(join(directory,"missing")));
 }finally{rmSync(directory,{recursive:true,force:true});}
});

const sharedGate=(directory:string)=>{
 const host={version:1,atMs:Date.now(),platform:process.platform,cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:null,openFilesMaximum:null,attachedImages:null};
 const policyOf:SchedulerPolicyV1={...SCHEDULER_POLICY_V1,pollMs:5,heartbeatTimeoutMs:60000};
 return{policyOf,store:createFileSchedulerStoreV1(join(directory,"queue"),policyOf,{host:()=>({budgetMegabytes:100000})}),sample:(async()=>({host,swappedOutMegabytes:0})) as never,environment:()=>({HOME:directory,SEMIO_BUILD_TOOL:"nx",SEMIO_LANGUAGE:"en"} as NodeJS.ProcessEnv)};
};

test("two agents scripting the same `repo capacity run` in the same unchanged directory run the command once; a changed directory runs it again; a failing command reports its exit code to both",async()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"single-flight-capacity-"))),work=join(directory,"work"),marker=join(directory,"marker");
 mkdirSync(work);writeFileSync(join(work,"input"),"1");
 try{
  const gate=sharedGate(directory),lines:string[]=[];
  const command=(script:string)=>["run","--memory=100","--",process.execPath,"-e",script];
  const ask=(script:string,language="en")=>runCapacityCommandV1(command(script),{directory:join(directory,"gate"),environment:{...gate.environment(),SEMIO_LANGUAGE:language},write:()=>undefined,sample:gate.sample,store:gate.store,cwd:work});
  const slow=`require("fs").appendFileSync(${JSON.stringify(marker)},"x");setTimeout(()=>{},500)`;
  const [one,two]=await Promise.all([ask(slow),(async()=>{await new Promise(resolve=>setTimeout(resolve,80));return ask(slow,"de");})()]);
  expect([one,two]).toEqual([0,0]);expect(readFileSyncText(marker)).toBe("x");
  appendFileSync(join(work,"input"),"2");utimesSync(join(work,"input"),new Date(1_700_000_005_000),new Date(1_700_000_005_000));
  expect(await ask(slow)).toBe(0);expect(readFileSyncText(marker)).toBe("xx");
  const failing=`setTimeout(()=>process.exit(3),400)`;
  const[bad,joined]=await Promise.all([ask(failing),(async()=>{await new Promise(resolve=>setTimeout(resolve,60));return ask(failing);})()]);
  expect([bad,joined]).toEqual([3,1]);void lines;
 }finally{rmSync(directory,{recursive:true,force:true});}
},30000);

test("two scripted `repo cargo` invocations of the same directory share one run, outside the memory grant; the second one fails with the first one",async()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"single-flight-cargo-"))),work=join(directory,"work");
 mkdirSync(work);
 try{
  const gate=sharedGate(directory);let bodies=0;
  const graph=materialize(work,{});
  const ask=(fail:boolean,cwd:string=work)=>withBuildCapacityV1(["cargo","--store=shared","--","check","--workspace"],gate.environment(),async()=>{bodies++;await new Promise(resolve=>setTimeout(resolve,400));if(fail)throw new Error("compile error");return"done";},{directory:join(directory,"gate"),store:gate.store,cwd,repositoryRoot:work,cargoGraph:graph,strip:()=>["tools"],write:()=>undefined} as never);
  const[first,second]=await Promise.all([ask(false),(async()=>{await new Promise(resolve=>setTimeout(resolve,50));return ask(false,join(work,"crates"));})()]);
  expect([bodies,first]).toEqual([1,"done"]);expect(second).toMatchObject({kind:"joined",exit:"ok"});expect(buildCapacityJoinedExitV1(second as never)).toBe(0);
  bodies=0;
  const[failed,shared]=await Promise.allSettled([ask(true),(async()=>{await new Promise(resolve=>setTimeout(resolve,50));return ask(true);})()]);
  expect(bodies).toBe(1);expect(failed.status).toBe("rejected");expect(shared.status).toBe("fulfilled");const joined=(shared as PromiseFulfilledResult<unknown>).value as never;expect(joined).toMatchObject({kind:"joined",exit:"failed"});expect(buildCapacityJoinedExitV1(joined)).toBe(1);const lines:string[]=[];expect(reportBuildCapacityJoinedV1(joined,line=>lines.push(line))).toBe(1);expect(lines.join("\n")).toContain(schedulerTextV1("en","sharedFailed"));expect(lines.join("\n")).toContain(schedulerTextV1("de","sharedFailed"));
 }finally{rmSync(directory,{recursive:true,force:true});}
},30000);
test("concurrent cargo tests with different declared runtime input values each run",async()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"single-flight-cargo-input-")));
 try{
  const gate=sharedGate(directory),graph=materialize(directory,{}),executed:string[]=[];
  let started!:()=>void;
  const firstStarted=new Promise<void>(resolve=>{started=resolve;});
  const run=(input:string)=>withBuildCapacityV1(
   ["cargo","--store=shared","--","test","--workspace"],
   {...gate.environment(),SEMIO_CARGO_RUNTIME_INPUTS:"TEST_ARTIFACT_PATH",TEST_ARTIFACT_PATH:input},
   async()=>{executed.push(input);started();await new Promise(resolve=>setTimeout(resolve,400));return input;},
   {directory:join(directory,"gate"),store:gate.store,cwd:directory,repositoryRoot:directory,cargoGraph:graph,strip:()=>["tools"],write:()=>undefined} as never);
  const first=run("first");
  const second=Promise.race([firstStarted,first]).then(()=>run("second"));
  expect(await Promise.all([first,second])).toEqual(["first","second"]);
  expect(executed).toEqual(["first","second"]);
 }finally{rmSync(directory,{recursive:true,force:true});}
},30000);

const readFileSyncText=(path:string):string=>require("node:fs").readFileSync(path,"utf8");

type CargoWorld={crates?:Record<string,Record<string,string>>;mounts?:Record<string,Record<string,Record<string,string>>>;root?:Record<string,string>;environment?:Record<string,string>};
const cargoSpec=fixture.cargo;
const materialize=(directory:string,world:CargoWorld)=>{
 const crates=Object.fromEntries(Object.entries(cargoSpec.crates).map(([name,row])=>[name,{...row,files:{...row.files,...world.crates?.[name]}}])),root={...cargoSpec.rootFiles,...world.root};
 for(const[name,text]of Object.entries(root)){mkdirSync(join(directory,name,".."),{recursive:true});writeFileSync(join(directory,name),text);}
 for(const row of Object.values(crates))for(const[name,text]of Object.entries(row.files)){mkdirSync(join(directory,row.dir,name,".."),{recursive:true});writeFileSync(join(directory,row.dir,name),text);}
 const mounts=Object.entries(cargoSpec.crates).flatMap(([name,row])=>Object.entries((row as {mounts?:Record<string,Record<string,string>>}).mounts??{}).map(([path,files])=>[name,path,{...files,...world.mounts?.[name]?.[path]}] as const));
 for(const[,path,files]of mounts)for(const[file,text]of Object.entries(files)){mkdirSync(join(directory,path),{recursive:true});writeFileSync(join(directory,path,file),text);}
 const directories=new Map(Object.entries(crates).map(([name,row])=>[name,row.dir])),byDirectory=new Map(Object.entries(crates).map(([name,row])=>[row.dir,name])),dependencies=new Map(Object.entries(crates).map(([name,row])=>[name,row.deps]));
 return{directories,byDirectory,dependencies,reverse:new Map(),workspaces:new Map(Object.keys(crates).map(name=>[name,"Cargo.toml"])),owners:new Map([...byDirectory,...mounts.map(([name,path])=>[path,name] as const)])} as never;
};
const cargoPython=()=>{const result=spawnSync(requireTestToolV1("python"),["-I",oracle,"cargo",fixturePath],{encoding:"utf8"});expect(result.status,result.stderr).toBe(0);return JSON.parse(result.stdout) as Record<string,Record<string,string>>;};

test("the key of a repo cargo command is its package selection, command line, cargo environment and the content digest of the workspace members it depends on, equal to the Python oracle for every request and world",async()=>{
 const expected=cargoPython(),actual:Record<string,Record<string,string>>={};
 for(const[world,change]of Object.entries(cargoSpec.worlds)){
  const directory=realpathSync(mkdtempSync(join(tmpdir(),"cargo-key-")));
  try{
   const graph=materialize(directory,change as CargoWorld);actual[world]={};
   for(const request of cargoSpec.requests){
    const print=await cargoFingerprintV1(directory,request.cwd,request.args,{...request.environment,...(change as CargoWorld).environment},{graph});
    actual[world]![request.id]=print.startsWith("unresolved:")?"unresolved":print;
    expect(actual[world]![request.id],world+" "+request.id).toBe(expected[world]![request.id]!);
   }
  }finally{rmSync(directory,{recursive:true,force:true});}
 }
 const same=(world:string,id:string)=>actual[world]![id]===actual.base![id];
 expect(same("edit-b","pkg-a")).toBe(false);expect(same("edit-b","pkg-b")).toBe(false);expect(same("edit-b","workspace")).toBe(false);
 expect(same("edit-c","pkg-a")).toBe(true);expect(same("edit-c","pkg-b")).toBe(true);expect(same("edit-c","cwd-c")).toBe(false);expect(same("edit-c","workspace-minus-c")).toBe(true);
 expect(same("edit-mount","pkg-b")).toBe(false);expect(same("edit-mount","pkg-a")).toBe(false);expect(same("edit-mount","cwd-c")).toBe(false);expect(same("edit-lock","pkg-b")).toBe(false);expect(same("edit-flags","pkg-a")).toBe(false);
 expect(actual.base!["pkg-a"]).not.toBe(actual.base!["pkg-a-release"]);expect(actual.base!["pkg-a"]).not.toBe(actual.base!["pkg-a-lang"]);
 expect(actual["runtime-input-a"]!["pkg-a"]).toBe(actual["runtime-input-same"]!["pkg-a"]);
 expect(actual["runtime-input-a"]!["pkg-a"]).not.toBe(actual["runtime-input-b"]!["pkg-a"]);
 expect(actual["runtime-input-missing"]!["pkg-a"]).toBe("unresolved");
 expect(actual["runtime-input-invalid"]!["pkg-a"]).toBe("unresolved");
 expect(actual.base!.unknown).toBe("unresolved");expect(actual.base!["no-command"]).toBe("unresolved");
});

test("the Cargo fingerprint worker measures current source and respects cancellation",async()=>{
 const {cargoFingerprintInWorkerV1}=await import("../../../🧭️invocation/🗓️schedule/🦀️fingerprint/🟦️.ts");
 const artifactDirectory=process.env.SEMIO_TEST_ARTIFACT_DIR;
 if(!artifactDirectory)throw Error("Ticket test artifact directory required");
 const directory=mkdtempSync(join(artifactDirectory,"cargo-fingerprint-worker-"));
 try{
  const crate=join(directory,"crates","example"),source=join(crate,"src","lib.rs"),args=["cargo","--","test","-p","example","--lib"];
  mkdirSync(join(crate,"src"),{recursive:true});
  writeFileSync(join(directory,"Cargo.toml"),'[workspace]\nmembers=["crates/example"]\n');
  writeFileSync(join(crate,"Cargo.toml"),'[package]\nname="example"\nversion="0.1.0"\n');
  writeFileSync(source,"pub fn example() {}");
  const original=await cargoFingerprintInWorkerV1(directory,directory,args,{});
  expect(original).toMatch(/^[a-f0-9]{64}$/u);
  expect(original).toBe(await cargoFingerprintV1(directory,directory,args,{}));
  writeFileSync(source,"pub fn example() -> bool { true }");
  const changed=await cargoFingerprintInWorkerV1(directory,directory,args,{});
  expect(changed).not.toBe(original);
  expect(changed).toBe(await cargoFingerprintV1(directory,directory,args,{}));
  const stop=new AbortController(),pending=cargoFingerprintInWorkerV1(directory,directory,args,{},stop.signal);
  stop.abort(Error("fingerprint cancelled"));
  await expect(pending).rejects.toThrow("fingerprint cancelled");
 }finally{rmSync(directory,{recursive:true,force:true});}
});
test("the package selection of a cargo command line reads -p, --package, --workspace, --all and --exclude in every spelling",()=>{
 expect(cargoSelectionV1(["check","-p","a","-pb","--package","c","--package=d","--lib"])).toEqual({packages:["a","b","c","d"],workspace:false,excluded:[]});
 expect(cargoSelectionV1(["test","--workspace","--exclude","x","--exclude=y"])).toEqual({packages:[],workspace:true,excluded:["x","y"]});
 expect(cargoSelectionV1(["build","--all"]).workspace).toBe(true);
 expect(cargoSelectionV1(["check"])).toEqual({packages:[],workspace:false,excluded:[]});
});

test("a waiter reuses the machine-wide run only when the inputs it installed equal the current ones, else exactly one waiter runs again and the others join it",async()=>{
 const expected=python() as unknown as {follows:Record<string,string>};
 for(const row of fixture.follows)expect(machineWideFollowV1(row.installed??undefined,row.current),row.id).toBe(expected.follows[row.id]!);
 const directory=mkdtempSync(join(tmpdir(),"single-flight-wide-")),policyOf:SchedulerPolicyV1={...SCHEDULER_POLICY_V1,pollMs:5,heartbeatTimeoutMs:60000};
 try{
  const store=createFileSchedulerStoreV1(directory,policyOf,{host:()=>({budgetMegabytes:100000})}),environment={HOME:directory,SEMIO_LANGUAGE:"en"} as NodeJS.ProcessEnv;
  const digests:string[]=[];let inputs="d1";
  const ask=(extra:string)=>runScheduledInvocationV1({args:["run","repo-mcp:install",extra],fingerprint:()=>inputs,workspace:"w",environment:{...environment},write:()=>undefined,work:async()=>{digests.push(inputs);await new Promise(resolve=>setTimeout(resolve,200));},store});
  const holder=ask("--language=en"),waiters=(async()=>{await new Promise(resolve=>setTimeout(resolve,40));const one=ask("--language=de"),two=ask("--language=en");await new Promise(resolve=>setTimeout(resolve,40));inputs="d2";return Promise.all([one,two]);})();
  const results=[await holder,...await waiters];
  expect(digests).toEqual(["d1","d2"]);
  expect(results.filter(row=>!row.shared)).toHaveLength(2);
  expect(results.every(row=>row.exit==="ok")).toBe(true);
  const reused=await ask("--language=en");expect(reused.shared).toBe(false);expect(digests).toEqual(["d1","d2","d2"]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a machine-wide follower whose inputs changed after every run it waited for fails with a typed refusal after the declared maximum instead of re-running forever",async()=>{
 expect(SCHEDULER_POLICY_V1.maximumFollowerReruns).toBeGreaterThanOrEqual(0);
 const directory=mkdtempSync(join(tmpdir(),"single-flight-wide-bound-")),policyOf:SchedulerPolicyV1={...SCHEDULER_POLICY_V1,pollMs:5,heartbeatTimeoutMs:60000,maximumFollowerReruns:0};
 try{
  const store=createFileSchedulerStoreV1(directory,policyOf,{host:()=>({budgetMegabytes:100000})}),environment={HOME:directory,SEMIO_LANGUAGE:"en"} as NodeJS.ProcessEnv;
  let inputs="d1";const ran:string[]=[];
  const ask=(extra:string)=>runScheduledInvocationV1({args:["run","repo-mcp:install",extra],fingerprint:()=>inputs,workspace:"w",environment:{...environment},write:()=>undefined,work:async()=>{ran.push(inputs);await new Promise(resolve=>setTimeout(resolve,200));},store});
  const holder=ask("--language=en"),follower=(async()=>{await new Promise(resolve=>setTimeout(resolve,40));const waiting=ask("--language=de");await new Promise(resolve=>setTimeout(resolve,40));inputs="d2";return waiting;})();
  await holder;
  const refusal=await follower.then(()=>undefined,error=>error);
  expect(refusal).toBeInstanceOf(FollowerRerunsExhaustedV1);
  expect((refusal as FollowerRerunsExhaustedV1).code).toBe("follower-reruns-exhausted");
  expect((refusal as Error).message).toContain(schedulerTextV1("en","followerRerunsExhausted",{max:0}));expect((refusal as Error).message).toContain(schedulerTextV1("de","followerRerunsExhausted",{max:0}));
  expect(ran).toEqual(["d1"]);
  inputs="d2";const solo=await ask("--language=en");expect(solo.shared).toBe(false);
  const calm=ask("--language=en"),joiner=(async()=>{await new Promise(resolve=>setTimeout(resolve,40));return ask("--language=de");})();
  await calm;expect((await joiner).shared).toBe(true);expect(ran).toEqual(["d1","d2","d2"]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the serial lane of a request equals the independent Python oracle and names its run identity: the same for every presentation, plan fingerprint and machine-wide spelling, another for any other command line",()=>{
 const expected=python(),groupOf=new Map(fixture.laneGroups.flatMap((group,index)=>group.map(id=>[id,index] as const)));
 for(const row of fixture.requests)expect(scheduledSerialLaneV1(row.args),row.id).toBe(expected.lanes[row.id]!);
 for(const a of fixture.requests)for(const b of fixture.requests)expect(scheduledSerialLaneV1(a.args)===scheduledSerialLaneV1(b.args),a.id+" / "+b.id).toBe(groupOf.get(a.id)===groupOf.get(b.id));
});

test("simultaneous runs of one trivial target execute once per distinct input snapshot: an identical request joins the in-flight run, a request with changed inputs queues behind it and runs afterwards, never overlapping",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"single-flight-serial-")),policyOf:SchedulerPolicyV1={...SCHEDULER_POLICY_V1,pollMs:5,heartbeatTimeoutMs:60000};
 try{
  const store=createFileSchedulerStoreV1(directory,policyOf,{host:()=>({budgetMegabytes:100000})}),environment={HOME:directory,SEMIO_LANGUAGE:"en"} as NodeJS.ProcessEnv,ran:string[]=[];let active=0,overlap=0;
  const ask=(fingerprint:string,extra:string[]=[],signal?:AbortSignal)=>runScheduledInvocationV1({args:["run","core:build",...extra],fingerprint,workspace:"w",environment:{...environment},write:()=>undefined,work:async()=>{ran.push(fingerprint);overlap=Math.max(overlap,++active);await new Promise(resolve=>setTimeout(resolve,150));active--;},store,...signal?{signal}:{}});
  const first=ask("1".repeat(64));await new Promise(resolve=>setTimeout(resolve,40));
  const joiner=ask("1".repeat(64),["--language=de"]),edited=ask("2".repeat(64)),editedJoiner=ask("2".repeat(64),["--json"]);
  const results=await Promise.all([first,joiner,edited,editedJoiner]);
  expect(ran).toEqual(["1".repeat(64),"2".repeat(64)]);expect(overlap).toBe(1);
  expect(results.map(row=>row.exit)).toEqual(["ok","ok","ok","ok"]);expect(results.map(row=>row.shared)).toEqual([false,true,false,true]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("cancelling a joiner leaves the shared run to its other participants; cancelling the last participant stops it",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"single-flight-cancel-")),policyOf:SchedulerPolicyV1={...SCHEDULER_POLICY_V1,pollMs:5,heartbeatTimeoutMs:60000};
 try{
  const store=createFileSchedulerStoreV1(directory,policyOf,{host:()=>({budgetMegabytes:100000})}),environment={HOME:directory,SEMIO_LANGUAGE:"en"} as NodeJS.ProcessEnv;let completed=0;
  const ask=(signal?:AbortSignal)=>runScheduledInvocationV1({args:["run","core:build"],fingerprint:"3".repeat(64),workspace:"w",environment:{...environment},write:()=>undefined,work:async()=>{await new Promise(resolve=>setTimeout(resolve,300));completed++;},store,...signal?{signal}:{}});
  const controller=new AbortController(),runner=ask();await new Promise(resolve=>setTimeout(resolve,40));
  const joiner=ask(controller.signal);await new Promise(resolve=>setTimeout(resolve,40));controller.abort();
  const [shared,left]=await Promise.all([runner,joiner]);
  expect(shared.exit).toBe("ok");expect(left.exit).toBe("cancelled");expect(completed).toBe(1);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
