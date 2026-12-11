import {afterAll,beforeAll,expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import quotaLaunch from "./🧾️quota-launch.json" with {type:"json"};
import dispatch from "./📨️dispatch.json" with {type:"json"};
import graphAdmission from "./🧾️graph-admission.json" with {type:"json"};
import type {RepoExecutableV1} from "../../../📥️caller/🚪️command/🟦️.ts";
import {existsSync,mkdtempSync,readFileSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {cacheLedgerV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {GRAPH_COLLECTOR_INTERVAL_MS_V1,PRODUCTS_COLLECTOR_INTERVAL_MS_V1,backgroundCacheCollectorCommandV1,backgroundGraphCollectorInvocationV1,tryAcquireGraphCollectorAdmissionV1,graphCollectorDecisionV1,graphCollectorEnvironmentV1,launchGraphCollectorIfPressedV1,launchGraphOptionalCollectorV1,launchProductsCollectorIfPressedV1,launchProductsCollectorV1,type GraphCollectorPortsV1} from "../../🚀️launch/🟦️.ts";
import {reclaimGraphOptionalV1,type GraphReclaimPortsV1} from "../../🚰️reclaim/🟦️.ts";

const GIB=1024**3,ledger=cacheLedgerV1(),reclaim=ledger.areas.find(area=>area.id==="graph-inference")!.reclaim!;
let workspace="";
beforeAll(()=>{workspace=mkdtempSync(join(tmpdir(),"cgl-"));});
afterAll(()=>{rmSync(workspace,{recursive:true,force:true});});

test("the decision is enough above the soft threshold and one launch per interval below it, however low the free space",()=>{
 const base={softBytes:reclaim.softAvailableBytes,nowMs:10_000_000,lastLaunchMs:null,minimumIntervalMs:GRAPH_COLLECTOR_INTERVAL_MS_V1};
 expect(graphCollectorDecisionV1({...base,availableBytes:reclaim.softAvailableBytes})).toBe("enough");
 expect(graphCollectorDecisionV1({...base,availableBytes:reclaim.softAvailableBytes*4})).toBe("enough");
 expect(graphCollectorDecisionV1({...base,availableBytes:GIB-1})).toBe("launch");
 expect(graphCollectorDecisionV1({...base,availableBytes:0})).toBe("launch");
 expect(graphCollectorDecisionV1({...base,availableBytes:0,lastLaunchMs:base.nowMs-1000})).toBe("throttled");
 expect(graphCollectorDecisionV1({...base,availableBytes:GIB})).toBe("launch");
 expect(graphCollectorDecisionV1({...base,availableBytes:reclaim.softAvailableBytes-1})).toBe("launch");
 expect(graphCollectorDecisionV1({...base,availableBytes:GIB*1.5,lastLaunchMs:base.nowMs-1000})).toBe("throttled");
 expect(graphCollectorDecisionV1({...base,availableBytes:GIB*1.5,lastLaunchMs:base.nowMs-GRAPH_COLLECTOR_INTERVAL_MS_V1})).toBe("launch");
});

test("the soft threshold lies between the hard floor and the target, and the target fits the headroom schema",()=>{
 expect(reclaim.softAvailableBytes).toBeGreaterThan(GIB);
 expect(reclaim.targetAvailableBytes).toBeGreaterThan(reclaim.softAvailableBytes);
 expect(reclaim.targetAvailableBytes).toBeLessThanOrEqual(2684354560);
});

test("the detached collector starts with a clean environment, never inherits the writer's invocation envelope",()=>{
 const env=graphCollectorEnvironmentV1({PATH:"/bin",HOME:"/h",LANG:"de_DE.UTF-8",LANGUAGE:"de:en",SEMIO_SCRIPT_PROCESS_INVOCATION:"{}",SEMIO_SCRIPT_POLICY:"{}",SEMIO_BUILD_GRAPH_PATH:"/g",SEMIO_BUILD_INVOCATION_PID:"9",SECRET_TOKEN:"x"});
 expect(env).toEqual({SEMIO_CACHE_BACKGROUND:"1",PATH:"/bin",HOME:"/h",LANG:"de_DE.UTF-8",LANGUAGE:"de:en"});
});

type Started=Array<{command:string;args:readonly string[];cwd:string;env:Readonly<Record<string,string>>;log:string}>;
function ports(state:{now:number;stamp:number|null;started:Started;fail?:boolean;statuses?:string[];reports?:string[];failStatus?:boolean}):Partial<GraphCollectorPortsV1>{
 return{now:()=>state.now,readStamp:async()=>state.stamp,writeStamp:async()=>{if(state.fail)throw Error("disk full");state.stamp=state.now;},start:(command,args,options)=>{if(state.fail)throw Error("no process");state.started.push({command,args:[...args],...options});},writeStatus:async(_path,text)=>{if(state.failStatus)throw Error("status volume gone");state.statuses?.push(text);},report:line=>{state.reports?.push(line);},environment:{PATH:"/bin",SEMIO_SCRIPT_PROCESS_INVOCATION:"{}"},command:["/repo"]};
}

test("a writer below the soft threshold launches the collector once per interval, a writer above it launches nothing, and a failing launch never fails the writer",async()=>{
 const state={now:50_000_000,stamp:null as number|null,started:[] as Started};
 expect(await launchGraphOptionalCollectorV1(workspace,3*GIB,ports(state),ledger)).toBe("enough");
 expect(state.started).toEqual([]);
 expect(await launchGraphOptionalCollectorV1(workspace,1.5*GIB,ports(state),ledger)).toBe("launch");
 expect(state.started).toEqual([{command:"/repo",args:["cache","gc","--area=graph-inference"],cwd:workspace,env:{SEMIO_CACHE_BACKGROUND:"1",PATH:"/bin",SEMIO_WORKSPACE_ROOT:workspace,REPO_ROOT:workspace},log:join(workspace,".🧬semio","🦑️repo","⚡️cache","build","graph-collector.log")}]);
 expect(state.stamp).toBe(state.now);
 expect(await launchGraphOptionalCollectorV1(workspace,1.5*GIB,ports(state),ledger)).toBe("throttled");
 state.now+=GRAPH_COLLECTOR_INTERVAL_MS_V1;
 expect(await launchGraphOptionalCollectorV1(workspace,1.5*GIB,ports(state),ledger)).toBe("launch");
 expect(state.started.length).toBe(2);
 const broken={now:1,stamp:null as number|null,started:[] as Started,fail:true,statuses:[] as string[],reports:[] as string[]};
 expect(await launchGraphOptionalCollectorV1(workspace,1.5*GIB,ports(broken),ledger)).toBe("failed");
 expect(JSON.parse(broken.statuses[0]!)).toEqual({version:1,atMs:1,state:"failed",message:"disk full"});
 expect(broken.reports).toEqual(["The graph cache collector could not be started: disk full\nDer Graph-Cache-Sammler konnte nicht gestartet werden: disk full"]);
 const blind={now:1,stamp:null as number|null,started:[] as Started,fail:true,failStatus:true,statuses:[] as string[],reports:[] as string[]};
 expect(await launchGraphOptionalCollectorV1(workspace,1.5*GIB,ports(blind),ledger)).toBe("failed");
 expect(blind.reports[0]).toBe("status: status volume gone");expect(blind.reports.length).toBe(2);
 const withoutArea={...ledger,areas:ledger.areas.filter(area=>area.id!=="graph-inference")};
 expect(await launchGraphOptionalCollectorV1(workspace,GIB,ports(state),withoutArea)).toBe("enough");
});

test("retained graph quota triggers the existing collector with physical space to spare",async()=>{
 using db=new Database(":memory:");
 const choose=db.query(`select case when $used<=$target then 'enough'
   when $age is not null and $age<$interval then 'throttled' else 'launch' end as decision`);
 for(const row of quotaLaunch){
  const now=50_000_000,state={now,stamp:row.lastLaunchAgeMs===null?null:now-row.lastLaunchAgeMs,started:[] as Started};
  const reference=choose.get({$used:row.used,$target:row.target,$age:row.lastLaunchAgeMs,$interval:GRAPH_COLLECTOR_INTERVAL_MS_V1});
  expect(reference).toEqual({decision:row.expected});
  const result=await launchGraphOptionalCollectorV1(workspace,reclaim.softAvailableBytes+1,ports(state),ledger,{usedBytes:row.used,targetBytes:row.target});
  expect<string>(result).toBe(row.expected);
  expect(state.started.length).toBe(Number(row.expected==="launch"));
 }
});

test("the products collector reads the soft threshold of the Bazel workspaces area, launches the Bazel session collector once per interval with its own stamp, log and status, and reports a failed start in both languages",async()=>{
 const products=ledger.areas.find(area=>area.id==="bazel-workspaces")!.reclaim!,state={now:70_000_000,stamp:null as number|null,started:[] as Started};
 expect(products.softAvailableBytes).toBe(3*GIB);expect(products.targetAvailableBytes).toBeGreaterThan(products.softAvailableBytes);
 expect(await launchProductsCollectorV1(workspace,products.softAvailableBytes,ports(state),ledger)).toBe("enough");expect(state.started).toEqual([]);
 expect(await launchProductsCollectorV1(workspace,products.softAvailableBytes-1,ports(state),ledger)).toBe("launch");
 expect(state.started).toEqual([{command:"/repo",args:["cache","gc","--area=bazel-workspaces,bazel-outputs"],cwd:workspace,env:{SEMIO_CACHE_BACKGROUND:"1",PATH:"/bin",SEMIO_WORKSPACE_ROOT:workspace,REPO_ROOT:workspace},log:join(workspace,".🧬semio","🦑️repo","⚡️cache","build","products-collector.log")}]);
 expect(await launchProductsCollectorV1(workspace,0,ports(state),ledger)).toBe("throttled");
 state.now+=GRAPH_COLLECTOR_INTERVAL_MS_V1;expect(await launchProductsCollectorV1(workspace,0,ports(state),ledger)).toBe("throttled");state.now+=PRODUCTS_COLLECTOR_INTERVAL_MS_V1;expect(await launchProductsCollectorV1(workspace,0,ports(state),ledger)).toBe("launch");expect(state.started.length).toBe(2);
 const broken={now:1,stamp:null as number|null,started:[] as Started,fail:true,statuses:[] as string[],reports:[] as string[]};
 expect(await launchProductsCollectorV1(workspace,0,ports(broken),ledger)).toBe("failed");
 expect(JSON.parse(broken.statuses[0]!)).toEqual({version:1,atMs:1,state:"failed",message:"disk full"});
 expect(broken.reports).toEqual(["The products cache collector could not be started: disk full\nDer Produkt-Cache-Sammler konnte nicht gestartet werden: disk full"]);
 expect(await launchProductsCollectorV1(workspace,0,ports(state),{...ledger,areas:ledger.areas.filter(area=>area.id!=="bazel-workspaces")})).toBe("enough");
 expect(await launchProductsCollectorIfPressedV1(workspace,ports(state),()=>undefined)).toBe("unmounted");
 expect(await launchProductsCollectorIfPressedV1(workspace,ports(state),()=>{throw Error("no image");})).toBe("unmounted");
 const before=state.started.length;state.now+=PRODUCTS_COLLECTOR_INTERVAL_MS_V1*2;expect(await launchProductsCollectorIfPressedV1(workspace,ports(state),()=>GIB)).toBe("launch");expect(state.started.length).toBe(before+1);
});

test("the stamp lives in the declared build area and is a real file after a real launch decision",async()=>{
 let started=0;
 const decision=await launchGraphOptionalCollectorV1(workspace,1.5*GIB,{start:()=>{started++;},command:["/repo"],environment:{}},ledger);
 expect(decision).toBe("launch");
 expect(started).toBe(1);
 const stamp=join(workspace,".🧬semio","🦑️repo","⚡️cache","build","graph-collector.stamp");
 expect(existsSync(stamp)).toBe(true);
 expect(Date.now()-statSync(stamp).mtimeMs).toBeLessThan(60000);
 expect(await launchGraphOptionalCollectorV1(workspace,1.5*GIB,{start:()=>{started++;},command:["/repo"],environment:{}},ledger)).toBe("throttled");
 expect(started).toBe(1);
});

test("the real detached start writes the collector's output to the declared log and records a program that cannot start there",async()=>{
 const script=join(workspace,"collector.js"),build=join(workspace,".🧬semio","🦑️repo","⚡️cache","build","graph-collector.log"),wait=async(text:string)=>{for(let tries=0;tries<100&&!(existsSync(build)&&readFileSync(build,"utf8").includes(text));tries++)await new Promise(resolve=>setTimeout(resolve,100));return readFileSync(build,"utf8");};
 writeFileSync(script,'console.log("collected "+JSON.stringify({args:process.argv.slice(2),root:process.env.SEMIO_WORKSPACE_ROOT,repoRoot:process.env.REPO_ROOT}));');
 const ports={now:()=>1,readStamp:async()=>null,writeStamp:async()=>{},environment:{PATH:process.env.PATH,SEMIO_WORKSPACE_ROOT:"/other",REPO_ROOT:"/parent"},report:()=>{},writeStatus:async()=>{}};
 expect(await launchGraphOptionalCollectorV1(workspace,1.2*GIB,{...ports,command:[process.execPath,script]},ledger)).toBe("launch");
 expect(await wait("collected")).toContain("collected "+JSON.stringify({args:["cache","gc","--area=graph-inference"],root:workspace,repoRoot:workspace}));
 expect(await launchGraphOptionalCollectorV1(workspace,1.2*GIB,{...ports,command:[join(workspace,"no-such-program")]},ledger)).toBe("launch");
 expect(await wait("launch failed")).toContain("launch failed: ");
});

function fake(free:number[],log:string[],options:{lease?:boolean;failOptional?:boolean}={}):GraphReclaimPortsV1{
 let index=0;
 return{
  exclusive:async resource=>{log.push("lease:"+resource);return options.lease===false?undefined:{release:()=>{log.push("release");}};},
  open:async()=>{log.push("open");return{close:async()=>{log.push("close");}};},
  free:async()=>{log.push("free");return free[Math.min(index++,free.length-1)]!;},
  selected:async(_image,request)=>{log.push("selected:"+request.minimumAvailableBytes+":"+request.wait);},
  optional:async(_image,request)=>{log.push("optional:"+request.minimumAvailableBytes);if(options.failOptional)throw Error("scope busy");}
 };
}

test("the reclaim takes a single-flight lease, uses only the two shared scoped recoveries, stops as soon as the target is met and always lets go",async()=>{
 const target=reclaim.targetAvailableBytes,log:string[]=[];
 const done=await reclaimGraphOptionalV1("/w",ledger,false,"en",fake([GIB,GIB,target+GIB],log));
 expect(log).toEqual(["open","lease:repository-graph-optional-collector:/w","free","selected:"+target+":false","free","optional:"+target,"free","release","close"]);
 expect(done).toBe("Reclaimed 2.00 GiB of optional graph caches; 3.00 GiB free, target 2.00 GiB");
 const sparing:string[]=[];
 await reclaimGraphOptionalV1("/w",ledger,false,"de",fake([GIB,target],sparing));
 expect(sparing).toEqual(["open","lease:repository-graph-optional-collector:/w","free","selected:"+target+":false","free","release","close"]);
 expect(sparing.some(line=>line.startsWith("optional:"))).toBe(false);
 const rich:string[]=[];
 expect(await reclaimGraphOptionalV1("/w",ledger,false,"en",fake([target+1],rich))).toBe("The graph image has 2.00 GiB free, at least the target of 2.00 GiB; nothing to reclaim");
 expect(rich.some(line=>line.startsWith("selected:")||line.startsWith("optional:"))).toBe(false);
 const planned:string[]=[];
 expect(await reclaimGraphOptionalV1("/w",ledger,true,"de",fake([GIB],planned))).toBe("Das Graph-Image hat 1.00 GiB frei bei einem Ziel von 2.00 GiB; würde optionale Caches zurückgewinnen");
 expect(planned.some(line=>line.startsWith("selected:")||line.startsWith("optional:"))).toBe(false);
 const unavailable:string[]=[];
 await expect(reclaimGraphOptionalV1("/w",ledger,false,"en",{...fake([GIB],unavailable),open:async()=>{unavailable.push("open");throw Error("image unavailable");}})).rejects.toThrow("image unavailable");
 expect(unavailable).toEqual(["open"]);
 const taken:string[]=[];
 expect(await reclaimGraphOptionalV1("/w",ledger,false,"en",fake([GIB],taken,{lease:false}))).toBe("Another graph cache collector is running");
 expect(taken).toEqual(["open","lease:repository-graph-optional-collector:/w","close"]);
 const broken:string[]=[];
 await expect(reclaimGraphOptionalV1("/w",ledger,false,"en",fake([GIB],broken,{failOptional:true}))).rejects.toThrow("scope busy");
 expect(broken.slice(-2)).toEqual(["release","close"]);
 expect(await reclaimGraphOptionalV1("/w",{...ledger,areas:ledger.areas.filter(area=>area.id!=="graph-inference")},false,"en",fake([GIB],[]))).toBe("No reclaim threshold is declared for the graph image");
});

test("physical pressure reclaims idle graph scopes before the queued closure scan",async()=>{
 const target=reclaim.targetAvailableBytes;
 for(const free of [[GIB,target],[GIB,GIB,target]]){
  const log:string[]=[],ports=fake(free,log);
  const answer=await reclaimGraphOptionalV1("/w",ledger,false,"en",{...ports,closures:async()=>{throw Error("closure writer still active");}});
  expect(log).toEqual(["open","lease:repository-graph-optional-collector:/w","free","selected:"+target+":false","free",...(free.length===3?["optional:"+target,"free"]:[]),"release","close"]);
  expect(answer).toBe("Reclaimed 1.00 GiB of optional graph caches; 2.00 GiB free, target 2.00 GiB");
 }
});

test("pressure remaining after scoped relief reaches graph-owned inventory retirement",async()=>{
 const target=reclaim.targetAvailableBytes,log:string[]=[],ports=fake([GIB,GIB,GIB,target],log);
 const answer=await reclaimGraphOptionalV1("/w",ledger,false,"en",{...ports,closures:async(_image,dryRun)=>{
  expect(dryRun).toBe(false);log.push("closure inventory retirement");
  return{candidates:1,removed:1,bytes:GIB,busy:0,unvouched:0,cancelled:false};
 }});
 expect(log).toEqual(["open","lease:repository-graph-optional-collector:/w","free","selected:"+target+":false","free","optional:"+target,"free","closure inventory retirement","free","release","close"]);
 expect(answer).toContain("Reclaimed 1.00 GiB");
});

test("every graph loader below the soft threshold launches the collector once per interval, and the decision agrees with an independent Python model",async()=>{
 const grid=[0,GIB/2,GIB-1,GIB,1.5*GIB,reclaim.softAvailableBytes-1,reclaim.softAvailableBytes,4*GIB],ages=[null,1000,GRAPH_COLLECTOR_INTERVAL_MS_V1-1,GRAPH_COLLECTOR_INTERVAL_MS_V1],base={softBytes:reclaim.softAvailableBytes,nowMs:90_000_000,minimumIntervalMs:GRAPH_COLLECTOR_INTERVAL_MS_V1};
 const cases=grid.flatMap(availableBytes=>ages.map(age=>({availableBytes,lastLaunchMs:age===null?null:base.nowMs-age})));
 const model=`import json,sys
b,rows=json.loads(sys.argv[1]),json.loads(sys.argv[2])
out=[]
for r in rows:
    if r["availableBytes"]>=b["softBytes"]: out.append("enough")
    elif r["lastLaunchMs"] is not None and b["nowMs"]-r["lastLaunchMs"]<b["minimumIntervalMs"]: out.append("throttled")
    else: out.append("launch")
print(json.dumps(out))`,run=Bun.spawnSync(["python3","-I","-c",model,JSON.stringify(base),JSON.stringify(cases)]);
 expect(run.exitCode,run.stderr.toString()).toBe(0);
 expect(cases.map(row=>graphCollectorDecisionV1({...base,...row}))).toEqual(JSON.parse(run.stdout.toString()));
 const state={now:70_000_000,stamp:null as number|null,started:[] as Started},half=()=>GIB/2;
 expect(await launchGraphCollectorIfPressedV1(workspace,ports(state),half)).toBe("launch");
 expect(await launchGraphCollectorIfPressedV1(workspace,ports(state),half)).toBe("throttled");
 expect(state.started.length).toBe(1);
 expect(await launchGraphCollectorIfPressedV1(workspace,ports({now:1,stamp:null,started:[] as Started}),()=>8*GIB)).toBe("enough");
 expect(await launchGraphCollectorIfPressedV1(workspace,ports({now:1,stamp:null,started:[] as Started}),()=>undefined)).toBe("unmounted");
 expect(await launchGraphCollectorIfPressedV1(workspace,ports({now:1,stamp:null,started:[] as Started}),()=>{throw Error("unreadable");})).toBe("unmounted");
});


test("cache maintenance selects the workspace in the child environment and puts the build verb first",()=>{
 using db=new Database(":memory:");
 const select=db.query(`select coalesce($binary,'repo') as executable,
  json_insert(json($prefix),'$[#]','cache','$[#]','gc') as head,
  $workspace as workspaceRoot, $workspace as repoRoot`);
 for(const row of dispatch){
  const expected=select.get({$binary:row.binary,$prefix:JSON.stringify(row.prefix),$workspace:row.workspace}) as {executable:string;head:string;workspaceRoot:string;repoRoot:string};
  const command:RepoExecutableV1|undefined=row.prefix.length?[row.binary!,...row.prefix]:undefined;
  const [executable,args,env]=backgroundCacheCollectorCommandV1(row.workspace,row.options,{SEMIO_REPO_BINARY:row.binary??undefined,SEMIO_WORKSPACE_ROOT:row.parentRoot,REPO_ROOT:row.parentRoot,SEMIO_SCRIPT_PROCESS_INVOCATION:"{}"},command);
  expect(executable).toBe(expected.executable);
  expect(args).toEqual([...JSON.parse(expected.head),...row.options]);
  expect(env).toEqual({SEMIO_CACHE_BACKGROUND:"1",SEMIO_WORKSPACE_ROOT:expected.workspaceRoot,REPO_ROOT:expected.repoRoot});
 }
});

test("only an exact detached graph collector takes the pre-capacity lease",()=>{
 using db=new Database(":memory:");
 const select=db.query(`select ($background is '1' and json_array_length($args)=3 and json_extract($args,'$[0]')='cache'
  and json_extract($args,'$[1]')='gc' and json_extract($args,'$[2]')='--area=graph-inference') as queued`);
 for(const row of graphAdmission){
  const oracle=select.get({$background:row.background,$args:JSON.stringify(row.args)}) as {queued:number};
  expect(Boolean(oracle.queued)).toBe(row.queue);
  expect(backgroundGraphCollectorInvocationV1(row.args,{SEMIO_CACHE_BACKGROUND:row.background??undefined})).toBe(row.queue);
 }
});

test("a background graph collector owns admission before work and a different workspace can still enter",async()=>{
 const directory=join(workspace,"admission");
 const first=await tryAcquireGraphCollectorAdmissionV1(directory,workspace);
 expect(first).toBeDefined();
 try{
  expect(await tryAcquireGraphCollectorAdmissionV1(directory,workspace)).toBeUndefined();
  const other=await tryAcquireGraphCollectorAdmissionV1(directory,join(workspace,"other"));
  expect(other).toBeDefined();
  other?.release();
 }finally{first?.release();}
 const next=await tryAcquireGraphCollectorAdmissionV1(directory,workspace);
 expect(next).toBeDefined();
 next?.release();
});

test("the public build door leaves a duplicate detached collector outside capacity admission",async()=>{
 const{repositoryLeaseDirectoryV1}=await import("../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts");
 const entry=new URL("../../../📜️script.ts",import.meta.url).href;
 const first=await tryAcquireGraphCollectorAdmissionV1(repositoryLeaseDirectoryV1(workspace),workspace);
 expect(first).toBeDefined();
 try{
  const source=`const {runBuildCliV1}=await import(${JSON.stringify(entry)});
  await runBuildCliV1(process.argv.at(-1),["repo","cache","gc","--area=graph-inference","--language=en"],{...process.env,SEMIO_CACHE_BACKGROUND:"1"});`;
  const child=Bun.spawnSync([process.execPath,"-e",source,"--",workspace],{timeout:10000});
  expect(child.exitCode,child.stderr.toString()).toBe(0);
  expect(child.stdout.toString().trim()).toBe("Another graph cache collector is running");
  expect(child.stderr.toString()).not.toContain("door.capacity");
 }finally{first?.release();}
});

test("a writer that met a full graph image collects it once for all failing writers, writes again only when bytes came free and backs off after an empty run",async()=>{
 const{relieveFullGraphImageV1,GRAPH_RELIEF_BACKOFF_MS_V1}=await import("../../🚀️launch/🟦️.ts");
 const root=mkdtempSync(join(tmpdir(),"cgr-")),runs:string[][]=[];let free=0,clock=1_000_000,exit:number|null=0,freed=GIB;
 const ports=(over:Record<string,unknown>={})=>({now:()=>clock,freeBytes:()=>free,environment:{PATH:process.env.PATH},command:["repo"] as RepoExecutableV1,run:async(_command:string,args:readonly string[])=>{runs.push([...args]);free+=freed;return exit;},...over});
 try{
  const[first,second]=await Promise.all([relieveFullGraphImageV1(root,{ports:ports()}),relieveFullGraphImageV1(root,{ports:ports()})]);
  expect(first).toEqual(second);expect(first).toEqual({ran:true,beforeBytes:0,afterBytes:GIB,relieved:true});
  expect(runs.length).toBe(1);expect(runs[0]!.join(" ")).toContain("cache gc --area=graph-inference");
  freed=0;const empty=await relieveFullGraphImageV1(root,{ports:ports()});
  expect(empty).toEqual({ran:true,beforeBytes:GIB,afterBytes:GIB,relieved:false});
  const backedOff=await relieveFullGraphImageV1(root,{ports:ports()});
  expect(backedOff.ran).toBe(false);expect(runs.length).toBe(2);
  clock+=GRAPH_RELIEF_BACKOFF_MS_V1;freed=GIB;exit=null;
  expect((await relieveFullGraphImageV1(root,{ports:ports()})).ran).toBe(false);
  freed=0;exit=1;expect((await relieveFullGraphImageV1(root,{ports:ports()})).ran).toBe(false);
  freed=GIB;  exit=0;expect((await relieveFullGraphImageV1(root,{ports:ports({run:async()=>{throw Error("no process");}})})).ran).toBe(false);
  expect((await relieveFullGraphImageV1(root,{ports:ports()})).relieved).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("emergency relief cancellation stops its collector without delaying a later retry",async()=>{
 const{relieveFullGraphImageV1}=await import("../../🚀️launch/🟦️.ts"),root=mkdtempSync(join(tmpdir(),"cgr-cancel-")),controller=new AbortController();let runs=0,free=0;
 const ports={now:()=>1_000_000,freeBytes:()=>free,environment:{PATH:process.env.PATH},command:["repo"] as RepoExecutableV1,run:async(_command:string,_args:readonly string[],options:{signal?:AbortSignal})=>{runs++;return new Promise<number|null>(resolve=>options.signal?.addEventListener("abort",()=>resolve(null),{once:true}));}};
 try{const pending=relieveFullGraphImageV1(root,{signal:controller.signal,ports});controller.abort();expect((await pending).ran).toBe(false);expect(runs).toBe(1);const retry=await relieveFullGraphImageV1(root,{ports:{...ports,run:async()=>{runs++;free=GIB;return 0;}}});expect(retry.relieved).toBe(true);expect(runs).toBe(2);}finally{rmSync(root,{recursive:true,force:true});}
});
