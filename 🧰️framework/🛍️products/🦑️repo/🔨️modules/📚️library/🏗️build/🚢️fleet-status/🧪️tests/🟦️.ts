import {expect,spyOn,test} from "bun:test";
import {repositoryCachePartitionRootDataV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import {bazelServerDirectoryV1} from "../../🔧️tools/🏗️bazel/🧵️sessions/📖️status/🟦️.ts";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {requireOwnTestStateV1} from "../../../../../../../🔨️modules/🏃️process/🧪️testing/🏖️sandbox/🛑️stray/🟦️.ts";
import {storeGateV1} from "../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import corpus from "./🧫️fixtures/🔣️.json" with {type:"json"};
import healVectors from "./🧫️fixtures/🩹️heals.json" with {type:"json"};
import treeScope from "./🧫️fixtures/🌳️tree-scope.json" with {type:"json"};
import nativeRates from "../📥️readers/🦀️native/🧪️tests/🔣️.json" with {type:"json"};
import {fleetDurationV1,fleetOfflineCauseV1,fleetTextV1,formatFleetReportV1,summarizeFleetV1,validateFleetFactsV1,validateFleetReportV1,type FleetFactsV1,type FleetLanguageV1,type FleetReportV1 as FleetReport} from "../🟦️.ts";
import {METRICS_CATALOGUE_V1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📈️metrics/🟦️.ts";
import {readFleetWorkersV1,readFleetBacklogV1,readFleetRatesV1,collectFleetFactsV1,readFleetBazelV1,readFleetHostNamesV1,readFleetSidecarCrashesV1,readFleetHealsV1,readFleetGenerationV1,readFleetSealedV1,readWorkerAccessV1,readWorkerMappingV1,readWorkerTreesV1,treeDifferenceV1,workerMemoryOfV1,type FleetReadersV1} from "../📥️readers/🟦️.ts";
import {fleetArgumentsV1,runFleetCliV1} from "../⌨️command/🟦️.ts";
import {filterFleetReportV1,fleetOriginsV1,formatFleetSummaryV1,renderFleetJsonV1,selectFleetSectionsV1,summarizeFleetReportV1,validateFleetSelectionV1,validateFleetSummaryV1} from "../🟦️.ts";
import {requireHostWardenV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";
import {requireTestToolV1} from "../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";

requireOwnTestStateV1(tmpdir());

const oracle=join(import.meta.dir,"🐍️.py"),ajv=new Ajv({strict:false,allowUnionTypes:true}),definitions=schema.definitions,messages=definitions.Messages.const as Record<string,Record<FleetLanguageV1,string>>;
const validator=(name:string)=>ajv.compile({$schema:schema.$schema,definitions,$ref:`#/definitions/${name}`});
type Case={id:string;language:FleetLanguageV1;facts:FleetFactsV1;report:any};
const cases=corpus.cases as unknown as Case[];
const runOracle=(args:readonly string[]):string=>{
 const result=spawnSync(requireTestToolV1("python"),[oracle,...args],{encoding:"utf8",maxBuffer:1<<28,timeout:240_000});
 if(result.status!==0)throw Error(`the oracle ${args[0]} ended ${result.status===null?`without an exit status (signal ${result.signal}${result.error===undefined?"":`, ${result.error.message}`})`:`with status ${result.status}`}: ${result.stderr}`);
 return result.stdout;
};
const python=(seed:number,count:number):Case[]=>runOracle(["generate",String(seed),String(count)]).split("\n").filter(Boolean).map(line=>JSON.parse(line) as Case);
const report=(id:string)=>cases.find(row=>row.id===id)!.report;
const plain=<T>(value:T):T=>JSON.parse(JSON.stringify(value)) as T;

test("the policy, every fact and every report of the corpus satisfy the closed schema, checked by the in-repo validator and by Ajv alike",()=>{
 expect(validator("PolicySchema")(definitions.Policy.const)).toBe(true);
 const facts=validator("Facts"),reports=validator("Report"),corpusCheck=validator("Corpus");
 expect(corpusCheck(corpus)).toBe(true);
 for(const row of cases){
  expect(facts(row.facts),row.id+" facts "+JSON.stringify(facts.errors?.[0])).toBe(true);
  expect(validateFleetFactsV1(row.facts),row.id).toEqual([]);
  expect(reports(row.report),row.id+" report "+JSON.stringify(reports.errors?.[0])).toBe(true);
  expect(validateFleetReportV1(row.report),row.id).toEqual([]);
 }
});

test("both validators reject the same mutations of a valid report and a valid facts document",()=>{
 const base=report("join-grant-and-children"),facts=cases.find(row=>row.id==="join-grant-and-children")!.facts,reports=validator("Report"),factsCheck=validator("Facts");
 const reportMutations:Record<string,(value:any)=>void>={
  "unknown top-level property":value=>{value.extra=1;},
  "missing summary":value=>{delete value.summary;},
  "negative age":value=>{value.runs[0].ageSeconds=-1;},
  "unknown run state":value=>{value.runs[0].state="sleeping";},
  "string pid":value=>{value.runs[0].pid="1";},
  "unknown pressure":value=>{value.memory.pressure="loud";},
  "finding without text":value=>{value.findings=[{id:"x",severity:"warn",subject:"s",values:{}}];},
  "unknown severity":value=>{value.findings=[{id:"x",severity:"fatal",subject:"s",values:{},text:"t"}];},
  "wrong version":value=>{value.version=2;},
 };
 for(const [name,mutate] of Object.entries(reportMutations)){const copy=plain(base);mutate(copy);expect(reports(copy),name).toBe(false);expect(validateFleetReportV1(copy).length>0,name).toBe(true);}
 const factMutations:Record<string,(value:any)=>void>={
  "unknown property":value=>{value.extra=1;},
  "holder without mode":value=>{delete value.leases.holders[0].mode;},
  "negative megabytes":value=>{value.capacity.grants[0].reservedMegabytes=-1;},
  "unknown source id":value=>{value.sources[0].id="network";},
  "unknown pressure":value=>{value.host.pressure="loud";},
 };
 for(const [name,mutate] of Object.entries(factMutations)){const copy=plain(facts);mutate(copy);expect(factsCheck(copy),name).toBe(false);expect(validateFleetFactsV1(copy).length>0,name).toBe(true);}
});

test("the aggregation equals the golden corpus and the independent Python oracle on freshly seeded facts in both languages",()=>{
 for(const row of cases)expect(plain(summarizeFleetV1(row.facts,row.language)),row.id).toEqual(row.report);
 let compared=0;
 for(const seed of [101,102,103]){
  for(const row of python(seed,150)){expect(plain(summarizeFleetV1(row.facts,row.language)),row.id).toEqual(row.report);expect(validateFleetReportV1(row.report),row.id).toEqual([]);compared++;}
 }
 expect(compared).toBe(450);
},300000);

test("a worker that the remote cache refuses is named with its count and its cause in both languages once the minimum is reached, and not before: a retired origin says what lifts it, any other says the cause is unknown and names the blocker command",()=>{
 const ids=["worker-cache-refused","worker-cache-refused-retired"],found=python(77,400).filter(row=>row.report.findings.some((finding:any)=>ids.includes(finding.id)));
 expect(found.length).toBeGreaterThan(0);
 const seen=new Set<string>();
 for(const row of found){
  const finding=row.report.findings.find((entry:any)=>ids.includes(entry.id))!,origin=finding.subject,rates=row.facts.rates!.origins[origin],worker=row.facts.workers!.rows.find((entry:any)=>entry.origin===origin)!;
  const count=(rates["cache.refused.unauthorized"]?.[0]??0)+(rates["cache.refused.forbidden"]?.[0]??0),retired=worker.tree?.verdict==="retired";
  expect(count).toBeGreaterThanOrEqual(2);expect(finding.values.refused).toBe(count);
  expect(finding.id).toBe(retired?"worker-cache-refused-retired":"worker-cache-refused");seen.add(finding.id);
  if(retired){expect(finding.text).toContain(row.language==="en"?`because its origin is retired in the group store`:"weil sein Ursprung im Gruppenspeicher stillgelegt ist");expect(finding.text).toContain(`sw-retire undo ${origin}`);expect(finding.text).toContain(row.language==="en"?"publish level 2":"Veröffentlichungsstufe 2");}
  else{expect(finding.text).toContain(row.language==="en"?"do not tell why":"sagen nicht warum");expect(finding.text).toContain(`repo fleet why-not-ready ${origin}`);}
 }
 expect([...seen].sort()).toEqual(ids.sort());
 for(const row of python(78,200))for(const entry of row.report.findings.filter((finding:any)=>ids.includes(finding.id)))expect(entry.values.refused).toBeGreaterThanOrEqual(2);
});

test("every finding text of the schema is produced by some seeded case, and every text exists in both languages with the same placeholders",()=>{
 const produced=new Set<string>();
 for(const row of python(77,400))for(const finding of row.report.findings)produced.add(finding.id);
 const declared=Object.keys(messages).filter(key=>key.startsWith("finding.")).map(key=>key.slice(8));
 expect([...produced].sort()).toEqual(declared.sort());
 const holes=(text:string)=>[...text.matchAll(/\{([A-Za-z]+)\}/gu)].map(match=>match[1]!).sort();
 for(const [key,row] of Object.entries(messages)){expect(Object.keys(row).sort(),key).toEqual(["de","en"]);expect(holes(row.en),key).toEqual(holes(row.de));}
});

test("hand-checked numbers: runs join across the ledgers, waiting times add the holder's time left to the typical hold of everyone ahead, memory waiters are admitted as grants release",()=>{
 const joined=report("join-grant-and-children"),run=joined.runs[0];
 expect(joined.runs.length).toBe(1);
 expect([run.pid,run.pids,run.state,run.operation,run.phase,run.done,run.total,run.etaSeconds,run.priority,run.agent]).toEqual([100,[100,101,102,103],"running","run","inference",5,10,180,"agent","a1"]);
 expect(run.memory).toEqual({admittedMegabytes:3000,observedMegabytes:2000,deltaMegabytes:-1000,jobs:2});
 expect(run.implementation.freshness).toBe("current");
 expect(joined.memory.overReservedMegabytes).toBe(1000);
 const queue=report("lease-queue-estimate").queues.leases.find((row:any)=>row.resource==="R"),times=queue.waiters.map((row:any)=>row.estimatedWaitSeconds);
 expect(times).toEqual([600,720,null]);
 expect(report("lease-queue-estimate").queues.leases.find((row:any)=>row.resource==="S").waiters[0].estimatedWaitSeconds).toBe(0);
 expect(report("capacity-estimate").queues.capacity.waiters.map((row:any)=>row.estimatedWaitSeconds)).toEqual([50,500,null]);
 const graph=report("graph-custody").queues.graph;
 expect([graph.builder.pid,graph.builder.phase,graph.builder.done,graph.builder.total,graph.builder.etaSeconds,graph.computers,graph.slots,graph.waiting,graph.longestWaitSeconds,graph.estimatedWaitSeconds]).toEqual([21,"inference",55,117,720,2,1,2,420,720]);
 const bazel=report("bazel-slots").bazel;
 expect(bazel.servers.map((row:any)=>[row.slot,row.live,row.held,row.holderPid])).toEqual([["d0",false,false,null],["s1",true,false,null],["s2",true,true,40],["s10",false,false,null]]);
 expect([bazel.live,bazel.held,bazel.rssMegabytes]).toEqual([2,1,620]);
 const storage=report("storage-alerts");
 expect(storage.findings.map((row:any)=>row.id)).toEqual(["disk-low","disk-over-budget","image-full"]);
 expect(storage.storage.images.map((row:any)=>row.usedBasisPoints)).toEqual([null,9583,3750]);
 const sealed=report("sealed-blocked-and-drifted");
 expect([sealed.sealed.drifted,sealed.sealed.blocked,sealed.findings.map((row:any)=>row.id)]).toEqual([1,1,["sealed-blocked"]]);
 const generation=report("generation-coverage").generation;
 expect([generation.ageSeconds,generation.verified.basisPoints,generation.verified.ageSeconds]).toEqual([840,164,900]);
 const harsh=report("stuck-and-stale-and-pressure");
 expect(harsh.findings.map((row:any)=>row.id+":"+row.severity)).toEqual(["cycle:alert","holder-stuck:alert","memory-pressure:alert","capacity-wait:warn","holder-stale:warn","lease-wait:warn","under-reserved:warn"]);
 expect(harsh.findings.find((row:any)=>row.id==="holder-stuck").values.minutes).toBe(25);
 const edge=report("boundaries").findings.map((row:any)=>row.id+":"+row.subject);
 expect(edge).toEqual(["capacity-wait:pid 84","image-full:i1","lease-wait:pid 80","under-reserved:pid 83"]);
 expect(report("empty").runs).toEqual([]);expect(report("empty").findings.map((row:any)=>row.id)).toEqual(Array(6).fill("source-failed"));
});

test("an order-insensitive aggregation: shuffling every list of the facts leaves the report unchanged",()=>{
 for(const row of cases.slice(0,12)){
  const shuffled=plain(row.facts) as any,reverse=(list:unknown[]|undefined)=>list?.reverse();
  reverse(shuffled.leases?.holders);reverse(shuffled.leases?.waiters);reverse(shuffled.capacity?.grants);reverse(shuffled.capacity?.waiters);reverse(shuffled.bazel?.slots);reverse(shuffled.sealed?.entries);reverse(shuffled.storage?.images);
  expect(plain(summarizeFleetV1(shuffled,row.language)),row.id).toEqual(row.report);
 }
});

test("the text is compact, resolves every placeholder and has the same shape in English and German",()=>{
 for(const row of cases){
  const en=formatFleetReportV1("en",summarizeFleetV1(row.facts,"en")),de=formatFleetReportV1("de",summarizeFleetV1(row.facts,"de"));
  expect(en.length,row.id).toBe(de.length);
  expect(en.length,row.id).toBeLessThanOrEqual(120);
  for(const line of [...en,...de])expect(/\{[A-Za-z]+\}/u.test(line),row.id+" "+line).toBe(false);
 }
 const rich=summarizeFleetV1(cases.find(row=>row.id==="stuck-and-stale-and-pressure")!.facts,"en"),lines=formatFleetReportV1("en",rich);
 expect(lines[0]).toMatch(/^Fleet \d\d:\d\d:\d\d: 3 running, 0 blocked, 2 waiting; 3 alert\(s\), 4 warning\(s\)$/u);
 expect(lines).toContain("  [alert] Deadlock cycle among leases: 50/q → 60/q");
 expect(lines).toContain("  [warning] pid 70 uses 2500 MB but only 1000 MB are admitted");
 const german=formatFleetReportV1("de",summarizeFleetV1(cases.find(row=>row.id==="generation-coverage")!.facts,"de"));
 expect(german).toContain("Generation 566: delta gebaut vor 14 min (4 geänderte Eigentümer); geprüft 66 von 4019 Eigentümern (1 %) vor 15 min");
 expect(formatFleetReportV1("en",report("empty") as unknown as FleetReport,1).some(line=>line.startsWith("Runs: none"))).toBe(true);
 expect([fleetDurationV1("en",45),fleetDurationV1("en",600),fleetDurationV1("de",7200),fleetDurationV1("en",5400)]).toEqual(["45 s","10 min","2.0 h","90 min"]);
 expect(fleetTextV1("de","unit.min",{n:3})).toBe("3 min");
 expect(()=>fleetTextV1("en","nonsense")).toThrow();
});

test("a reader that fails or hangs leaves only its own section out; the rest of the report stays and the failure is a finding",async()=>{
 const good=cases.find(row=>row.id==="join-grant-and-children")!.facts;
 const readers:FleetReadersV1={
  leases:async()=>({leases:good.leases!}),
  capacity:async()=>{throw Error("capacity probe broke");},
  bazel:()=>new Promise(()=>{}),
  storage:async()=>({}),sealed:async()=>({}),generation:async()=>({}),scheduler:async()=>({}),
 };
 const facts=await collectFleetFactsV1({root:"/w",environment:{SEMIO_LANGUAGE:"en"},language:"en",now:()=>1_793_000_000_000},readers,50);
 expect(facts.sources.map(row=>[row.id,row.ok])).toEqual([["leases",true],["capacity",false],["bazel",false],["storage",true],["sealed",true],["generation",true],["scheduler",true]]);
 expect(facts.sources[1]!.error).toBe("capacity probe broke");
 expect(facts.sources[2]!.error).toContain("did not answer");
 const summary=summarizeFleetV1(facts,"en");
 expect(summary.runs.length).toBe(1);
 expect(summary.findings.map(row=>row.id)).toEqual(["source-failed","source-failed"]);
 expect(validateFleetReportV1(summary)).toEqual([]);
});

test("an interactive summary skips the readers of a slow shared store at the interactive budget and reports it, while the other readers keep their full time",async()=>{
 const budget=schema.definitions.Policy.const.readers,context={root:"/w",environment:{SEMIO_LANGUAGE:"en"},language:"en" as const,now:()=>1};
 const readers:FleetReadersV1={workers:()=>new Promise(()=>{}),bazel:async()=>{await new Promise(done=>setTimeout(done,budget.interactiveMilliseconds+150));return {};}};
 const started=Date.now(),facts=await collectFleetFactsV1(context,readers,undefined,undefined,true);
 expect(Date.now()-started).toBeLessThan(budget.timeoutMilliseconds);
 expect(facts.sources.map(row=>[row.id,row.ok])).toEqual([["workers",false],["bazel",true]]);
 expect(facts.sources[0]!.error).toContain("did not answer within 0.4 s");
 expect(facts.sources[0]!.error).toContain("skipped instead of awaited");
 expect(budget.interactiveReaders).toContain("workers");
 expect(budget.interactiveReaders).not.toContain("bazel");
 expect(budget.interactiveMilliseconds).toBeLessThan(budget.timeoutMilliseconds);
});

test("the fleet publishes physical worker readiness before reading optional worker details",async()=>{
 const store=mkdtempSync(join(tmpdir(),"fleet-readiness-")),origin="g1-m05",controller=new AbortController();
 try{
  mkdirSync(join(store,"v1","origins",origin),{recursive:true});
  const partial:Partial<FleetFactsV1>[]=[];
  const result=await readFleetWorkersV1({root:store,environment:{SEMIO_FLEET_STORE_ROOT:store},language:"en",now:Date.now,signal:controller.signal,publish:facts=>{partial.push(facts);controller.abort();}});
  const worker=partial[0]?.workers?.rows[0];expect(worker?.origin).toBe(origin);
  expect(worker?.hostName).toBeUndefined();expect(partial).toHaveLength(1);
  expect(result).toEqual(partial[0]!);
  expect(validator("Facts")({...result,version:1,atMs:1,workspace:store,sources:[]})).toBe(true);
 }finally{rmSync(store,{recursive:true,force:true});}
});

test("worker readiness survives a timed out tree comparison and its reader is cancelled",async()=>{
 const base=cases.find(row=>row.facts.workers?.rows.length)!.facts.workers!;
 let cancelled=false;
 const workers:FleetReadersV1["workers"]=async context=>{
  context.publish?.({workers:base});
  return new Promise((_resolve,reject)=>context.signal?.addEventListener("abort",()=>{cancelled=true;reject(context.signal?.reason);},{once:true}));
 };
 const readers:FleetReadersV1={workers};
 const facts=await collectFleetFactsV1({root:"/w",environment:{},language:"en",now:()=>1},readers,20);
 expect(facts.workers).toEqual(base);
 expect(validator("Facts")(facts)).toBe(true);
 expect(validateFleetFactsV1(facts)).toEqual([]);
 expect(facts.sources.find(row=>row.id==="workers")?.ok).toBe(false);
 expect(cancelled).toBe(true);
});

test("the command prints text or schema-valid JSON, refuses unknown options in both languages and exits 0",async()=>{
 const good=cases.find(row=>row.id==="graph-custody")!.facts;
 const readers:FleetReadersV1={leases:async()=>({leases:good.leases!}),capacity:async()=>({}),bazel:async()=>({}),storage:async()=>({}),sealed:async()=>({}),generation:async()=>({}),scheduler:async()=>({})};
 const run=async(args:string[],language="en")=>{const lines:string[]=[];const code=await runFleetCliV1("/w",args,{SEMIO_LANGUAGE:language},line=>lines.push(line),{readers,now:()=>1_793_000_000_000});return {code,lines};};
 const json=await run(["status","--json","--detail"]);
 expect(json.code).toBe(0);expect(json.lines.length).toBe(1);
 const parsed=JSON.parse(json.lines[0]!);expect(validateFleetReportV1(parsed)).toEqual([]);expect(parsed.queues.graph.builder.pid).toBe(21);
 expect((await run(["status"],"de")).lines.some(line=>line.includes("Builder pid 21"))).toBe(true);
 const text=await run(["status","--detail","--limit=1"],"de");expect(text.lines[0]).toMatch(/^Flotte /u);expect(text.lines.some(line=>line.includes("Graph: Builder pid 21"))).toBe(true);
 for(const bad of [[],["status","--nonsense"],["status","--json","--json"],["status","--limit=0"],["status","--limit=x"],["status","--limit=999"],["other"]])await expect(run(bad as string[])).rejects.toThrow(/Usage|--limit|Verwendung/u);
 expect(fleetArgumentsV1(["status","--limit=5","--json"])).toEqual({json:true,limit:5,detail:false});
 expect(fleetArgumentsV1(["status","--language=de","--limit=5","--json"])).toEqual({json:true,limit:5,detail:false});expect(fleetArgumentsV1(["status","--language","en","--json"])).toEqual({json:true,limit:20,detail:false});
 expect((await run(["status","--language","en"])).code).toBe(0);
 await expect(run(["status","--language"])).rejects.toThrow(/Usage|Verwendung/u);
 await expect(run(["status","--nonsense"])).rejects.toThrow("Verwendung: repo fleet status");
});

test("the plain-file readers parse the Bazel slot files, the generation pointer and manifest and the sealed store of a sandbox workspace",async()=>{
 const root=mkdtempSync(join(tmpdir(),"fleet-readers-")),context={root,environment:{SEMIO_LANGUAGE:"en"} as NodeJS.ProcessEnv,language:"en" as const,now:()=>1_793_000_000_000};
 try{
  const server=bazelServerDirectoryV1(repositoryCachePartitionRootDataV1(root,"products"));
  mkdirSync(join(server,"s0","server"),{recursive:true});mkdirSync(join(server,"s1"),{recursive:true});mkdirSync(join(server,"d0"),{recursive:true});mkdirSync(join(server,"junk"),{recursive:true});
  writeFileSync(join(server,"s0","server","server.pid.txt"),String(process.pid));
  writeFileSync(join(server,"s0.session.json"),JSON.stringify({version:1,slot:"s0",key:"0123456789abcdef",keys:["0123456789abcdef"],usedAt:1_792_999_000_000,session:"0123456789ab.d",agent:"codex"}));
  writeFileSync(join(server,"s1.session.json"),JSON.stringify({version:1,slot:"s0",key:"0123456789abcdef",keys:[],usedAt:1}));
  const bazel=(await readFleetBazelV1(context)).bazel!;
  expect(bazel.slotPrefix).toBe("bazel-slot-");
  expect(bazel.slots.map(row=>[row.slot,row.pid,row.key??null,row.agent??null])).toEqual([["d0",null,null,null],["s0",process.pid,"0123456789abcdef","codex"],["s1",null,null,null]]);
  expect(bazel.slots[1]!.treeMegabytes === null || bazel.slots[1]!.treeMegabytes! > 0).toBe(true);
  const directory=join(root,".cache","b","g","m","generations");
  expect(await readFleetGenerationV1(context)).toEqual({});
  mkdirSync(join(directory,"m"),{recursive:true});
  const hex=(character:string)=>character.repeat(64);
  writeFileSync(join(directory,"current.json"),JSON.stringify({version:1,generation:7,manifest:hex("a"),parent:null,verified:{atMs:1_792_999_100_000,count:3,owners:"Bw=="}}));
  writeFileSync(join(directory,"m",hex("a")+".json"),JSON.stringify({version:1,generation:7,parent:null,identity:hex("1"),implementation:hex("2"),env:hex("3"),membership:hex("4"),frontier:null,factIndex:hex("5"),global:hex("6"),owners:{x:{},y:{},z:{}},built:{kind:"delta",base:6,dirty:["x"]}}));
  const generation=(await readFleetGenerationV1(context)).generation!;
  expect([generation.number,generation.owners,generation.built,generation.implementation,generation.verified]).toEqual([7,3,{kind:"delta",dirty:1},hex("2"),{atMs:1_792_999_100_000,covered:3,count:3}]);
  writeFileSync(join(directory,"current.json"),JSON.stringify({version:1,generation:7,manifest:"nothex",parent:null}));
  await expect(readFleetGenerationV1(context)).rejects.toThrow(/fleet\.generation-pointer-invalid/u);
  const sealed=(await readFleetSealedV1(context)).sealed!;
  expect(sealed.entries).toEqual([]);expect(["sealed","live","promote"]).toContain(sealed.mode);
 }finally{rmSync(root,{recursive:true,force:true});}
});

async function storageStore(){
 const {repositoryCachePartitionRootDataV1}=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts"),{nativeStorageBackendOfDirectoryV1}=await import("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/📋️contract/🟦️.ts");
 const root=mkdtempSync(join(tmpdir(),"fleet-storage-")),mount=repositoryCachePartitionRootDataV1(root,"products"),backing=join(dirname(mount),nativeStorageBackendOfDirectoryV1(dirname(mount)).backingFilename);
 mkdirSync(join(mount,"entry"),{recursive:true});writeFileSync(join(mount,"entry","file"),"x");
 return {root,backing,context:{root,environment:process.env,language:"en" as const,now:Date.now}};
}

test("the storage reader answers from the recorded usage of the cache partitions: after one measurement it never walks the machine cache again",async()=>{
 const {readFleetStorageV1}=await import("../📥️readers/🟦️.ts"),{root,backing,context}=await storageStore();
 try{
  writeFileSync(backing,"");
  await readFleetStorageV1(context);
  const fs=await import("node:fs"),walked:string[]=[],original=fs.readdirSync,spy=spyOn(fs,"readdirSync").mockImplementation(((path:unknown,...rest:unknown[])=>{walked.push(String(path));return (original as (...arguments_:unknown[])=>unknown)(path,...rest);}) as typeof fs.readdirSync);
  let facts:Awaited<ReturnType<typeof readFleetStorageV1>>;try{facts=await readFleetStorageV1(context);}finally{spy.mockRestore();}
  expect(facts.storage?.images.find(image=>image.id==="products")?.state).toBe("detached");
  expect(walked.filter(path=>/[\\/]\.cache[\\/]b([\\/]|$)/u.test(path)),"directories of the machine cache walked by the second read").toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
},120000);

test("the storage reader refuses a cache image that is a link: it never follows one out of its store",async()=>{
 const {readFleetStorageV1}=await import("../📥️readers/🟦️.ts"),{root,backing,context}=await storageStore();
 try{
  writeFileSync(join(root,"elsewhere"),"");symlinkSync(join(root,"elsewhere"),backing,"junction");
  await expect(readFleetStorageV1(context)).rejects.toThrow(/Single-link regular Native storage backing required/u);
 }finally{rmSync(root,{recursive:true,force:true});}
},120000);

test("the fleet section lists every machine with load, pressure, queue, worker, offload and unit cache counters and the totals of the scheduler, in both languages, and satisfies the closed schema under both validators",()=>{
 const base=cases.find(row=>row.id===cases[0]!.id)!,machine=(origin:string,over:Record<string,unknown>={})=>({origin,platform:"macos-arm64-0123456789abcdef",pressure:"normal",load:1.5,cores:8,running:2,queued:0,headroom:true,ageSeconds:3,worker:"busy",offloadedIn:4,offloadedOut:1,refused:0,cacheHit:30,cacheMiss:10,...over});
 const facts={...plain(base.facts),fleet:{scheduler:"http://cache.g1.semio.internal:8981",expireSeconds:15,machines:[machine("g1-m02",{pressure:"critical",headroom:false,worker:"refusing",refused:3,load:null}),machine("g1-m01")],queued:2,executing:2,offloadRejected:5,refused:3,retried:1,cache:{hits:100,misses:20,puts:30},claims:{active:2,waiting:1,oldestSeconds:75}}} as unknown as FleetFactsV1;
 expect(validator("Facts")(facts)).toBe(true);expect(validateFleetFactsV1(facts)).toEqual([]);
 const result=summarizeFleetV1(facts,"en");
 expect(validator("Report")(result)).toBe(true);expect(validateFleetReportV1(result)).toEqual([]);
 expect(result.fleet).toMatchObject({machines:[{origin:"g1-m01"},{origin:"g1-m02"}],queued:2,executing:2,offloadedIn:8,offloadedOut:2,refused:3,declined:5,retried:1,cacheHit:60,cacheMiss:20,cache:{hits:100,misses:20,puts:30},claims:{active:2,waiting:1,oldestSeconds:75}});
 const english=formatFleetReportV1("en",result,20).filter(line=>line.includes("g1-m0")||line.startsWith("Fleet of machines")||line.includes("claims")||line.includes("cache server")),german=formatFleetReportV1("de",summarizeFleetV1(facts,"de"),20).filter(line=>line.includes("g1-m0")||line.startsWith("Maschinenflotte")||line.includes("Beanspruchungen")||line.includes("Cache-Server"));
 expect(english).toHaveLength(5);expect(german).toHaveLength(5);
 expect(english[0]).toContain("2 reporting, 2 queued and 2 executing");expect(german[0]).toContain("2 melden sich, 2 warten und 2 laufen");
 expect(english.join("\n")).toContain("g1-m02 macos-arm64-0123456789abcdef: pressure critical, load ?/8 cores");expect(english.join("\n")).toContain("worker refusing (no headroom)");expect(german.join("\n")).toContain("Worker refusing (kein Spielraum)");
 expect(english.join("\n")).toContain("claims: 2 active, 1 waiting, oldest 75 s");expect(english.join("\n")).not.toMatch(/\{[a-zA-Z]+\}/u);expect(german.join("\n")).not.toMatch(/\{[a-zA-Z]+\}/u);
 const bare=summarizeFleetV1(plain(base.facts),"en");expect(bare.fleet).toBeUndefined();
 const bad=plain(facts) as unknown as {fleet:{machines:{worker:string}[]}};bad.fleet.machines[0]!.worker="sleeping";expect(validator("Facts")(bad)).toBe(false);expect(validateFleetFactsV1(bad as never).length).toBeGreaterThan(0);
});

test("the fleet section says why a machine shares nothing: no other machine has its platform key (another OS or another compiler build), or it reports no Rust compiler, in both languages",()=>{
 const base=cases.find(row=>row.id===cases[0]!.id)!,machine=(origin:string,platform:string)=>({origin,platform,pressure:"normal",load:1.5,cores:8,running:0,queued:0,headroom:true,ageSeconds:3,worker:"idle",offloadedIn:0,offloadedOut:0,refused:0,cacheHit:0,cacheMiss:0});
 const facts=(machines:unknown[])=>({...plain(base.facts),fleet:{scheduler:"http://cache.g1.semio.internal:8981",expireSeconds:15,machines,queued:0,executing:0,offloadRejected:0,refused:0,retried:0}}) as unknown as FleetFactsV1;
 const mixed=facts([machine("g1-m01","macos-arm64-aaaaaaaaaaaaaaaa"),machine("g1-m02","macos-arm64-aaaaaaaaaaaaaaaa"),machine("g1-m03","macos-arm64-bbbbbbbbbbbbbbbb"),machine("g1-m04","linux-arm64-aaaaaaaaaaaaaaaa"),machine("g1-m08","windows-amd64-none")]);
 expect(validateFleetFactsV1(mixed)).toEqual([]);
 const english=formatFleetReportV1("en",summarizeFleetV1(mixed,"en"),40).join("\n"),german=formatFleetReportV1("de",summarizeFleetV1(mixed,"de"),40).join("\n");
 expect(english).toContain("g1-m03 shares its platform key with no other machine (other keys: linux-arm64-aaaaaaaaaaaaaaaa, macos-arm64-aaaaaaaaaaaaaaaa, windows-amd64-none)");
 expect(english).toContain("g1-m04 shares its platform key with no other machine");expect(english).toContain("g1-m08 reports no Rust compiler (windows-amd64-none)");
 expect(english).not.toContain("g1-m01 shares");expect(english).not.toContain("g1-m02 shares");
 expect(german).toContain("g1-m03 teilt seinen Plattformschlüssel mit keiner anderen Maschine");expect(german).toContain("g1-m08 meldet keinen Rust-Compiler");
 expect(english).not.toMatch(/\{[a-zA-Z]+\}/u);expect(german).not.toMatch(/\{[a-zA-Z]+\}/u);
 expect(formatFleetReportV1("en",summarizeFleetV1(facts([machine("g1-m01","macos-arm64-aaaaaaaaaaaaaaaa")]),"en"),40).join("\n")).not.toContain("shares its platform key");
});

test("the fleet section says per machine whose worker is absent why it works not, in the chosen language, and a machine with a working worker shows no reason",()=>{
 const base=cases.find(row=>row.id===cases[0]!.id)!,machine=(origin:string,over:Record<string,unknown>={})=>({origin,platform:"macos-arm64-aaaaaaaaaaaaaaaa",pressure:"normal",load:1.5,cores:8,running:0,queued:0,headroom:true,ageSeconds:3,worker:"idle",offloadedIn:0,offloadedOut:0,refused:0,cacheHit:0,cacheMiss:0,...over});
 const why={code:"no-toolchain",en:"the pinned Rust toolchain is not installed and could not be provisioned (nightly-2026-07-20 missing)",de:"die festgeschriebene Rust-Toolchain ist nicht installiert und konnte nicht bereitgestellt werden (nightly-2026-07-20 fehlt)"};
 const facts={...plain(base.facts),fleet:{scheduler:"http://cache.g1.semio.internal:8981",expireSeconds:15,machines:[machine("g1-m02",{worker:"absent",why}),machine("g1-m01"),machine("g1-m03",{worker:"absent"}),machine("g1-m04",{worker:"refusing",why:{code:"no-headroom",en:"the machine has no headroom for one more action (memory)",de:"die Maschine hat keinen Spielraum für eine weitere Aktion (memory)"}})],queued:0,executing:0,offloadRejected:0,refused:0,retried:0}} as unknown as FleetFactsV1;
 expect(validateFleetFactsV1(facts)).toEqual([]);expect(validator("Facts")(facts)).toBe(true);
 const english=formatFleetReportV1("en",summarizeFleetV1(facts,"en"),40),german=formatFleetReportV1("de",summarizeFleetV1(facts,"de"),40);
 expect(english.filter(line=>line.includes(" worker absent: "))).toEqual(["    g1-m02 worker absent: "+why.en]);
 expect(english).toContain("    g1-m04 worker refusing: the machine has no headroom for one more action (memory)");
 expect(german.filter(line=>line.includes(" Worker absent: "))).toEqual(["    g1-m02 Worker absent: "+why.de]);
 const bad=plain(facts) as unknown as {fleet:{machines:{why?:unknown}[]}};bad.fleet.machines[0]!.why={code:1};
 expect(validator("Facts")(bad)).toBe(false);expect(validateFleetFactsV1(bad as never).length).toBeGreaterThan(0);
});

test("unit keys that differ across origins for the same source are a finding naming the component, in both languages, under the closed schema",()=>{
 const base=cases.find(row=>row.id===cases[0]!.id)!,machine=(origin:string)=>({origin,platform:"macos-arm64-0123456789abcdef",pressure:"normal",load:1,cores:8,running:0,queued:0,headroom:true,ageSeconds:1,worker:"idle",offloadedIn:0,offloadedOut:0,refused:0,cacheHit:1,cacheMiss:1});
 const keys={origins:3,units:2,diffs:[{crate:"alpha",slot:"a".repeat(64),origins:["g1-m01","g1-m02","g1-m03"],differs:["platform"],sameSource:true},{crate:"beta",slot:"b".repeat(64),origins:["g1-m01","g1-m02"],differs:["source"],sameSource:false}],byComponent:{platform:1,source:1}};
 const facts={...plain(base.facts),fleet:{scheduler:"http://cache.g1.semio.internal:8981",expireSeconds:15,machines:[machine("g1-m01"),machine("g1-m02"),machine("g1-m03")],queued:0,executing:0,offloadRejected:0,refused:0,retried:0,keys}} as unknown as FleetFactsV1;
 expect(validator("Facts")(facts)).toBe(true);expect(validateFleetFactsV1(facts)).toEqual([]);
 for(const language of["en","de"] as const){
  const report=summarizeFleetV1(facts,language),lines=formatFleetReportV1(language,report,20).join("\n");
  expect(validator("Report")(report)).toBe(true);expect(validateFleetReportV1(report)).toEqual([]);
  expect(report.findings.filter(row=>row.id==="unit-key-machine-dependent").map(row=>[row.severity,row.subject,row.values.components])).toEqual([["warn","alpha","platform"]]);
  expect(lines).toContain("alpha");expect(lines).toContain("beta");expect(lines).not.toMatch(/\{[a-zA-Z]+\}/u);
 }
 expect(summarizeFleetV1(facts,"en").fleet!.keys).toEqual(keys);
});

test("a machine the fleet cache refuses is an alert and every machine lists why its units were not shared, in both languages, under the closed schema",()=>{
 const base=cases.find(row=>row.id===cases[0]!.id)!,machine=(origin:string,over:Record<string,unknown>={})=>({origin,platform:"macos-arm64-0123456789abcdef",pressure:"normal",load:1.5,cores:8,running:2,queued:0,headroom:true,ageSeconds:3,worker:"busy",offloadedIn:4,offloadedOut:1,refused:0,cacheHit:30,cacheMiss:10,...over});
 const rates={windowsSeconds:[900,3600,86400],origins:{"g1-m02":{"cache.skip.upload-expired-denied":[12,12,12],"cache.skip.read-only":[3,3,3]},"g1-m04":{"cache.skip.upload-expired-denied":[0,0,5],"cache.skip.read-only":[0,0,4]}}};
 const facts={...plain(base.facts),rates,fleet:{scheduler:"http://cache.g1.semio.internal:8981",expireSeconds:15,machines:[machine("g1-m02",{cacheSkipped:16,cacheSkipReasons:{"upload-expired-denied":12,"read-only":3,"path-dependent":1}}),machine("g1-m01",{cacheSkipped:2,cacheSkipReasons:{"upload-expired":2}}),machine("g1-m03"),machine("g1-m04",{cacheSkipped:9,cacheSkipReasons:{"upload-expired-denied":5,"read-only":4}}),machine("g1-m05",{cacheSkipped:3,cacheSkipReasons:{"read-only":3}})],queued:0,executing:0,offloadRejected:0,refused:0,retried:0}} as unknown as FleetFactsV1;
 expect(validator("Facts")(facts)).toBe(true);expect(validateFleetFactsV1(facts)).toEqual([]);
 for(const language of["en","de"] as const){
  const report=summarizeFleetV1(facts,language),lines=formatFleetReportV1(language,report,20).join("\n");
  expect(validator("Report")(report)).toBe(true);expect(validateFleetReportV1(report)).toEqual([]);
  expect(report.findings.filter(row=>row.id==="unit-cache-denied").map(row=>[row.severity,row.subject,row.values.count])).toEqual([["alert","g1-m02",12]]);
  expect(report.findings.filter(row=>row.id==="unit-cache-read-only").map(row=>[row.severity,row.subject,row.values.count])).toEqual([["warn","g1-m02",3]]);
  expect(report.summary.alerts).toBeGreaterThanOrEqual(1);
  expect(lines).toContain(`  ${metricLabelOf("cache.skip.read-only",language)}: 3 / 3 / 7 (2 ${language==="en"?"machines":"Maschinen"})`);expect(lines).not.toContain("upload-expired-denied 12");
  expect(lines).not.toMatch(/\{[a-zA-Z]+\}/u);
 }
 const quiet=summarizeFleetV1({...facts,fleet:{...facts.fleet!,machines:[machine("g1-m01")] as never}},"en");
 expect(quiet.findings.some(row=>row.id.startsWith("unit-cache-"))).toBe(false);
});

test("every machine line names the code its agent runs and whether it is the code of the coordinator's tree, in both languages, under the closed schema",()=>{
 const base=cases.find(row=>row.id===cases[0]!.id)!,machine=(origin:string,over:Record<string,unknown>={})=>({origin,platform:"macos-arm64-0123456789abcdef",pressure:"normal",load:1.5,cores:8,running:2,queued:0,headroom:true,ageSeconds:3,worker:"busy",offloadedIn:4,offloadedOut:1,refused:0,cacheHit:30,cacheMiss:10,...over});
 const facts={...plain(base.facts),fleet:{scheduler:"http://cache.g1.semio.internal:8981",expireSeconds:15,treeCode:"aaaaaaaaaaaaaaaa",machines:[machine("g1-m01",{code:"aaaaaaaaaaaaaaaa"}),machine("g1-m02",{code:"bbbbbbbbbbbbbbbb"}),machine("g1-m03")],queued:0,executing:0,offloadRejected:0,refused:0,retried:0}} as unknown as FleetFactsV1;
 expect(validator("Facts")(facts)).toBe(true);expect(validateFleetFactsV1(facts)).toEqual([]);
 for(const [language,same,differs,unknown] of [["en","code aaaaaaaaaaaaaaaa (the tree's)","CODE bbbbbbbbbbbbbbbb differs from the tree's aaaaaaaaaaaaaaaa","code unknown"],["de","Code aaaaaaaaaaaaaaaa (der des Baums)","CODE bbbbbbbbbbbbbbbb weicht vom Baum aaaaaaaaaaaaaaaa ab","Code unbekannt"]] as const){
  const report=summarizeFleetV1(facts,language),lines=formatFleetReportV1(language,report,20);
  expect(validator("Report")(report)).toBe(true);expect(validateFleetReportV1(report)).toEqual([]);
  const row=(origin:string)=>lines.find(line=>line.includes(` ${origin} `))!;
  expect(row("g1-m01")).toContain(same);expect(row("g1-m02")).toContain(differs);expect(row("g1-m03")).toContain(unknown);
  expect(lines.join("\n")).not.toMatch(/\{[a-zA-Z]+\}/u);
 }
});

test("the one-machine visibility sections (host store, fleet cache retention, offload) carry the numbers of the facts, in both languages, under both validators, and an unreported retention is explicit",()=>{
 const visible=report("one-machine-visible-en"),german=cases.find(row=>row.id==="one-machine-visible-de")!;
 expect([visible.cas.usedBytes,visible.cas.usedBasisPoints,visible.cas.lastCollection.ageSeconds,visible.cas.leases.leasedBytes]).toEqual([22*2**30,6666,600,1.5*2**30]);
 expect([visible.retention.mode,visible.retention.ageSeconds,visible.retention.judged,visible.retention.stale,visible.retention.unreached,visible.retention.undeclared,visible.retention.retired]).toEqual(["dry-run",300,700,150,50,300,0]);
 expect([visible.offload.local,visible.offload.fleet,visible.offload.builds.map((row:any)=>row.pid),visible.offload.deadline,visible.offload.lost,visible.offload.silent,visible.offload.fellBack]).toEqual([6,40,[4000,4100],4,2,1,9]);
 const english=formatFleetReportV1("en",summarizeFleetV1(cases.find(row=>row.id==="one-machine-visible-en")!.facts,"en"),20),deutsch=formatFleetReportV1("de",summarizeFleetV1(german.facts,"de"),20);
 expect(english).toContain("Host store: 22.0 of 33.0 GiB used (66 %), cap 50.0 GiB, high water 29.7 GiB, low water 24.8 GiB");
 expect(english).toContain("  input leases: 120 live (1.5 GiB), 30 expired (0.5 GiB); last collection 10 min ago, 22.0 GiB left");
 expect(english).toContain("Fleet cache retention dry-run: swept 5 min ago; 1000 entries, 700 judged, 150 stale, 50 unreachable, 300 undeclared, 0 retired");
 expect(english).toContain("  stale by: edited 120, extern 30");expect(english).toContain("  refused at publish: would-refuse-stale-on-arrival 3");
 expect(english).toContain("Offload: 6 running locally, 40 on the fleet; 500 offloaded, 7 refused, 9 fell back (4 deadline, 2 lost operation, 1 silent)");
 expect(english).toContain("  build 4100: 2 locally, 30 on the fleet");
 expect(deutsch).toContain("Host-Speicher: 22.0 von 33.0 GiB belegt (66 %), Obergrenze 50.0 GiB, Hochwasser 29.7 GiB, Niedrigwasser 24.8 GiB");
 expect(deutsch).toContain("Flottencache-Aufbewahrung dry-run: geprüft vor 5 min; 1000 Einträge, 700 beurteilt, 150 veraltet, 50 unerreichbar, 300 ohne Deklaration, 0 entfernt");
 expect(deutsch).toContain("Auslagerung: 6 laufen lokal, 40 auf der Flotte; 500 ausgelagert, 7 abgelehnt, 9 lokal nachgeholt (4 Frist, 2 verlorene Operation, 1 still)");
 for(const line of [...english,...deutsch])expect(/\{[A-Za-z]+\}/u.test(line),line).toBe(false);
 const bare=cases.find(row=>row.id==="one-machine-unreported")!,lines=formatFleetReportV1("en",summarizeFleetV1(bare.facts,"en"),20);
 expect(bare.report.retention).toBeNull();expect(lines).toContain("Fleet cache retention: no report from the cache host");
 expect(lines).toContain("Host store: n/a of 0.0 GiB used (? %), cap 50.0 GiB, high water 0.0 GiB, low water 0.0 GiB");expect(lines).toContain("  input leases: 0 live (0.0 GiB), 5000 expired (? GiB); no collection recorded");
 const reports=validator("Report"),facts=validator("Facts"),mutations:Record<string,(value:any)=>void>={"unknown retention mode":value=>{value.fleet.retention.mode="loud";},"negative lease bytes":value=>{value.cas.leases.leasedBytes=-1;},"unknown offload property":value=>{value.offload.extra=1;},"build without pid":value=>{delete value.offload.builds[0].pid;}};
 for(const [name,mutate] of Object.entries(mutations)){const copy=plain(cases.find(row=>row.id==="one-machine-visible-en")!.facts);mutate(copy);expect(facts(copy),name).toBe(false);expect(validateFleetFactsV1(copy).length>0,name).toBe(true);}
 const badReport=plain(visible);badReport.retention.mode="loud";expect(reports(badReport)).toBe(false);expect(validateFleetReportV1(badReport).length>0).toBe(true);
});

test("the offload reader counts compile slots as local and light slots as running on the fleet per build and reads the counters with the deadline and lost-operation reasons; the host store reader reads the hint and the census without walking the objects or the lease ledger",async()=>{
 const {readFleetCasV1,readFleetOffloadV1}=await import("../📥️readers/🟦️.ts"),{bumpOffloadCountersV1}=await import("../../🌐️remote-execution/🚀️offload/📊️counters/🟦️.ts"),{writeCasCensusV1}=await import("../../🗄️cas/🧹️collector/🟦️.ts"),{casObjectPathV1}=await import("../../🗄️cas/🗃️store/🟦️.ts");
 const root=mkdtempSync(join(tmpdir(),"fleet-one-machine-")),now=Date.now();
 try{
  const unit=join(root,"unit"),slots=join(unit,"s");mkdirSync(slots,{recursive:true});
  for(const name of ["0.lock","light-0.lock","light-1.lock"])writeFileSync(join(slots,name),JSON.stringify({pid:process.pid,token:"t",atMs:now}));
  bumpOffloadCountersV1(root,{out:2,fellBack:1},"deadline");bumpOffloadCountersV1(root,{fellBack:1},"operation-lost");
  const offload=(await readFleetOffloadV1({root,environment:{SEMIO_UNIT_CACHE_ROOT:unit},language:"en",now:()=>now})).offload!;
  expect([offload.local,offload.fleet,offload.builds,offload.out,offload.fellBack,offload.reasons.deadline,offload.reasons["operation-lost"]]).toEqual([1,2,[{pid:process.ppid,local:1,fleet:2}],2,2,1,1]);
  expect(offload.spool,"an empty spool is depth zero").toMatchObject({depth:0});expect(offload.spool!.bound).toBeGreaterThanOrEqual(4096);
  const up=join(unit,"fl","up");mkdirSync(up,{recursive:true});for(const name of ["a.json","b.json","offer-c.json"])writeFileSync(join(up,name),"{}");writeFileSync(join(up,"note.tmp"),"x");
  const queued=(await readFleetOffloadV1({root,environment:{SEMIO_UNIT_CACHE_ROOT:unit},language:"en",now:()=>now})).offload!;
  expect(queued.spool,"the depth of the upload spool of the unit cache root, in jobs").toMatchObject({depth:3});
  expect(validateFleetFactsV1({version:1,atMs:now,workspace:root,offload:queued,sources:[{id:"offload",ok:true,milliseconds:1}]})).toEqual([]);
  expect(fleetTextV1("en","offload.spool",{depth:3,bound:4096})).toContain("3 units");expect(fleetTextV1("de","offload.spool",{depth:3,bound:4096})).toContain("3 Einheiten");
  expect(validateFleetFactsV1({version:1,atMs:now,workspace:root,offload,sources:[{id:"offload",ok:true,milliseconds:1}]})).toEqual([]);
  const home=join(root,"home"),store=join(home,".cache","semio","cas"),digest="a".repeat(64);
  mkdirSync(join(store,"v1"),{recursive:true});mkdirSync(join(casObjectPathV1(store,digest),".."),{recursive:true});writeFileSync(casObjectPathV1(store,digest),"0123456789");
  writeFileSync(join(store,"v1","usage.json"),JSON.stringify({version:1,bytes:12345,atMs:now-1000}));
  await writeCasCensusV1(store,{version:1,atMs:now-500,objects:1,bytes:10,classes:{pinned:{objects:0,bytes:0},held:{objects:0,bytes:0},leased:{objects:1,bytes:10},linked:{objects:0,bytes:0},expired:{objects:0,bytes:0},young:{objects:0,bytes:0},unreferenced:{objects:0,bytes:0}},holders:[]});
  const cas=(await readFleetCasV1({root,environment:{HOME:home},language:"en",now:()=>now})).cas!;
  expect([cas.root,cas.lastCollection,cas.leases]).toEqual([store,{atMs:now-1000,bytes:12345},{leased:1,expired:0,leasedBytes:10,expiredBytes:0}]);
  expect([cas.highWatermarkBytes,cas.lowWatermarkBytes]).toEqual([Math.floor(cas.effectiveCapBytes*0.9),Math.floor(cas.effectiveCapBytes*0.75)]);
  expect(validateFleetFactsV1({version:1,atMs:now,workspace:root,cas,sources:[{id:"cas",ok:true,milliseconds:1}]})).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

const NOW=1_793_000_000_000;
const alarmOf=(action:"suspend"|"cancel"|"report",text:{en:string;de:string})=>({version:1,atMs:NOW-4000,observed:false,level:"danger",action,reason:"danger",id:"p1",pid:4242,kind:"cargo",owner:"agent-7",megabytes:3100,host:{availableMegabytes:600,guardMegabytes:2048,dangerMegabytes:1024,swapOutMegabytesPerSecond:30,pressure:"critical",headroomMegabytes:null,headroomGuardMegabytes:4096,headroomDangerMegabytes:2048},text});
const stateOf=(over:Record<string,unknown>={},host:Record<string,unknown>={})=>({version:1,atMs:NOW-5000,pid:77,mode:"enforce",code:"c0de",host:{totalMegabytes:16384,availableMegabytes:7000,swapUsedMegabytes:100,swapOutMegabytesPerSecond:0,compressedMegabytes:900,pressure:"normal",swapFreeMegabytes:null,swapVolumeFreeMegabytes:null,...host},level:"calm",hold:false,guardMegabytes:2048,dangerMegabytes:1024,resumeMegabytes:3072,swapRoomMegabytes:null,headroomMegabytes:null,headroomGuardMegabytes:4096,headroomDangerMegabytes:2048,subjects:{count:2,megabytes:2500,byKind:{cargo:{count:2,megabytes:2500}}},suspended:[],counters:{suspended:0,resumed:0,cancelled:0,ticks:50},lastAlarms:[],overhead:{tickMillisecondsP50:2,tickMillisecondsP95:4.5,cpuBasisPoints:60,residentMegabytes:41},...over});
const memoryOf=(origin:string,value:unknown,at=NOW)=>workerMemoryOfV1(origin,value as never,at);
const workerRow=(origin:string,liveness:"ready"|"working"|"offline"="ready")=>({origin,platform:"macos",liveness,recorded:"running",stage:"tools",stageIndex:1,stageCount:5,attempts:1,recordAgeSeconds:3,heartbeatAgeSeconds:2,refusal:null,fault:null});
const metricLabelOf=(id:string,language:"en"|"de"="en"):string=>(METRICS_CATALOGUE_V1.find(row=>row.id===id)!.label[language]);
const memoryFacts=(origins:Record<string,unknown>,local:unknown=null,cancelled:Record<string,number>={}):FleetFactsV1=>({version:1,atMs:NOW,workspace:"/w",sources:[],rates:{windowsSeconds:[900,3600,86400],origins:Object.fromEntries(Object.entries(cancelled).map(([origin,count])=>[origin,{"warden.cancelled":[count,count,count]}]))},workers:{offlineSeconds:600,rows:Object.keys(origins).map(origin=>workerRow(origin))},memory:{local:local as never,origins:origins as never}});
const ids=(facts:FleetFactsV1,language:FleetLanguageV1="en")=>summarizeFleetV1(facts,language).findings.map(row=>`${row.id}:${row.severity}:${row.subject}`);

test("worker memory: a calm record is shown per worker and raises no finding, the absent record, a missing file and a stale record raise worker-warden-absent",()=>{
 const facts=memoryFacts({calm:memoryOf("calm",stateOf()),none:null,off:memoryOf("off",{version:1,atMs:NOW-1000,absent:true}),old:memoryOf("old",stateOf({atMs:NOW-61_000}))});
 expect(validateFleetFactsV1(facts)).toEqual([]);
 const report=summarizeFleetV1(facts,"en");
 expect(validateFleetReportV1(report)).toEqual([]);
 expect(ids(facts)).toEqual(["worker-warden-absent:warn:none","worker-warden-absent:warn:off","worker-warden-absent:warn:old"]);
 const rows=report.workers!.rows as any[],calm=rows.find(row=>row.origin==="calm").memory;
 expect([calm.absent,calm.ageSeconds,calm.mode,calm.level,calm.availableMegabytes,calm.totalMegabytes,calm.swapUsedMegabytes,calm.swapOutMegabytesPerSecond,calm.compressedMegabytes,calm.pressure,calm.subjects,calm.subjectMegabytes,calm.suspended,calm.counters,calm.lastAlarm,calm.overhead]).toEqual([false,5,"enforce","calm",7000,16384,100,0,900,"normal",2,2500,0,{suspended:0,resumed:0,cancelled:0},null,{tickMillisecondsP95:4.5,cpuBasisPoints:60,residentMegabytes:41}]);
 expect(rows.find(row=>row.origin==="none").memory).toBeNull();
 expect(report.findings.find(row=>row.subject==="none")!.text).toBe("worker none lives but its warden is not visible: no memory record");
 expect(report.findings.find(row=>row.subject==="off")!.text).toContain("its warden writes no state");
 expect(report.findings.find(row=>row.subject==="old")!.text).toContain("last record 61 s old");
 expect(ids({...facts,workers:{offlineSeconds:600,rows:[workerRow("none","offline")]}})).toEqual(["worker-offline-down:warn:none","workers-missing:warn:fleet"]);
 expect(ids({...facts,memory:undefined})).toEqual([]);
 expect(ids({...facts,sources:[{id:"memory",ok:false,milliseconds:5000,error:"reader timed out"}]})).toEqual([
  "source-failed:warn:memory","worker-warden-absent:warn:off","worker-warden-absent:warn:old",
 ]);
 const lines=formatFleetReportV1("en",report);
 expect(lines).toContain("  calm macos: ready, stage tools (1/5), attempt 1, record 3 s, machine 2 s; memory free 7000 MB, swap 100 MB, compressed 900 MB, calm (enforce), interventions s/r/c 0/0/0");
 expect(lines).toContain("  none macos: ready, stage tools (1/5), attempt 1, record 3 s, machine 2 s; memory -");
 expect(lines.some(line=>line.includes("memory no warden record"))).toBe(true);
 expect(lines.some(line=>line.includes("memory last record 61 s old"))).toBe(true);
});

test("worker memory: guard warns, danger with a cancel alarm alerts and names the process, owner and action of the last alarm in the chosen language",()=>{
 const guard=stateOf({level:"guard",lastAlarms:[],counters:{suspended:0,resumed:0,cancelled:0,ticks:9}},{availableMegabytes:1500,pressure:"warn"});
 const danger=stateOf({level:"danger",counters:{suspended:2,resumed:1,cancelled:1,ticks:90},lastAlarms:[alarmOf("suspend",{en:"old en",de:"old de"}),alarmOf("cancel",{en:"cancelled cargo pid 4242 of agent-7 (3100 MB)",de:"cargo PID 4242 von agent-7 abgebrochen (3100 MB)"})]},{availableMegabytes:600,pressure:"critical",swapUsedMegabytes:null});
 const facts=memoryFacts({g:memoryOf("g",guard),d:memoryOf("d",danger)},null,{d:1});
 expect(ids(facts)).toEqual(["worker-memory-tight:alert:d","worker-warden-intervened:alert:d","worker-memory-tight:warn:g"]);
 const en=summarizeFleetV1(facts,"en").findings,de=summarizeFleetV1(facts,"de").findings;
 expect(en.find(row=>row.id==="worker-memory-tight"&&row.subject==="g")!.text).toBe("worker g is at memory level guard: 1500 MB available (guard 2048 MB, danger 1024 MB), swap 100 MB, pressure warn");
 expect(en.find(row=>row.id==="worker-memory-tight"&&row.subject==="d")!.text).toBe("worker d is at memory level danger: 600 MB available (guard 2048 MB, danger 1024 MB), swap ? MB, pressure critical");
 expect(en.find(row=>row.id==="worker-warden-intervened")!.text).toBe("worker d: its warden cancelled 1 operations in the last 15 min (2 suspended, 1 resumed, 1 cancelled since it started); last: cancelled cargo pid 4242 of agent-7 (3100 MB)");
 expect(de.find(row=>row.id==="worker-warden-intervened")!.text).toBe("Worker d: sein Wächter hat in den letzten 15 min 1 Vorgänge abgebrochen (2 angehalten, 1 fortgesetzt, 1 abgebrochen seit dem Start); zuletzt: cargo PID 4242 von agent-7 abgebrochen (3100 MB)");
 expect(de.find(row=>row.id==="worker-memory-tight"&&row.subject==="d")!.text).toBe("Worker d ist auf Speicherstufe Gefahr: 600 MB verfügbar (Wache 2048 MB, Gefahr 1024 MB), Swap ? MB, Druck critical");
 const suspendedOnly=memoryFacts({s:memoryOf("s",stateOf({counters:{suspended:1,resumed:1,cancelled:0,ticks:3},lastAlarms:[alarmOf("suspend",{en:"suspended x",de:"x angehalten"})]}))});
 expect(ids(suspendedOnly),"counters since the start alone are history, not a fault").toEqual([]);
 expect(formatFleetReportV1("de",summarizeFleetV1(suspendedOnly,"de")).some(line=>line.includes("Speicher frei 7000 MB, Swap 100 MB, komprimiert 900 MB, ruhig (eingreifend), Eingriffe a/f/b 1/1/0"))).toBe(true);
});

test("worker memory: observe mode, high swap and a heavy warden are findings of their own, and a local warden of an origin without a worker row is judged too",()=>{
 const observe=stateOf({mode:"observe"},{swapUsedMegabytes:4096}),heavy=stateOf({overhead:{tickMillisecondsP50:3,tickMillisecondsP95:12.4,cpuBasisPoints:501,residentMegabytes:60.6}},{swapUsedMegabytes:4097});
 const facts=memoryFacts({o:memoryOf("o",observe),h:memoryOf("h",heavy)},memoryOf("coordinator",stateOf({level:"guard"},{availableMegabytes:1800})));
 expect(ids(facts)).toEqual(["worker-memory-tight:warn:coordinator","worker-swap-high:warn:h","worker-warden-overhead:warn:h","worker-warden-observing:info:o"]);
 const en=summarizeFleetV1(facts,"en"),de=summarizeFleetV1(facts,"de");
 expect(en.findings.find(row=>row.id==="worker-swap-high")!.text).toBe("worker h uses 4097 MB of swap, 25% of its 16384 MB memory");
 expect(de.findings.find(row=>row.id==="worker-warden-overhead")!.text).toBe("Worker h: sein Wächter braucht 5 % eines Kerns (Takt p95 12 ms, 61 MB resident)");
 expect(de.findings.find(row=>row.id==="worker-warden-observing")!.text).toBe("Worker o: sein Wächter beobachtet nur (Stufe ruhig); er entscheidet, handelt aber nicht");
 expect(en.memory.warden.origin).toBe("coordinator");
 expect(formatFleetReportV1("en",en).some(line=>line.startsWith("Warden coordinator: guard (enforce), free 1800 MB, swap 100 MB (out 0 MB/s), compressed 900 MB, pressure normal"))).toBe(true);
 expect(formatFleetReportV1("de",de).some(line=>line.startsWith("Wächter coordinator: Wache (eingreifend), frei 1800 MB"))).toBe(true);
 expect(validateFleetReportV1(en)).toEqual([]);expect(validateFleetReportV1(de)).toEqual([]);
});

test("the memory reader lists the origins of the store, reads memory.json bounded and tolerant and never throws on a missing, half-written, invalid or oversized file",async()=>{
 const root=mkdtempSync(join(tmpdir(),"fleet-memory-")),store=join(root,"store"),origins=join(store,"v1","origins"),{readFleetMemoryV1}=await import("../📥️readers/🟦️.ts");
 try{
  requireHostWardenV1("State",stateOf());requireHostWardenV1("Mirror",{version:1,atMs:NOW,absent:true});
  for(const name of ["fresh","absent","invalid","half","big","missing","observing"])mkdirSync(join(origins,name),{recursive:true});
  const full=JSON.stringify(stateOf({level:"guard"},{availableMegabytes:1500}));
  writeFileSync(join(origins,"fresh","memory.json"),full);
  writeFileSync(join(origins,"absent","memory.json"),JSON.stringify({version:1,atMs:NOW-9000,absent:true}));
  writeFileSync(join(origins,"invalid","memory.json"),JSON.stringify({...stateOf(),extra:1}));
  writeFileSync(join(origins,"half","memory.json"),full.slice(0,full.length>>1));
  writeFileSync(join(origins,"big","memory.json"),JSON.stringify(stateOf({code:"x".repeat(300_000)})));
  writeFileSync(join(origins,"observing","memory.json"),JSON.stringify(stateOf({mode:"observe"})));
  writeFileSync(join(origins,"stray.json"),"{}");
  await storeGateV1.settle(store);
  const result=await readFleetMemoryV1({root,environment:{SEMIO_FLEET_STORE_ROOT:store,SEMIO_FLEET_ORIGIN:"nobody"} as NodeJS.ProcessEnv,language:"en",now:()=>NOW}),memory=result.memory!;
  expect(Object.keys(memory.origins)).toEqual(["absent","big","fresh","half","invalid","missing","observing"]);
  expect(memory.origins.fresh).toMatchObject({origin:"fresh",absent:false,level:"guard",availableMegabytes:1500,ageSeconds:5});
  expect(memory.origins.absent).toMatchObject({absent:true,ageSeconds:9,level:null,counters:null});
  for(const name of ["invalid","half","big","missing"])expect(memory.origins[name],name).toBeNull();
  expect(memory.origins.observing!.mode).toBe("observe");
  expect(validateFleetFactsV1({version:1,atMs:NOW,workspace:root,memory,sources:[{id:"memory",ok:true,milliseconds:1}]})).toEqual([]);
  await storeGateV1.settle(join(root,"nope"));
  await expect(readFleetMemoryV1({root,environment:{SEMIO_FLEET_STORE_ROOT:join(root,"nope")} as NodeJS.ProcessEnv,language:"en",now:()=>NOW})).rejects.toThrow(storeGateV1.text(join(root,"nope"))!.en);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the newest alarm of a state is the last alarm, whatever the order of the list",()=>{
 const state=stateOf({counters:{suspended:1,resumed:0,cancelled:1,ticks:3},lastAlarms:[alarmOf("cancel",{en:"newest",de:"neu"}),{...alarmOf("suspend",{en:"older",de:"älter"}),atMs:NOW-9000}]});
 expect(memoryOf("x",state)!.lastAlarm).toMatchObject({action:"cancel",text:{en:"newest",de:"neu"},kind:"cargo",pid:4242,owner:"agent-7",megabytes:3100});
 expect(memoryOf("x",null)).toBeNull();
});

test("the tree difference counts every path whose state differs once, from the lines only one side shows",()=>{
 expect(treeDifferenceV1([],[])).toEqual({files:0,onlyThere:0,onlyHere:0});
 expect(treeDifferenceV1([" M a/x.rs"," M b/y.rs"],[" M b/y.rs"," D c/z.rs"])).toEqual({files:3,onlyThere:1,onlyHere:1});
 expect(treeDifferenceV1([" M a/x.rs"],[" D a/x.rs"])).toEqual({files:1,onlyThere:0,onlyHere:0});
});

test("a worker row shows how its tree differs from the coordinator in both languages, or that it is the same, stale or not comparable, and the tree keeps the closed schema",()=>{
 const tree=(extra:Record<string,unknown>)=>({reference:"g1-server",files:0,onlyThere:0,onlyHere:0,stale:false,verdict:"ok",...extra});
 const facts=(rows:Record<string,unknown>[]):FleetFactsV1=>({version:1,atMs:NOW,workspace:"/w",sources:[],workers:{offlineSeconds:600,rows:rows as never}});
 const recent={hours:12,ok:0,failed:1,stalled:28,timedOut:0,seconds:12_060};
 const rows=[{...workerRow("same"),tree:tree({}),recent},{...workerRow("apart"),tree:tree({files:8,onlyThere:8,stale:true,verdict:"lagging"})},{...workerRow("blind"),tree:null},{...workerRow("plain")},{...workerRow("gone"),tree:tree({files:4809,onlyThere:2757,onlyHere:2052,verdict:"stale"})}];
 const english=formatFleetReportV1("en",summarizeFleetV1(facts(rows),"en")),german=formatFleetReportV1("de",summarizeFleetV1(facts(rows),"de"));
 expect(english.find(line=>line.includes("same macos"))).toContain(", tree same as g1-server");
 expect(english.find(line=>line.includes("apart macos"))).toContain(", tree differs from g1-server by 8 file(s) (8 only here at the worker, 0 only at g1-server), replica says lagging, edits in flight, its view is still being refreshed");
 expect(english.find(line=>line.includes("blind macos"))).toContain(", tree not comparable (no readable view)");
 expect(english.find(line=>line.includes("plain macos"))).not.toContain("tree");
 expect(english.find(line=>line.includes("gone macos"))).toContain(", tree not compared: the replica's attestation is old, so its view (4809 differing line(s)) no longer describes the worker's tree");
 expect(english.find(line=>line.includes("gone macos"))).not.toContain("only here at the worker");
 expect(german.find(line=>line.includes("gone macos"))).toContain(", Baum nicht verglichen: der Nachweis der Replika ist alt");
 expect(english.find(line=>line.includes("same macos"))).toContain(", last 12 h in this stage: 1 failed, 28 stopped as stalled (3.4 h run)");
 expect(german.find(line=>line.includes("same macos"))).toContain(", letzte 12 h in dieser Stufe: 1 fehlgeschlagen, 28 als stillstehend beendet (");
 expect(english.find(line=>line.includes("plain macos"))).not.toContain("last 12 h");
 expect(german.find(line=>line.includes("apart macos"))).toContain(", Baum weicht von g1-server um 8 Datei(en) ab");
 expect(validateFleetReportV1(plain(summarizeFleetV1(facts(rows),"en")))).toEqual([]);
});

test("the worker tree reader compares the views the replicas publish: equal views are the same tree, differing lines are counted per path, a torn view is not comparable, and a machine outside the store gives nothing",async()=>{
 const root=mkdtempSync(join(tmpdir(),"fleet-tree-")),store=join(root,"store");
 try{
  const attestation=(origin:string,text:string|null)=>({version:1,originId:origin,groupId:"g1",platform:"macos",wallMs:NOW,hlc:`${NOW}-000000-${origin}`,sync:true,code:"0".repeat(64),cursors:{[origin]:{segment:1,bytes:1}},files:3,manifest:"1".repeat(64),head:null,indexTree:null,view:text===null?null:{staged:0,modified:text.split("\n").length,deleted:0,untracked:0,digest:createHash("sha256").update(text).digest("hex")},guards:null,latency:{publishMs:{p50:null,p95:null},applyMs:{p50:1,p95:1},samples:{publish:0,apply:1},tiers:{hot:{passes:1,lastMs:1,dutyPercent:1},sweep:{passes:1,lastMs:1,dutyPercent:1},file:{passes:1,lastMs:1,dutyPercent:1},walk:{passes:0,lastMs:null,dutyPercent:null},view:{passes:1,lastMs:1,dutyPercent:1}}},queue:{incoming:0}});
  const put=(origin:string,text:string|null,file:string|null=text)=>{const directory=join(store,"v1","origins",origin);mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"attest.json"),JSON.stringify(attestation(origin,text)));if(file!==null)writeFileSync(join(directory,"view.txt"),file);};
  const {reference,equal,target,unavailable,referenceLines,targetLines,missingLines,difference,scope}=treeScope;
  put(reference,referenceLines);put(equal,referenceLines);put(target,targetLines);put(unavailable,missingLines,null);
  const context=(origin:string|undefined)=>({root,environment:{...(origin===undefined?{}:{SEMIO_FLEET_ORIGIN:origin})} as NodeJS.ProcessEnv,language:"en" as const,now:()=>NOW});
  const found=(await readWorkerTreesV1(store,context(reference)))!;
  const {viewDiffV1,fleetReportV1}=await import("../../../../🤝️shared-worktree/🩺️attest/🟦️.ts");
  const legacyView=await viewDiffV1(store,reference),legacyReport=await fleetReportV1(store,NOW);
  const verdict=(origin:string)=>legacyReport.rows.find(row=>row.originId===origin)!.verdict;
  expect(found.get(equal)).toEqual({reference,files:0,onlyThere:0,onlyHere:0,stale:false,verdict:verdict(equal)});
  expect(found.get(target)).toEqual({reference,...difference,stale:false,verdict:verdict(target)});
  expect(legacyView.differing.map(row=>({origin:row.originId,...treeDifferenceV1(row.onlyThere,row.onlyHere)}))).toEqual([{origin:target,...difference}]);
  expect(legacyView.unavailable).toEqual([unavailable]);
  expect(found.get(unavailable)).toBeNull();
  expect(found.has(reference)).toBe(false);
  mkdirSync(join(store,"v1","origins",unavailable,"view.txt"));
  const scoped=await readWorkerTreesV1(store,{...context(reference),origin:target});
  expect([...scoped!.keys()]).toEqual(scope);
  expect(scoped!.get(target)).toEqual(found.get(target));
  expect(validator("WorkerRow/properties/tree")(scoped!.get(target))).toBe(true);
  const controller=new AbortController();controller.abort();
  expect(await readWorkerTreesV1(store,{...context(reference),origin:target,signal:controller.signal})).toBeUndefined();
  expect(await readWorkerTreesV1(store,context("g1-unknown"))).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("an offline worker is an alert from the alert age on, with the cause class and the action in both languages, and the fleet says how many workers it expects and who is missing",async()=>{
 const gone=(origin:string,age:number,extra:Record<string,unknown>={})=>({...workerRow(origin,"offline"),recordAgeSeconds:age,heartbeatAgeSeconds:age,...extra}),danger={...memoryOf("g1-m16",stateOf({level:"danger",hold:true,lastAlarms:[],counters:{suspended:1,resumed:0,cancelled:0,ticks:9}},{availableMegabytes:900,pressure:"critical"}))};
 const facts={...memoryFacts({"g1-m16":danger}),workers:{offlineSeconds:600,rows:[gone("g1-m01",21736,{access:"waiting-for-consent"}),gone("g1-m16",16454),gone("g1-m17",3),workerRow("g1-m03"),workerRow("g1-m04","working"),{...workerRow("g1-m09","ready"),liveness:"absent" as const,recorded:null,recordAgeSeconds:null,heartbeatAgeSeconds:null}]}} as unknown as FleetFactsV1;
 const shown=(value:FleetFactsV1)=>ids(value).filter(id=>/^(worker-offline|workers-missing|worker-absent)/u.test(id));
 expect(shown(facts)).toEqual(["worker-offline-consent:alert:g1-m01","worker-offline-memory:alert:g1-m16","workers-missing:alert:fleet","worker-offline-down:warn:g1-m17","worker-absent:info:g1-m09"]);
 const english=summarizeFleetV1(facts,"en").findings,german=summarizeFleetV1(facts,"de").findings;
 expect(english.find(row=>row.id==="workers-missing")!.text).toBe("the fleet expects 5 workers but only 2 are present; missing: g1-m01, g1-m16, g1-m17");
 expect(german.find(row=>row.id==="workers-missing")!.text).toBe("die Flotte erwartet 5 Worker, aber nur 2 sind da; es fehlen: g1-m01, g1-m16, g1-m17");
 expect(english.find(row=>row.id==="worker-offline-consent")!.text).toBe("worker g1-m01 showed no sign of life for 6.0 h (last record: running, stage tools); its replica cannot read the worktree: the operating system consent is missing or was denied. Action: log in on the machine and click Allow for the Documents folder, then run `repo preflight` there");
 expect(german.find(row=>row.id==="worker-offline-memory")!.text).toContain("Maßnahme: andere Anwendungen");
 expect(english.find(row=>row.id==="worker-offline-down")!.text).toContain("Action: check power, network and the login session");
 expect(validateFleetReportV1(plain(summarizeFleetV1(facts,"en")))).toEqual([]);
 expect(shown({...facts,workers:{offlineSeconds:600,rows:[gone("g1-m17",899)]}})).toEqual(["worker-offline-down:warn:g1-m17","workers-missing:warn:fleet"]);
 expect(shown({...facts,workers:{offlineSeconds:600,rows:[gone("g1-m17",900)]}})).toEqual(["worker-offline-down:alert:g1-m17","workers-missing:alert:fleet"]);
});

test("the access reader names the workers whose replica waits for the operating system consent or was denied it, and nothing without records",async()=>{
 const root=mkdtempSync(join(tmpdir(),"fleet-access-"));
 try{
  expect((await readWorkerAccessV1(root,["g1-m01","g1-m02","g1-absent"])).size).toBe(0);
  const {writeAccessV1}=await import("../../../../🤝️shared-worktree/🔐️access/🟦️.ts");
  for(const [originId,state] of [["g1-m01","waiting-for-consent"],["g1-m02","denied"]] as const)await writeAccessV1(root,{version:1,originId,state,wallMs:NOW,worktree:"/w",platform:"darwin",error:state==="denied"?"EPERM":"no answer"});
  expect([...(await readWorkerAccessV1(root,["g1-m01","g1-m02","g1-absent"]))].sort()).toEqual([["g1-m01","waiting-for-consent"],["g1-m02","denied"]]);
  expect([...(await readWorkerAccessV1(root,["g1-m02"]))]).toEqual([["g1-m02","denied"]]);
  expect((await readWorkerAccessV1(root,["g1-m02"],AbortSignal.abort())).size).toBe(0);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a worker row names the mapping grant queue of its graph read, in both languages: who waits, for what step, the lease queue head and the finished tallies",async()=>{
 const root=mkdtempSync(join(tmpdir(),"fleet-mapping-")),file=join(root,"slice-memory.json"),now=Date.now();
 try{
  const queue={waiting:[{kind:"shared",step:"grant",waitedMilliseconds:61000},{kind:"shared",step:"slot",waitedMilliseconds:2000}],holders:{shared:1,exclusive:0,exclusiveHeldMilliseconds:0},ownerSlots:{retained:3,waiting:0,queued:0,maximum:32},head:{holderKind:"exclusive",holderPid:4242,holderCommand:"cargo build",holderSeconds:75,position:2,queued:3,ageMilliseconds:100},granted:{shared:{count:12,waitedMilliseconds:90000,maximumMilliseconds:61000},exclusive:{count:1,waitedMilliseconds:500,maximumMilliseconds:500}},exclusiveHeld:{count:1,waitedMilliseconds:7000,maximumMilliseconds:7000}};
  writeFileSync(file,JSON.stringify({sources:{owners:{taken:33,presence:{mappingQueue:queue}}}}));
  const mapping=(await readWorkerMappingV1(file,now,262144,600))!;
  expect(mapping).toMatchObject({taken:33,waiting:2,step:"grant",longestWaitedSeconds:61,holderKind:"exclusive",holderPid:4242,holderSeconds:75,queued:3,sharedGrants:12,sharedWaitedSeconds:90,sharedLongestSeconds:61,exclusiveHeldSeconds:7});
  expect(await readWorkerMappingV1(file,now+620000,262144,600),"a report older than the freshness bound says nothing").toBeUndefined();
  expect(await readWorkerMappingV1(file,now,10,600),"an oversized report says nothing").toBeUndefined();
  writeFileSync(file,"{torn");expect(await readWorkerMappingV1(file,now,262144,600)).toBeUndefined();
  writeFileSync(file,JSON.stringify({sources:{owners:{taken:1,presence:{}}}}));expect(await readWorkerMappingV1(file,now,262144,600),"an older worker code publishes no queue").toBeUndefined();
  const base=cases[0]!,fact=plain(base.facts) as unknown as FleetFactsV1,row={origin:"g1-m10",platform:"macos",liveness:"working",recorded:"running",stage:"workspace",stageIndex:5,stageCount:5,attempts:3,recordAgeSeconds:2,heartbeatAgeSeconds:1,refusal:null,fault:null,mapping};
  const facts={...fact,workers:{offlineSeconds:600,rows:[row,{...row,origin:"g1-m11",mapping:{...mapping,waiting:0,step:null,holderKind:null,holderPid:null,holderCommand:null,holderSeconds:null,queued:null}}]}} as unknown as FleetFactsV1;
  expect(validator("Facts")(facts),JSON.stringify(validator("Facts").errors?.[0])).toBe(true);
  const report=summarizeFleetV1(facts,"en");expect(validator("Report")(report),JSON.stringify(validator("Report").errors?.[0])).toBe(true);
  const english=formatFleetReportV1("en",report,40).filter(line=>line.includes("g1-m1")),german=formatFleetReportV1("de",summarizeFleetV1(facts,"de"),40).filter(line=>line.includes("g1-m1"));
  expect(english[0]).toContain("mapping grant: 2 waiting for the lease grant, longest 61 s");
  expect(english[0]).toContain("head of the lease queue: exclusive holder, process 4242 (cargo build) for 75 s, 3 queued");
  expect(english[1]).toContain("mapping grant: nobody waiting (12 shared grants waited");
  expect(german[0]).toContain("Zuordnungs-Grant: 2 warten auf Lease-Zuteilung");expect(german[0]).toContain("exklusiver Halter, Prozess 4242");
  expect(english.join("\n")).not.toMatch(/\{[a-zA-Z]+\}/u);expect(german.join("\n")).not.toMatch(/\{[a-zA-Z]+\}/u);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("fleet status shows the host name state per origin: ok, duplicate (naming the others), named as another origin and unknown, with a bilingual hint, equal to the Python oracle",async()=>{
 const root=mkdtempSync(join(tmpdir(),"fleet-hostname-")),now=Date.now();
 const publish=(origin:string,hostLabel:string|null)=>{mkdirSync(join(root,"v1","origins",origin),{recursive:true});writeFileSync(join(root,"v1","origins",origin,"addresses.json"),JSON.stringify({version:1,origin,name:`semio-${origin}`,hostLabel,advertise:{enabled:false,duplicates:[],namedAs:null},addresses:[],observedAtMs:now,ttlMs:300000,generation:1}));};
 try{
  publish("g1-m01","ueli-mac-01");publish("g1-m08","uelis-mac-mini");publish("g1-m10","uelis-mac-mini");mkdirSync(join(root,"v1","origins","g1-m13"),{recursive:true});writeFileSync(join(root,"v1","origins","g1-m13","addresses.json"),JSON.stringify({version:1,origin:"g1-m13",hostLabel:"uelis-mac-mini-2"}));publish("g1-server","semio-g1-m08");publish("g1-m15",null);
  const found=await readFleetHostNamesV1(root,["g1-m01","g1-m08","g1-m10","g1-m13","g1-m15","g1-m16","g1-server"]);
  expect(Object.fromEntries(found)).toEqual({
   "g1-m01":{state:"ok",label:"ueli-mac-01",others:[]},
   "g1-m08":{state:"duplicate",label:"uelis-mac-mini",others:["g1-m10","g1-m13"]},
   "g1-m10":{state:"duplicate",label:"uelis-mac-mini",others:["g1-m08","g1-m13"]},
   "g1-m13":{state:"duplicate",label:"uelis-mac-mini-2",others:["g1-m08","g1-m10"]},
   "g1-m15":{state:"unknown",label:null,others:[]},
   "g1-m16":{state:"unknown",label:null,others:[]},
   "g1-server":{state:"named-as",label:"semio-g1-m08",others:["g1-m08"]}});
  const base=plain(cases[0]!.facts) as unknown as FleetFactsV1,rows=["g1-m01","g1-m08","g1-m15","g1-server"].map(origin=>({...workerRow(origin),hostName:found.get(origin)!}));
  const facts={...base,workers:{offlineSeconds:600,rows}} as unknown as FleetFactsV1;
  expect(validator("Facts")(facts),JSON.stringify(validator("Facts").errors?.[0])).toBe(true);
  const english=summarizeFleetV1(facts,"en"),german=summarizeFleetV1(facts,"de");
  expect(validator("Report")(english),JSON.stringify(validator("Report").errors?.[0])).toBe(true);
  expect(english.findings.filter(row=>row.id.startsWith("worker-host-name")).map(row=>`${row.id}:${row.severity}:${row.subject}`)).toEqual(["worker-host-name-duplicate:warn:g1-m08","worker-host-name-named-as:warn:g1-server"]);
  expect(english.findings.find(row=>row.subject==="g1-m08"&&row.id==="worker-host-name-duplicate")!.text).toBe("worker g1-m08: its host name uelis-mac-mini is also carried by g1-m10, g1-m13; run `repo fleet hostname apply` on that machine");
  expect(german.findings.find(row=>row.id==="worker-host-name-named-as")!.text).toBe("Worker g1-server: sein Rechnername semio-g1-m08 ist der Name von g1-m08; auf dieser Maschine `repo fleet hostname apply` ausführen");
  const lines=formatFleetReportV1("en",english,40);
  expect(lines.find(line=>line.startsWith("  g1-m01 "))).toContain(", host name ok (ueli-mac-01)");
  expect(lines.find(line=>line.startsWith("  g1-m08 "))).toContain(", host name uelis-mac-mini is also on g1-m10, g1-m13: run `repo fleet hostname apply` on this machine");
  expect(lines.find(line=>line.startsWith("  g1-m15 "))).toContain(", host name unknown (nothing published yet)");
  expect(lines.find(line=>line.startsWith("  g1-server "))).toContain(", host name semio-g1-m08 belongs to g1-m08: run `repo fleet hostname apply` on this machine");
  const german2=formatFleetReportV1("de",german,40);
  expect(german2.find(line=>line.startsWith("  g1-m08 "))).toContain(", Rechnername uelis-mac-mini liegt auch auf g1-m10, g1-m13: auf dieser Maschine `repo fleet hostname apply` ausführen");
  expect(english.workers!.rows.find((row:{origin:string})=>row.origin==="g1-server")).toMatchObject({hostName:{state:"named-as",others:["g1-m08"]}});
  expect(lines.join("\n")).not.toMatch(/\{[a-zA-Z]+\}/u);
  const file=join(root,"facts.json");writeFileSync(file,JSON.stringify(facts));
  for(const language of ["en","de"] as const){
   expect(JSON.parse(runOracle(["summarize",file,language])).findings).toEqual(plain((language==="en"?english:german).findings));
  }
 }finally{rmSync(root,{recursive:true,force:true});}
},300000);

test("fleet status groups sidecar crash loops by role and refusal into one alert naming every affected worker and the likely fix, a stale readiness beat of a crash-looping worker included, fresh publications only, in both languages, equal to the Python oracle",async()=>{
 const root=mkdtempSync(join(tmpdir(),"fleet-crashes-")),now=Date.now();
 const publish=(origin:string,body:unknown)=>{mkdirSync(join(root,"v1","origins",origin),{recursive:true});writeFileSync(join(root,"v1","origins",origin,"sidecar-crashes.json"),JSON.stringify(body));};
 try{
  const loop={role:"cache",crashes:4,code:1,seconds:300,refusal:"invalid native-build.storage.image-not-mounted-writer-refused"};
  const policy={role:"agent",crashes:20,code:1,seconds:300,refusal:"Closed remote execution policy required: /server/refusalScopes/attaches is not allowed"};
  publish("g1-m01",{version:1,atMs:now-1000,loops:[loop]});publish("g1-m02",{version:1,atMs:now,loops:[policy]});publish("g1-m03",{version:1,atMs:now,loops:[policy]});publish("g1-m08",{version:1,atMs:now-3600000,loops:[loop]});publish("g1-m10",{version:1,atMs:now,loops:[]});publish("g1-m13",{version:1,atMs:now,loops:[{role:"Bad Role",crashes:3,code:1,seconds:15,refusal:""},{role:"spool",crashes:3,code:2,seconds:60,refusal:""}]});
  const found=await readFleetSidecarCrashesV1(root,["g1-m01","g1-m02","g1-m03","g1-m08","g1-m10","g1-m13","g1-m15"],now);
  expect(Object.fromEntries(found)).toEqual({"g1-m01":[loop],"g1-m02":[policy],"g1-m03":[policy],"g1-m13":[{role:"spool",crashes:3,code:2,seconds:60,refusal:""}]});
  const base=plain(cases[0]!.facts) as unknown as FleetFactsV1,rows=["g1-m01","g1-m02","g1-m03","g1-m08","g1-m13"].map(origin=>({...workerRow(origin),...origin==="g1-m03"?{liveness:"silent",recordAgeSeconds:4800}:{},...found.has(origin)?{crashLoops:found.get(origin)!}:{}}));
  const facts={...base,workers:{offlineSeconds:600,rows}} as unknown as FleetFactsV1;
  expect(validator("Facts")(facts),JSON.stringify(validator("Facts").errors?.[0])).toBe(true);
  const english=summarizeFleetV1(facts,"en"),german=summarizeFleetV1(facts,"de");
  expect(validator("Report")(english),JSON.stringify(validator("Report").errors?.[0])).toBe(true);
  const crash=(report:typeof english)=>report.findings.filter(row=>row.id==="worker-sidecar-crashloop").map(row=>`${row.severity}:${row.subject}`);
  expect(crash(english)).toEqual(["alert:agent: Closed remote execution policy required: /server/refusalScopes/attaches is not allowed","alert:cache: invalid native-build.storage.image-not-mounted-writer-refused","alert:spool: -"]);
  const grouped=english.findings.find(row=>row.id==="worker-sidecar-crashloop"&&row.subject.startsWith("agent"))!;
  expect(grouped.text).toContain("2 workers crash-loop their sidecar agent");
  expect(grouped.text).toContain("g1-m02, g1-m03");
  expect(grouped.text).toContain("an authored policy file and the schema that closes it disagree");
  expect(english.findings.find(row=>row.subject.startsWith("cache"))!.text).toContain("likely fix: the launcher refuses its own configuration");
  expect(german.findings.find(row=>row.id==="worker-sidecar-crashloop"&&row.subject.startsWith("agent"))!.text).toContain("2 Worker lassen ihren Begleitdienst agent");
  expect(english.findings.filter(row=>row.id==="worker-silent")).toEqual([]);
  const file=join(root,"facts.json");writeFileSync(file,JSON.stringify(facts));
  for(const language of ["en","de"] as const)expect(JSON.parse(runOracle(["summarize",file,language])).findings).toEqual(plain((language==="en"?english:german).findings));
 }finally{rmSync(root,{recursive:true,force:true});}
},300000);

test("repo fleet hostname apply prints the plan with the exact sudo command, asks on the terminal only, never takes --yes and runs the tool only after a yes",async()=>{
 const root=mkdtempSync(join(tmpdir(),"fleet-hostname-cli-"));
 try{
  mkdirSync(join(root,".cache","f"),{recursive:true});writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({version:1,originId:"g1-zz-test",groupId:"g1"}));
  const calls:string[]=[],questions:string[]=[],drive=async(args:string[],answer:string,interactive=true,language="en")=>{const lines:string[]=[];const code=await runFleetCliV1(root,args,{SEMIO_LANGUAGE:language},line=>lines.push(line),{hostname:{interactive,platform:"darwin",answer:async question=>{questions.push(question);return answer;},run:async(command,commandArguments)=>{calls.push([command,...commandArguments].join(" "));return 0;}}});return {code,lines};};
  const declined=await drive(["hostname","apply"],"n");
  expect(declined.code).toBe(0);
  expect(declined.lines.join("\n")).toContain("This machine is g1-zz-test. Its host name will become semio-g1-zz-test with: sudo scutil --set LocalHostName semio-g1-zz-test");
  expect(declined.lines.join("\n")).toContain("Nothing was changed.");
  expect(questions).toEqual(["Rename this machine to semio-g1-zz-test? [y/N] "]);
  expect(calls).toEqual([]);
  expect((await drive(["hostname","apply","--language","de"],"n",true,"de")).lines.join("\n")).toContain("Es wurde nichts geändert.");
  const refused:string[]=[],noTerminal=await runFleetCliV1(root,["hostname","apply"],{},line=>refused.push(line),{hostname:{interactive:false,platform:"darwin",run:async()=>{throw Error("must not run");}},refuse:text=>refused.push(text)});
  expect(noTerminal).toBe(2);expect(refused.join("\n")).toContain("needs a terminal");expect(refused.join("\n")).toContain("braucht ein Terminal");
  await expect(drive(["hostname","apply","--yes"],"y")).rejects.toThrow();
  await expect(drive(["hostname"],"y")).rejects.toThrow();
  expect(calls).toEqual([]);
  expect((await drive(["hostname","apply"],"y")).code).toBe(0);
  expect(calls).toEqual(["sudo scutil --set LocalHostName semio-g1-zz-test"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test.skipIf(!process.env.SEMIO_TEST_FLEET_READER)("native rates publish complete per-origin rings independently and preserve the fleet totals",async()=>{
 const executable=process.env.SEMIO_TEST_FLEET_READER!,output=process.env.SEMIO_TEST_FLEET_STORE_OUT;
 const base=output??mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"native-rates-")),now=nativeRates.nowMs;
 if(output!==undefined)mkdirSync(base);
 const {closeMetricsRingsV1,openMetricsRingsV1,recordSampleV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/📈️metrics/🟦️.ts");
 try{
  const dirs=join(base,"v1","origins");
  mkdirSync(join(dirs,nativeRates.absentOrigin),{recursive:true});
  for(const sample of nativeRates.samples){
   const dir=join(dirs,sample.origin,"metrics");
   const handle=openMetricsRingsV1({directory:dir,createdMs:now-120_000});
   for(let second=0;second<sample.seconds;second++)recordSampleV1(handle,now-sample.seconds*1000+second*1000+10,{"warden.cancelled":second<sample.activeSeconds?1:0,"build.units.skipped":sample.skipped});
   closeMetricsRingsV1(handle);
   writeFileSync(join(dirs,sample.origin,"ready.json"),JSON.stringify({platform:"linux",state:"running",ready:false,stage:"tools",attempts:7,updatedMs:now-2000}));
  }
  const input={root:"/w",environment:{SEMIO_FLEET_STORE_ROOT:base},language:"en" as const,now:()=>now};
  const native={...input,environment:{...input.environment,SEMIO_FLEET_NATIVE_READER:executable}};
  const expected=await readFleetRatesV1(input),pubs:Partial<FleetFactsV1>[]=[];
  const result=await readFleetRatesV1({...native,publish:rates=>pubs.push(rates)});
  expect(result).toEqual(expected);
  expect(pubs).toHaveLength(nativeRates.samples.length);
  expect(Object.keys(pubs[0]!.rates!.origins)).toHaveLength(1);
  const report=summarizeFleetV1({version:1,atMs:now,workspace:"/w",sources:[],...result},"en");
  expect(report.rates).toMatchObject(nativeRates.expected);
  const selected=filterFleetReportV1(report,"g1-c");
  expect(selected.rates?.origins).toMatchObject({"g1-c":nativeRates.expected.origins["g1-c"]});
  expect(Object.keys(selected.rates!.origins)).toEqual(["g1-c"]);
  const stdout=spawnSync(executable,["--read-fleet","rates",base,String(now)],{encoding:"utf8"});
  expect(stdout.status,stdout.stderr).toBe(0);
  const validate=validator("NativeRatesReadMessage");
  for(const message of stdout.stdout.trim().split("\n").map(line=>JSON.parse(line)))expect(validate(message),JSON.stringify(validate.errors)).toBe(true);
  const controller=new AbortController();
  await expect(readFleetRatesV1({...native,signal:controller.signal,publish:()=>controller.abort()})).rejects.toThrow();
  await expect(readFleetRatesV1({...native,environment:{...native.environment,SEMIO_FLEET_NATIVE_READER:join(base,"missing-executable")}})).rejects.toThrow();
 }finally{if(output===undefined)rmSync(base,{recursive:true,force:true});}
});

test("rates: every counter comes with trailing windows read from the metric rings of each machine, a machine without rings has none, and a past fault is no finding",async()=>{
 const base=mkdtempSync(join(tmpdir(),"fleet-rates-")),now=1_800_000_000_000;
 try{
  const {closeMetricsRingsV1,openMetricsRingsV1,recordSampleV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/📈️metrics/🟦️.ts");
  const dir=join(base,"v1","origins","a","metrics");mkdirSync(join(base,"v1","origins","b"),{recursive:true});
  const handle=openMetricsRingsV1({directory:dir,createdMs:now-120_000});
  for(let second=0;second<60;second++)recordSampleV1(handle,now-60_000+second*1000+10,{"warden.cancelled":second<10?1:0,"build.units.skipped":2});
  closeMetricsRingsV1(handle);
  await storeGateV1.settle(base);
  const found=await readFleetRatesV1({root:"/w",environment:{SEMIO_FLEET_STORE_ROOT:base},language:"en",now:()=>now,signal:new AbortController().signal});
  expect(found.rates!.windowsSeconds,"five minutes, one hour, one day").toEqual([300,3600,86400]);
  expect(Object.keys(found.rates!.origins)).toEqual(["a"]);
  expect(found.rates!.origins.a!["warden.cancelled"]).toEqual([10,10,10]);expect(found.rates!.origins.a!["build.units.skipped"]).toEqual([120,120,120]);
  await storeGateV1.settle(join(base,"absent"));
  await expect(readFleetRatesV1({root:"/w",environment:{SEMIO_FLEET_STORE_ROOT:join(base,"absent")},language:"en",now:()=>now})).rejects.toThrow(storeGateV1.text(join(base,"absent"))!.en);
  const facts:FleetFactsV1={version:1,atMs:now,workspace:"/w",sources:[],rates:found.rates};
  const report=summarizeFleetV1(facts,"en");
  expect(report.rates!.fleet["warden.cancelled"]).toEqual([10,10,10]);expect(validateFleetReportV1(report)).toEqual([]);
  const text=formatFleetReportV1("en",report);
  expect(text).toContain("Counters in the last 5 min / 60 min / 24.0 h:");expect(text).toContain("  Units skipped: 120 / 120 / 120 (1 machines)".replace("Units skipped",metricLabelOf("build.units.skipped")));expect(text.some(line=>line.endsWith(": 10 / 10 / 10 (1 machines)"))).toBe(true);
  expect(formatFleetReportV1("de",summarizeFleetV1(facts,"de")).some(line=>line.startsWith("Zähler in den letzten 5 min"))).toBe(true);
 }finally{rmSync(base,{recursive:true,force:true});}
});

const CROWD=Array.from({length:16},(_,at)=>`g1-m${String(at+1).padStart(2,"0")}`);
const crowdedFacts=():FleetFactsV1=>{
 const base=plain(cases.find(row=>row.id==="warden-reported-alarm")!.facts),metrics=definitions.Policy.const.rates.metrics,why={code:"no-headroom",en:"No headroom: every slot of this machine is taken by its own builds.",de:"Kein Spielraum: jeder Platz dieser Maschine ist von den eigenen Builds belegt."};
 const refusal={code:"stage-failed",en:"Stage workspace failed (exit status 1); retrying with back-off.",de:"Stufe workspace schlug fehl (Exit-Status 1); neuer Versuch mit Wartezeit."};
 const sources=["leases","capacity","bazel","storage","sealed","generation","scheduler","fleet","workers","memory","cas","offload","rates"].map(id=>id==="storage"?{id,ok:false,milliseconds:5000,error:"no answer within 5 s ".repeat(30)}:{id,ok:true,milliseconds:120}) as FleetFactsV1["sources"];
 const alarm=alarmOf("cancel",{en:"[warden] cancelled remote-unit pid 4242 (bun ".repeat(12),de:"[Wächter] abgebrochen remote-unit pid 4242 (bun ".repeat(12)});
 return {...base,sources,
  workers:{offlineSeconds:600,rows:CROWD.map((origin,at)=>({...workerRow(origin,at%3===0?"working":"ready"),platform:"macos",stage:"workspace",stageIndex:5,stageCount:5,attempts:at,refusal:at%2===0?refusal:null,fault:null,tree:{reference:"g1-server",files:14,onlyThere:14,onlyHere:0,stale:true,verdict:"diverged"},recent:{hours:12,ok:4,failed:20,stalled:0,timedOut:0,seconds:13949},hostName:{state:"duplicate",label:"mac-mini",others:["g1-m02"]}}))} as never,
  memory:{local:null,origins:Object.fromEntries(CROWD.map(origin=>[origin,memoryOf(origin,stateOf({level:"guard",lastAlarms:[alarm],overhead:{tickMillisecondsP95:400,cpuBasisPoints:900,residentMegabytes:111}},{swapUsedMegabytes:6000}))])) as never},
  rates:{windowsSeconds:[900,3600,86400],origins:Object.fromEntries(CROWD.map((origin,at)=>[origin,Object.fromEntries(metrics.map((id,index)=>[id,[at+index+1,(at+index+1)*4,(at+index+1)*96]]))]))},
  fleet:{...base.fleet!,treeCode:"0123456789abcdef",machines:CROWD.map((origin,at)=>({origin,platform:"macos-arm64-0123456789abcdef",pressure:at%4===0?"warn":"normal",load:3.5,cores:8,running:1,queued:0,headroom:at%2===0,ageSeconds:5,worker:at%2===0?"idle":"refusing",offloadedIn:100+at,offloadedOut:200+at,refused:at,cacheHit:1000,cacheMiss:2000,cacheSkipped:30,cacheSkipReasons:{"spool-full":20,"read-only":10},...at%2===0?{}:{why},...at===3?{code:"ffffffffffffffff"}:{}})) as never},
 } as FleetFactsV1;
};
const crowdReaders=(facts:FleetFactsV1):FleetReadersV1=>({leases:async()=>({}),capacity:async()=>({}),bazel:async()=>({}),storage:async()=>({}),sealed:async()=>({}),generation:async()=>({}),scheduler:async()=>({}),fleet:async()=>({fleet:facts.fleet}),workers:async()=>({workers:facts.workers}),memory:async()=>({memory:facts.memory}),cas:async()=>({}),offload:async()=>({offload:facts.offload}),rates:async()=>({rates:facts.rates})});
const sectionNames=definitions.Policy.const.summary.sections;

test("size law: the default summary of a 16 origin fleet in which every origin is anomalous stays under 16 KB as JSON and as text in both languages, and is valid against its closed schema while the detail is several times larger",()=>{
 const facts=crowdedFacts();expect(validateFleetFactsV1(facts)).toEqual([]);
 for(const language of ["en","de"] as const){
  const detail=summarizeFleetV1(facts,language);expect(validateFleetReportV1(detail)).toEqual([]);
  const summary=summarizeFleetReportV1(detail),json=renderFleetJsonV1(summary);
  expect(validateFleetSummaryV1(summary)).toEqual([]);expect(validateFleetSummaryV1(JSON.parse(json))).toEqual([]);expect(JSON.parse(json)).toEqual(plain(summary));
  expect(Buffer.byteLength(json),`json ${language}`).toBeLessThan(16*1024);
  const text=formatFleetSummaryV1(language,summary).join("\n");expect(Buffer.byteLength(text),`text ${language}`).toBeLessThan(16*1024);
  expect(JSON.stringify(detail,null,2).length).toBeGreaterThan(4*json.length);
  expect(Object.keys(summary.rates!.origins)).toEqual(CROWD);for(const metrics of Object.values(summary.rates!.origins as Record<string,Record<string,number[]>>))expect(Object.keys(metrics).length).toBeLessThanOrEqual(definitions.Policy.const.summary.maximumOriginMetrics);
  expect(summary.findings.every((row:{count:number;subjects:string[];more:number})=>row.subjects.length+row.more<=row.count)).toBe(true);
  expect(summary.findings.length).toBeLessThan(detail.findings.length);
 }
});

test("detail parity: the summary is derived from the detail alone; totals, counts, rates, findings and workers agree on every corpus case, the crowded fleet and seeded cases",()=>{
 const reports=[...cases.map(row=>row.report as FleetReport),...python(5,20).map(row=>row.report as FleetReport),summarizeFleetV1(crowdedFacts(),"en")];
 for(const detail of reports){
  const summary=summarizeFleetReportV1(detail,20);expect(validateFleetSummaryV1(summary)).toEqual([]);
  expect(summary.summary).toEqual(detail.summary);expect(summary.runs.count).toBe(detail.runs.length);expect(summary.memory.grants).toBe(detail.memory.grants);
  expect(summary.findings.reduce((sum:number,row:{count:number})=>sum+row.count,0)).toBe(detail.findings.length);
  for(const row of summary.findings as {id:string;severity:string;subjects:string[];count:number}[]){const own=detail.findings.filter(finding=>finding.id===row.id&&finding.severity===row.severity);expect(own.length).toBe(row.count);for(const subject of row.subjects)expect(own.some(finding=>finding.subject===subject)).toBe(true);}
  if(detail.workers!==undefined){
   const rows=detail.workers.rows as {origin:string}[],shown=[...summary.workers.rows.map((row:{origin:string})=>row.origin),...summary.workers.healthy];
   expect(shown.sort()).toEqual(rows.map(row=>row.origin).sort());expect(summary.workers.counts).toEqual(detail.workers.counts);
   for(const row of summary.workers.rows as {origin:string;liveness:string;attempts:number}[]){const own=rows.find(candidate=>candidate.origin===row.origin) as unknown as {liveness:string;attempts:number};expect([row.liveness,row.attempts]).toEqual([own.liveness,own.attempts]);}
  }else expect(summary.workers).toBeUndefined();
  if(detail.fleet!==undefined){
   const fleet=detail.fleet as {machines:{origin:string}[];offloadedIn:number;refused:number};
   expect([summary.fleet.machines,summary.fleet.offloadedIn,summary.fleet.refused]).toEqual([fleet.machines.length,fleet.offloadedIn,fleet.refused]);
   for(const row of summary.fleet.attention as {origin:string}[])expect(fleet.machines.some(machine=>machine.origin===row.origin)).toBe(true);
  }else expect(summary.fleet).toBeUndefined();
  if(detail.rates!==undefined){
   const rates=detail.rates as {fleet:Record<string,number[]>;origins:Record<string,Record<string,number[]>>},anomalous=new Set<string>(definitions.Policy.const.summary.anomalousMetrics);
   const totals=Object.values(rates.fleet).filter(values=>values.some(value=>value>0)).length;
   expect(Object.keys(summary.rates.fleet).length).toBe(Math.min(totals,definitions.Policy.const.summary.maximumFleetMetrics));
   for(const [id,values] of Object.entries(summary.rates.fleet as Record<string,number[]>))expect(values).toEqual(rates.fleet[id]);
   let wanted=totals-Object.keys(summary.rates.fleet).length;
   for(const [origin,metrics] of Object.entries(rates.origins)){const rows=Object.entries(metrics).filter(([id,values])=>anomalous.has(id)&&values[0]!>0),shown=summary.rates.origins[origin]??{};expect(Object.keys(shown).length).toBe(Math.min(rows.length,definitions.Policy.const.summary.maximumOriginMetrics));wanted+=rows.length-Object.keys(shown).length;for(const [id,values] of Object.entries(shown as Record<string,number[]>))expect(values).toEqual(metrics[id]);}
   expect(summary.rates.omitted).toBe(wanted);
  }else expect(summary.rates).toBeUndefined();
  for(const name of sectionNames){const selection=selectFleetSectionsV1(detail,[name]);expect(validateFleetSelectionV1(selection)).toEqual([]);expect((selection.sections as Record<string,unknown>)[name]).toEqual((detail as unknown as Record<string,unknown>)[name]);}
 }
},300000);

test("origin filter and section gating: one origin keeps only its worker, machine, counters and findings and still validates; the sections of the text partition the full text; an unknown origin or section is refused in both languages",()=>{
 const detail=summarizeFleetV1(crowdedFacts(),"en"),one=filterFleetReportV1(detail,"g1-m03");
 const interrupted:FleetReport={...detail,sources:[{id:"workers",ok:false,milliseconds:5001,error:"read deadline"}]};
 expect(()=>filterFleetReportV1(interrupted,"g1-new")).toThrow(/g1-new.*workers[\s\S]*g1-new.*workers/u);
 expect(validateFleetReportV1(one)).toEqual([]);expect((one.workers!.rows as {origin:string}[]).map(row=>row.origin)).toEqual(["g1-m03"]);expect((one.fleet!.machines as {origin:string}[]).map(row=>row.origin)).toEqual(["g1-m03"]);expect(Object.keys(one.rates!.origins)).toEqual(["g1-m03"]);
 expect(one.findings.length).toBeGreaterThan(0);expect(one.findings.every(row=>row.subject==="g1-m03"||row.values.origin==="g1-m03")).toBe(true);expect(fleetOriginsV1(detail)).toEqual(CROWD);
 const selection=selectFleetSectionsV1(one,["workers","findings"],"g1-m03");expect(validateFleetSelectionV1(selection)).toEqual([]);expect(Object.keys(selection.sections)).toEqual(["workers","findings"]);expect(selection.origin).toBe("g1-m03");
 expect(()=>filterFleetReportV1(detail,"nope")).toThrow(/Unknown origin nope[\s\S]*Unbekannter Origin nope/u);
 for(const language of ["en","de"] as const){
  const full=formatFleetReportV1(language,detail,20),parts=sectionNames.flatMap(name=>formatFleetReportV1(language,detail,20,new Set([name])));
  expect([...parts].sort()).toEqual([...full].sort());
  expect(formatFleetReportV1(language,detail,20,new Set(["workers"])).every(line=>/^ {2}g1-m|^(Workers|Worker):/u.test(line))).toBe(true);
 }
});

test("the command prints the summary by default and the detail, one origin or one section on request, always schema-validated, in both languages",async()=>{
 const facts=crowdedFacts(),readers=crowdReaders(facts),run=async(args:string[],language="en")=>{const lines:string[]=[];const code=await runFleetCliV1("/w",args,{SEMIO_LANGUAGE:language},line=>lines.push(line),{readers,now:()=>NOW});return {code,lines};};
 const summary=await run(["status","--json"]);expect(summary.lines.length).toBe(1);const parsed=JSON.parse(summary.lines[0]!);expect(parsed.view).toBe("summary");expect(validateFleetSummaryV1(parsed)).toEqual([]);expect(Buffer.byteLength(summary.lines[0]!)).toBeLessThan(16*1024);
 const detail=await run(["status","--json","--detail"]);expect(validateFleetReportV1(JSON.parse(detail.lines[0]!))).toEqual([]);expect(detail.lines[0]!.length).toBeGreaterThan(4*summary.lines[0]!.length);
 const origin=await run(["status","--json","--origin=g1-m05"]);const selected=JSON.parse(origin.lines[0]!);expect(validateFleetSelectionV1(selected)).toEqual([]);expect(selected.origin).toBe("g1-m05");expect(selected.sections.workers.rows.map((row:{origin:string})=>row.origin)).toEqual(["g1-m05"]);expect(Object.keys(selected.sections)).toEqual(sectionNames.filter(name=>selected.sections[name]!==undefined));
 const section=await run(["status","--json","--section=workers"]);const only=JSON.parse(section.lines[0]!);expect(Object.keys(only.sections)).toEqual(["workers"]);expect(only.sections.workers.rows.length).toBe(16);expect(only.origin).toBeUndefined();
 const text=await run(["status"]);expect(text.lines[0]).toMatch(/^Fleet /u);expect(text.lines.some(line=>/--detail/u.test(line))).toBe(true);expect(text.lines.some(line=>/^ {2}g1-m01: .*stage workspace/u.test(line))).toBe(true);expect(text.lines.join("\n").length).toBeLessThan(16*1024);
 const german=await run(["status"],"de");expect(german.lines[0]).toMatch(/^Flotte /u);expect(german.lines.some(line=>/Einzelheiten/u.test(line))).toBe(true);
 expect((await run(["status","--detail","--section=workers"])).lines[0]).toMatch(/^Workers: /u);expect((await run(["status","--origin=g1-m02","--section=workers"],"de")).lines.filter(line=>line.startsWith("  g1-m")).length).toBe(1);
 for(const bad of [["status","--origin="],["status","--detail","--detail"],["status","--section=workers","--section=rates"],["status","--origin=a","--origin=b"]])await expect(run(bad)).rejects.toThrow(/Usage|Verwendung/u);
 await expect(run(["status","--section=nope"])).rejects.toThrow(/Unknown section nope[\s\S]*Unbekannter Abschnitt nope/u);
 await expect(run(["status","--origin=nope"])).rejects.toThrow(/Unknown origin nope[\s\S]*Unbekannter Origin nope/u);
 const paired=["status","--detail","--origin","g1-m01","--section","rates","--limit","3","--json"];
 expect(fleetArgumentsV1(paired)).toEqual(fleetArgumentsV1(["status","--detail","--origin=g1-m01","--section=rates","--limit=3","--json"]));
 for(const flag of ["--section","--limit","--origin"]){expect(()=>fleetArgumentsV1(["status",flag,"--json"])).toThrow();expect(()=>fleetArgumentsV1(["status",flag])).toThrow();}
 expect(fleetArgumentsV1(["status","--detail","--origin=g1-m01","--section=rates","--limit=3","--json"])).toEqual({json:true,limit:3,detail:true,origin:"g1-m01",section:"rates"});
});

test("backlog: a replica behind the declared bound is a finding with its busiest source, ticket tool output is named with size and rewrite count, and a quiet store reports nothing",async()=>{
 const base=mkdtempSync(join(tmpdir(),"fleet-backlog-")),now=1_700_000_100_000;
 try{
  const [{appendEventsV1},{writeAttestationV1},{WATCH_POLICY_V1}]=await Promise.all([import("../../../../🤝️shared-worktree/📒️journal/🟦️.ts"),import("../../../../🤝️shared-worktree/🩺️attest/🟦️.ts"),import("../../../../../../../🔨️modules/📁️filesystem/👁️watch-policy/🟦️.ts")]);
  const read=(environment:Record<string,string>)=>readFleetBacklogV1({root:"/w",environment,language:"en",now:()=>now,signal:new AbortController().signal});
  await storeGateV1.settle(join(base,"absent"));
  await expect(read({SEMIO_FLEET_STORE_ROOT:join(base,"absent")})).rejects.toThrow(storeGateV1.text(join(base,"absent"))!.en);
  const put=(ms:number,sequence:number,path:string,bytes:number)=>({version:1 as const,hlc:`${String(ms).padStart(13,"0")}-${String(sequence).padStart(6,"0")}-s`,operation:"put" as const,path,sha256:"a".repeat(64),bytes,executable:false,base:null});
  const log=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/T/run1.txt",bound=WATCH_POLICY_V1.backlog.maximumBehindEvents;
  await appendEventsV1(base,"s",[...Array.from({length:bound+100},(_,index)=>put(now-1000,index,`.git/objects/aa/${index}`,10)),put(now-500,bound+200,log,2_000_000),put(now-400,bound+201,log,3_000_000),put(now-300,bound+202,log,3_000_000)]);
  const idle={passes:0,lastMs:null,dutyPercent:null},silent={publishMs:{p50:null,p95:null},applyMs:{p50:null,p95:null},samples:{publish:0,apply:0},tiers:{hot:idle,sweep:idle,file:idle,walk:idle,view:idle}};
  await writeAttestationV1(base,{version:1,originId:"w",groupId:"g1",platform:"linux",wallMs:now,hlc:"0000000000001-000000-w",sync:true,code:"d".repeat(64),cursors:{},files:0,manifest:"0".repeat(64),head:null,indexTree:null,view:null,guards:null,latency:silent,queue:{incoming:0}});
  await storeGateV1.settle(base);
  const found=(await read({SEMIO_FLEET_STORE_ROOT:base})).backlog!;
  expect(found.over).toHaveLength(1);
  expect(found.over[0]).toMatchObject({origin:"w",bound,source:"vcs",share:100});
  expect(found.over[0]!.events).toBeGreaterThan(bound);
  expect(found.toolOutput).toEqual([{path:log,bytes:3_000_000,rewrites:3,hours:WATCH_POLICY_V1.toolOutput.lookbackHours}]);
  const facts:FleetFactsV1={version:1,atMs:now,workspace:"/w",sources:[{id:"backlog",ok:true,milliseconds:1}],backlog:found};
  expect(validateFleetFactsV1(facts)).toEqual([]);
  for(const language of ["en","de"] as const){
   const report=summarizeFleetV1(facts,language);
   expect(validateFleetReportV1(report)).toEqual([]);
   expect(report.findings.map(row=>row.id)).toEqual(["replica-backlog","ticket-tool-output"]);
   expect(report.findings[0]!.text).toContain("vcs");
   expect(report.findings[1]!.text).toContain(language==="en"?"2.9 MB, rewritten 3 times":"2.9 MB, 3 Mal");
  }
 }finally{rmSync(base,{recursive:true,force:true});}
});

test.skipIf(!process.env.SEMIO_TEST_FLEET_READER)("bounded native backlog recognizes escaped journal paths and retains the latest same-path activity",async()=>{
 const store=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"native-backlog-")),now=Date.now();
 try{
  const path=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/REPO/run.LOG",directory=join(store,"v1","origins","g1-m01","segments");
  mkdirSync(directory,{recursive:true});
  const put=(path:string,at:number,bytes:number)=>JSON.stringify({version:1,path,operation:"put",hlc:`${at}-000000-g1-m01`,bytes});
  const lines=[put(path,now-3000,2_000_000),put(path,now-2000,3_000_000).replace(".LOG","\\u002eLOG"),put(path,now-1000,4_000_000),put("repo/source.ts",now-1000,5_000_000),'{"operation":"put","path":'];
  writeFileSync(join(directory,"000000000001.jsonl"),lines.join("\n"));
  await storeGateV1.settle(store);
  const context={root:store,language:"en" as const,now:()=>now},env={SEMIO_FLEET_STORE_ROOT:store};
  const reference=await readFleetBacklogV1({...context,environment:env});
  expect(reference.backlog?.toolOutput).toMatchObject([{path,bytes:4_000_000,rewrites:3}]);
  expect(await readFleetBacklogV1({...context,environment:{...env,SEMIO_FLEET_NATIVE_READER:process.env.SEMIO_TEST_FLEET_READER}})).toEqual(reference);
 }finally{rmSync(store,{recursive:true,force:true});}
});

test("origin and section read their dependencies and preserve the full report projection",async()=>{
 const facts=crowdedFacts(),source=crowdReaders(facts),reference=summarizeFleetV1(facts,"en");
 for(const [section,expected] of [["rates",["fleet","rates","workers"]],["workers",["fleet","memory","rates","workers"]]] as const){
  const asked:string[]=[],output:string[]=[];
  const readers=Object.fromEntries(Object.entries(source).map(([id,read])=>[id,async(context:Parameters<NonNullable<typeof read>>[0])=>{expect(context.origin).toBe("g1-m05");asked.push(id);return read!(context); }])) as FleetReadersV1;
  await runFleetCliV1("/work/semio",["status","--json","--origin=g1-m05","--section="+section],{SEMIO_LANGUAGE:"en"},line=>output.push(line),{now:()=>facts.atMs,readers});
  expect(asked.sort()).toEqual(section==="workers"?["memory","workers"]:[...expected]);
  const actual=JSON.parse(output[0]!);
  expect(validator("Selection")(actual)).toBe(true);
  expect(actual.sections).toEqual(selectFleetSectionsV1(filterFleetReportV1(reference,"g1-m05"),[section],"g1-m05").sections);
 }
});

test("worker diagnostics still recognize an origin known only by the fleet scheduler",async()=>{
 const facts=crowdedFacts(),readers=crowdReaders(facts),origin=facts.fleet!.machines[0]!.origin;
 const output:string[]=[];
 const {workers:_,...other}=readers;
 expect(await runFleetCliV1("/w",["status","--json","--section=workers","--origin="+origin],{SEMIO_LANGUAGE:"en"},line=>output.push(line),{readers:other,now:()=>facts.atMs})).toBe(0);
 const value=JSON.parse(output[0]!);
 expect(value.sections).toEqual({});
 expect(validator("Selection")(value)).toBe(true);
});

test("human fleet status leaves stale request evidence intact",async()=>{
 const root=mkdtempSync(join(tmpdir(),"fleet-readonly-"));
 try{
  const {openRemoteRunningV1,remoteRunningDirectoryV1}=await import("../../🌐️remote-execution/🚀️offload/🛰️remote-operation/📋️registry/🟦️.ts");
  const directory=remoteRunningDirectoryV1(root),nonce="e".repeat(32),file=join(directory,nonce+".json");
  openRemoteRunningV1({directory,nonce,operation:"fixture-expired",worker:"g1-fixture",now:()=>1});
  const before=readFileSync(file);
  const output:string[]=[];
  expect(await runFleetCliV1(root,["status"],{SEMIO_LANGUAGE:"en"},line=>output.push(line),{readers:{},now:()=>NOW})).toBe(0);
  expect(readFileSync(file)).toEqual(before);
  expect(output.join("\n")).not.toContain("fixture-expired");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("one section runs only the readers it needs and says why when its reader failed, in both languages, instead of printing nothing",async()=>{
 const asked:string[]=[],readers:FleetReadersV1={
  offload:async()=>{asked.push("offload");throw Error("the offload reader broke");},
  leases:async()=>{asked.push("leases");return {};},
  capacity:async()=>{asked.push("capacity");return {};},
 };
 for(const [language,text] of [["en","Section offload is not available: the offload reader broke"],["de","Der Abschnitt offload ist nicht verfügbar: the offload reader broke"]] as const){
  const lines:string[]=[],refused:string[]=[];
  const code=await runFleetCliV1("/w",["status","--section=offload"],{SEMIO_LANGUAGE:language},line=>lines.push(line),{readers,now:()=>NOW,refuse:line=>refused.push(line)});
  expect(code,language).toBe(1);expect(lines,language).toEqual([]);expect(refused,language).toEqual([text]);
 }
 expect(new Set(asked)).toEqual(new Set(["offload"]));
 const readersOk:FleetReadersV1={offload:async()=>({offload:{local:0,fleet:0,builds:[],out:1,refused:2,fellBack:3,reasons:{cheap:5,"local-slot":7}}} as never)};
 const shown:string[]=[];
 expect(await runFleetCliV1("/w",["status","--section=offload"],{SEMIO_LANGUAGE:"en"},line=>shown.push(line),{readers:readersOk,now:()=>NOW})).toBe(0);
 expect(shown.join("\n")).toContain("local-slot");
 for(const language of ["en","de"] as const){
  const output:string[]=[],diagnostic:string[]=[];
  const partial:FleetReadersV1={offload:async context=>{context.publish?.(await readersOk.offload!(context));throw Error("fixture deadline");}};
  expect(await runFleetCliV1("/w",["status","--json","--section=offload"],{SEMIO_LANGUAGE:language},line=>output.push(line),{readers:partial,now:()=>NOW,refuse:line=>diagnostic.push(line)})).toBe(0);
  expect(validator("Selection")(JSON.parse(output[0]!))).toBe(true);
  expect(diagnostic).toEqual([fleetTextV1(language,"error.partial",{section:"offload",reason:"fixture deadline"})]);
 }
});

test("a store that is not mounted fails only the readers that need it, with the reason of the gate in the language asked",async()=>{
 const base=mkdtempSync(join(tmpdir(),"fleet-gate-")),store=join(base,"not-mounted");
 try{
  for(const language of["en","de"]as const){
   const {readFleetMemoryV1}=await import("../📥️readers/🟦️.ts"),facts=await collectFleetFactsV1({root:base,environment:{SEMIO_FLEET_STORE_ROOT:store} as NodeJS.ProcessEnv,language,now:()=>1_800_000_000_000},{memory:readFleetMemoryV1,rates:readFleetRatesV1,backlog:readFleetBacklogV1},5000);
   expect(facts.sources.map(row=>[row.id,row.ok])).toEqual([["memory",false],["rates",false],["backlog",false]]);
   await storeGateV1.settle(store);
   const reason=storeGateV1.text(store)![language];
   for(const row of facts.sources)expect(row.error).toBe(reason.slice(0,200));
  }
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("the cause class of an offline worker is the one of the shared vectors, a published consent-blocked fault counts as consent",()=>{
 const vectors=JSON.parse(readFileSync(join(import.meta.dirname,"🧫️fixtures","🔕️offline-cause.json"),"utf8")) as {rows:{name:string;worker:Record<string,unknown>;memory:Record<string,unknown>|null;cause:string}[]};
 expect(vectors.rows.length).toBeGreaterThanOrEqual(9);
 for(const row of vectors.rows)expect(fleetOfflineCauseV1({...workerRow("g1-m01","offline"),refusal:null,fault:null,...row.worker} as never,row.memory as never),row.name).toBe(row.cause as never);
});

test("the first error of a worker's failed stage travels in its record, the summary row and both languages of the text, and a worker with it is never healthy",()=>{
 const fault="error: Cannot find module './📦️metadata/🟨️.mjs' from '/w/🔏️revision/🟨️.mjs'",base=plain(cases[0]!.facts) as unknown as FleetFactsV1;
 const row={origin:"g1-m07",platform:"macos",liveness:"ready",recorded:"ready",stage:"repo-mcp",stageIndex:2,stageCount:5,attempts:64,recordAgeSeconds:2,heartbeatAgeSeconds:1,refusal:null,fault};
 const facts={...base,workers:{offlineSeconds:600,rows:[row,{...row,origin:"g1-m08",fault:null}]}} as unknown as FleetFactsV1;
 expect(validateFleetFactsV1(facts)).toEqual([]);
 const detail=summarizeFleetV1(facts,"en");expect(validateFleetReportV1(detail)).toEqual([]);
 expect((detail.workers as {rows:{origin:string;fault:string|null}[]}).rows.map(entry=>entry.fault)).toEqual([fault,null]);
 const summary=summarizeFleetReportV1(detail,20);expect(validateFleetSummaryV1(summary)).toEqual([]);
 const workers=summary.workers as {rows:{origin:string;fault:string|null}[];healthy:string[]};
 expect(workers.rows.map(entry=>[entry.origin,entry.fault])).toEqual([["g1-m07",fault]]);expect(workers.healthy).toEqual(["g1-m08"]);
 const english=formatFleetSummaryV1("en",summary).filter(line=>line.includes("g1-m07")).join("\n");
 expect(english).toContain(`first error: ${fault}`);
 const german=formatFleetSummaryV1("de",summarizeFleetReportV1(summarizeFleetV1(facts,"de"),20)).filter(line=>line.includes("g1-m07")).join("\n");
 expect(german).toContain(`erster Fehler: ${fault}`);
 const long=formatFleetReportV1("en",detail,40).filter(line=>line.includes("g1-m07")).join("\n"),longGerman=formatFleetReportV1("de",summarizeFleetV1(facts,"de"),40).filter(line=>line.includes("g1-m07")).join("\n");
 expect(long).toContain(`, first error: ${fault}`);expect(longGerman).toContain(`, erster Fehler: ${fault}`);
 expect(formatFleetReportV1("en",detail,40).filter(line=>line.includes("g1-m08")).join("\n")).not.toContain("first error");
});

test("the heal findings of the shared vectors are the ones the independent Python oracle wrote, in both languages",()=>{
 for(const row of healVectors.cases){
  const report=summarizeFleetV1(row.facts as unknown as FleetFactsV1,row.language as FleetLanguageV1);
  expect(JSON.parse(JSON.stringify(report.findings.filter(finding=>finding.id==="worker-auto-healed"||finding.id==="worker-heal-failed"||finding.id==="worker-replica-wedged"||finding.id==="worker-publish-held"||finding.id==="worker-stale-reassert"||finding.id==="worker-stale-reassert-rebaselined"))),row.id).toEqual(row.findings);
 }
});

test("the heal audit is read from the bounded tail of every audit file inside the window: only done and failed rows of known origins, grouped, the last failure reason kept",async()=>{
 const root=mkdtempSync(join(tmpdir(),"fleet-heals-")),now=Date.now(),audit=join(root,"v1","fleet","heal","audit");
 mkdirSync(audit,{recursive:true});
 const row=(peer:string,action:string,outcome:string,ago:number,error?:string)=>JSON.stringify({version:1,atMs:now-ago,healer:"g1-server",peer,action,outcome,notice:{key:"heal.failed",params:error===undefined?{}:{error},en:"e",de:"d"}});
 const filler=JSON.stringify({version:1,atMs:now,healer:"g1-server",peer:"g1-m02",action:"wake",outcome:"started",notice:{key:"x",params:{pad:"x".repeat(400)},en:"e",de:"d"}});
 const lines=[row("g1-m02","collect-disk","failed",100,"old reason"),...Array.from({length:Math.ceil(definitions.Policy.const.readers.healAuditTailBytes/filler.length)+1},()=>filler),row("g1-m02","collect-disk","failed",2000,"first"),row("g1-m02","collect-disk","failed",1000,"last"),row("g1-m02","resume-agents","done",500),row("g1-m09","resume-agents","done",500),row("g1-m02","reap-zombies","done",7_200_000),row("g1-m02","Bad Action","done",10),row("g1-m02","wake","refused",10),"not json"];
 writeFileSync(join(audit,"g1-server.jsonl"),`${lines.join("\n")}\n`);
 const found=await readFleetHealsV1(root,["g1-m02","g1-m03"],now);
 expect(Object.fromEntries(found)).toEqual({"g1-m02":[{action:"collect-disk",outcome:"failed",count:2,atMs:now-1000,reason:"last"},{action:"resume-agents",outcome:"done",count:1,atMs:now-500,reason:""}]});
 expect((await readFleetHealsV1(join(root,"missing"),["g1-m02"],now)).size).toBe(0);
 rmSync(root,{recursive:true,force:true});
});
