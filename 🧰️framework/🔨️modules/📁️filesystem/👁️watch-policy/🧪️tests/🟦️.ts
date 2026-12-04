import {describe,expect,test} from "bun:test";
import Ajv from "ajv";
import gitignoreOracle from "ignore";
import {spawnSync} from "node:child_process";
import {existsSync,readFileSync} from "node:fs";
import {mkdir,mkdtemp,rm,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import cachePolicy from "../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json" with {type:"json"};
import viteFixture from "../../../../🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧫️fixtures/👁️watch-policy.json" with {type:"json"};
import {repositoryFilesystemJournalPolicyV1} from "../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🕸️graph/🔏️seal/📥️membership/📥️journal/🟦️.ts";
import {UNWATCHED_REPOSITORY_SEGMENTS} from "../../../../🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🔖️source-freshness/🟦️.ts";
import {compileIgnoreV1,localOnlyPathV1,LOCAL_ONLY_POLICY_V1,scanSharedV1,sharedV1} from "../../../../🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🚧️boundary/🟦️.ts";
import {WATCH_POLICY_V1,backlogLinesV1,backlogReportV1,classifyPathV1,consumerListV1,createChurnGateV1,divergenceExcludedV1,toolOutputFindingsV1,toolOutputLinesV1,unwatchedSegmentsV1} from "../🟦️.ts";

type ClassCase={path:string;class:string;note:string};
type BacklogCase={name:string;behind:{origin:string;events:number}[];tail:string[];over:unknown[];top:unknown[]};
const rows=fixture.classes as unknown as ClassCase[],plain=(text:string):string=>text.normalize("NFC").replaceAll("️","");
const repositoryRoot=((): string=>{
 let directory=import.meta.dir;
 while(!existsSync(join(directory,".gitignore"))){
  if(dirname(directory)===directory)throw Error("The repository .gitignore was not found above the tests");
  directory=dirname(directory);
 }
 return directory;
})();
const repositoryIgnore=compileIgnoreV1(readFileSync(join(repositoryRoot,".gitignore"),"utf8"));
const byId=new Map(WATCH_POLICY_V1.classes.map(item=>[item.id,item]));

test("the fixture and the policy satisfy the closed schema",()=>{
 const ajv=new Ajv({strict:false,allowUnionTypes:true}),fixtureCheck=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Fixture"});
 expect(fixtureCheck(fixture),JSON.stringify(fixtureCheck.errors?.[0])).toBe(true);
 const classCheck=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Class"});
 for(const item of WATCH_POLICY_V1.classes)expect(classCheck(item),`${item.id}: ${JSON.stringify(classCheck.errors?.[0])}`).toBe(true);
 expect(new Set(WATCH_POLICY_V1.classes.map(item=>item.id)).size).toBe(WATCH_POLICY_V1.classes.length);
});

describe("path classification",()=>{
 test("follows the language-agnostic vectors",()=>{for(const row of rows)expect(classifyPathV1(row.path),`${row.path}: ${row.note}`).toBe(row.class);});
 test("every class of the policy is exercised by a vector",()=>{for(const item of WATCH_POLICY_V1.classes)expect(rows.some(row=>row.class===item.id),item.id).toBe(true);});
 test("the third-party gitignore matcher agrees on the names the replica never carries",()=>{
  const never=WATCH_POLICY_V1.classes.filter(item=>item.replicate==="never"&&item.names!==undefined).flatMap(item=>item.names!),oracle=gitignoreOracle({ignorecase:false}).add(never.flatMap(name=>[name,plain(name)]));
  for(const row of rows)expect(oracle.ignores(row.path),row.path).toBe(never.some(name=>row.path.split("/").map(plain).includes(plain(name))));
 });
 test("proof overlays replicate but never make a tree diverged",()=>{
  expect(byId.get("ticket-proof-overlay")!.replicate).toBe("always");
  for(const row of rows.filter(row=>row.class==="ticket-proof-overlay"))expect(divergenceExcludedV1(row.path),row.path).toBe(true);
  for(const row of rows.filter(row=>row.class==="ticket-input"))expect(divergenceExcludedV1(row.path),row.path).toBe(false);
 });
});

describe("every consumer derives its list from the policy",()=>{
 test("the Nx workspace watcher: .nxignore and the cache policy equal the derivation",async()=>{
  const derived=consumerListV1("nx"),effective=await repositoryFilesystemJournalPolicyV1(repositoryRoot);
  expect(new Set(derived.names.map(plain))).toEqual(new Set(effective.names.map(plain)));
  expect(new Set(derived.roots)).toEqual(new Set(effective.roots));
  expect(new Set(derived.names.map(plain))).toEqual(new Set(cachePolicy.generatedDirectories.map(plain)));
 });
 test("the dev server: the exported segments, the derivation and the independent fixture are one set",()=>{
  const derived=[...unwatchedSegmentsV1("vite")].sort();
  expect([...UNWATCHED_REPOSITORY_SEGMENTS].sort()).toEqual(derived);
  expect(derived).toEqual([...viteFixture.unwatchedSegments].sort());
 });
 test("the replica never watches a named tree it never publishes, so fseventsd queues no events of it for the replica",()=>{
  const unwatched=new Set(unwatchedSegmentsV1("replica").map(plain));
  for(const item of WATCH_POLICY_V1.classes.filter(item=>item.replicate==="never"))for(const name of item.names??[])expect(unwatched.has(plain(name)),`${item.id}: ${name}`).toBe(true);
 });
 test("the replica: the local-only policy names equal the classes that are never published",()=>{
  expect(new Set(LOCAL_ONLY_POLICY_V1.names.map(plain))).toEqual(new Set(byId.get("ticket-generated")!.names!.map(plain)));
  expect([...LOCAL_ONLY_POLICY_V1.rooted]).toEqual([...byId.get("replica-state")!.rooted!]);
 });
 const bare=(path:string):string=>path.replaceAll("\uFE0F",""),spelledPlain=(path:string):boolean=>bare(path)===path&&rows.some(other=>other.path!==path&&bare(other.path)===path);
 test("the replica decides every vector as its class declares",()=>{
  for(const row of rows){
   const item=byId.get(row.class);
   if(item===undefined||item.replicate!=="never"&&item.replicate!=="always"||row.path.startsWith(".cache/b")||spelledPlain(row.path))continue;
   expect(sharedV1(row.path,false,repositoryIgnore),`${row.path}: ${row.class}`).toBe(item.replicate==="always");
  }
 });
 test("the root .gitignore ignores every class name that is never replicated, below any folder",()=>{
  for(const item of WATCH_POLICY_V1.classes.filter(item=>item.replicate==="never"))for(const name of item.names??[])expect(repositoryIgnore.ignores(`zz/${name}/f`,false),name).toBe(true);
 });
 test("only the generated folder of a ticket stays on the machine: proofs, scripts and inputs of any extension replicate",()=>{
  for(const row of rows.filter(row=>row.path.startsWith(WATCH_POLICY_V1.ticketRoot+"/")&&!row.path.includes("🗑")))expect(localOnlyPathV1(row.path),row.path).toBe(false);
  for(const row of rows.filter(row=>row.class==="ticket-generated"))expect(localOnlyPathV1(row.path),row.path).toBe(true);
 });
});

describe("the scan follows the policy on a real tree",()=>{
 test("generated output of a ticket and nested git repositories stay on the machine",async()=>{
  const root=await mkdtemp(join(tmpdir(),"watch-policy-")),ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/T";
  try{
   for(const file of[`${ticket}/report.md`,`${ticket}/run.log`,`${ticket}/🧰️scripts/L/run.sh`,`${ticket}/🧰️scripts/L/proof/a.ts`,`${ticket}/🗑️generated/o.txt`,"vendor/lib/.git/HEAD","vendor/lib/a.ts","vendor/b.ts","src/a.ts"]){await mkdir(dirname(join(root,file)),{recursive:true});await writeFile(join(root,file),"x");}
   expect((await scanSharedV1(root,compileIgnoreV1(""))).entries.map(entry=>entry.path).sort()).toEqual([`${ticket}/report.md`,`${ticket}/run.log`,`${ticket}/🧰️scripts/L/proof/a.ts`,`${ticket}/🧰️scripts/L/run.sh`,"src/a.ts","vendor/b.ts"].sort());
  }finally{await rm(root,{recursive:true,force:true});}
 });
});

describe("backlog health",()=>{
 for(const row of fixture.backlog as unknown as BacklogCase[])test(row.name,()=>{
  const report=backlogReportV1(row.behind,row.tail);
  expect(report.over).toEqual(row.over as never);
  expect(report.top).toEqual(row.top as never);
 });
 test("one bilingual line per origin over the bound names the origin, the bound and the busiest source",()=>{
  const row=(fixture.backlog as unknown as BacklogCase[])[1]!,lines=backlogLinesV1(backlogReportV1(row.behind,row.tail),"both");
  expect(lines.length).toBe(3);
  for(const part of["m14","23503","2000","vcs","43 percent","43 Prozent"])expect(lines[0]).toContain(part);
  expect(backlogLinesV1(backlogReportV1(row.behind,row.tail),"de")[0]).not.toContain("percent");
 });
 test("no origin over the bound and an empty tail report nothing",()=>{expect(backlogReportV1([{origin:"a",events:1}],[])).toEqual({over:[],top:[]});});
});

describe("coalescing of rewrites",()=>{
 const churn=fixture.churn as unknown as {steps:{at:number;path:string;stamp:string;bytes?:number;expect:"publish"|"hold"}[]};
 test("follows the vectors with an injected clock: a log that grows every five seconds ships a few times, a quiet path ships its last state, git state is exempt",()=>{
  let clock=0;
  const gate=createChurnGateV1(()=>clock);
  for(const step of churn.steps){clock=step.at;expect(gate.admit(step.path,step.stamp,step.bytes),`${step.at} ${step.path} ${step.stamp}`).toBe(step.expect);}
  const log=churn.steps.filter(step=>step.path.endsWith("l3dfill-run1.txt"));
  expect(log.filter(step=>step.expect==="publish").length).toBeLessThan(log.length/2);
 });
 test("applies to every path outside the exempt classes and to none inside them",()=>{
  let clock=0;
  const gate=createChurnGateV1(()=>clock),answers=(path:string)=>Array.from({length:8},(_,index)=>{clock=index;return gate.admit(path,String(index));});
  expect(answers("✏️s/a.ts").filter(answer=>answer==="hold").length).toBe(4);
  expect(answers(".git/objects/aa/1").filter(answer=>answer==="hold").length).toBe(0);
  expect(answers(".cache/f/index/x").filter(answer=>answer==="hold").length).toBe(0);
 });
 test("a held path ships its newest state exactly when it was quiet for the declared time",()=>{
  let clock=0;
  const gate=createChurnGateV1(()=>clock),path="✏️s/b.ts",{quietMilliseconds}=WATCH_POLICY_V1.coalesce;
  for(let index=0;index<5;index+=1){clock=index;gate.admit(path,String(index));}
  clock=4+quietMilliseconds-1;expect(gate.admit(path,"4")).toBe("hold");
  clock=4+quietMilliseconds;expect(gate.admit(path,"4")).toBe("publish");
 });
 test("a retry of the same state counts no change and a long pause opens a new window",()=>{
  let clock=0;
  const gate=createChurnGateV1(()=>clock),path="✏️s/c.ts";
  for(let index=0;index<20;index+=1){clock=index;expect(gate.admit(path,"same")).toBe("publish");}
  clock=10*WATCH_POLICY_V1.coalesce.windowMilliseconds;
  for(let index=0;index<WATCH_POLICY_V1.coalesce.freeChanges;index+=1)expect(gate.admit(path,`n${index}`)).toBe("publish");
 });
 test("the free changes of a window fall with the size of the file: small files keep all, a file of the byte budget or more ships once",()=>{
  const {freeChanges,windowByteBudget}=WATCH_POLICY_V1.coalesce,shipped=(bytes:number):number=>{
   let clock=0;
   const gate=createChurnGateV1(()=>clock),path=`✏️s/size-${bytes}.log`;
   return Array.from({length:12},(_,index)=>{clock=index;return gate.admit(path,String(index),bytes);}).filter(answer=>answer==="publish").length;
  };
  expect(shipped(1)).toBe(freeChanges);
  expect(shipped(windowByteBudget/2)).toBe(2);
  expect(shipped(windowByteBudget)).toBe(1);
  expect(shipped(100*windowByteBudget)).toBe(WATCH_POLICY_V1.coalesce.minimumFreeChanges);
 });
 test("a path that shipped the byte budget within the byte window waits for the end of the window and ships its newest state then, however quiet it was",()=>{
  let clock=0;
  const {byteWindowMilliseconds,byteWindowBudget}=WATCH_POLICY_V1.coalesce,gate=createChurnGateV1(()=>clock),path="✏️s/burst.log",size=byteWindowBudget/2+1;
  expect(gate.admit(path,"a",size)).toBe("publish");
  clock=1;expect(gate.admit(path,"b",size)).toBe("hold");
  clock=byteWindowMilliseconds-1;expect(gate.admit(path,"b",size)).toBe("hold");
  clock=byteWindowMilliseconds;expect(gate.admit(path,"b",size)).toBe("publish");
  clock=byteWindowMilliseconds+1;expect(gate.admit(path,"c",size)).toBe("hold");
 });
 test("a retry of the same state counts no bytes",()=>{
  let clock=0;
  const gate=createChurnGateV1(()=>clock),path="✏️s/retry.log",size=WATCH_POLICY_V1.coalesce.byteWindowBudget/2+1;
  expect(gate.admit(path,"a",size)).toBe("publish");
  for(let index=1;index<=10;index+=1){clock=index;expect(gate.admit(path,"a",size)).toBe("publish");}
});
 test("the table of retained paths is bounded: an idle path may start a new count, a held path is never forgotten",()=>{
  let clock=0;
  const small={...WATCH_POLICY_V1,coalesce:{...WATCH_POLICY_V1.coalesce,retainedPaths:10}},gate=createChurnGateV1(()=>clock,small),idle="✏️s/idle.ts",busy="✏️s/busy.ts";
  for(let index=0;index<small.coalesce.freeChanges;index+=1)gate.admit(idle,`i${index}`);
  for(let index=0;index<=small.coalesce.freeChanges;index+=1)gate.admit(busy,`b${index}`);
  for(let index=0;index<30;index+=1)gate.admit(`✏️s/f${index}.ts`,"a");
  expect(gate.admit(idle,"i-next")).toBe("publish");
  expect(gate.admit(busy,"b-next")).toBe("hold");
 });
});

describe("tool output outside the generated folder",()=>{
 const cases=fixture.toolOutput as unknown as {name:string;rows:{path:string;bytes:number;rewrites:number}[];listed:string[]}[];
 for(const row of cases)test(row.name,()=>{expect(toolOutputFindingsV1(row.rows).map(found=>found.path)).toEqual(row.listed);});
 test("the finding names the file, the size, the rewrites and the folder, in English and German",()=>{
  const found=toolOutputFindingsV1(cases[0]!.rows),lines=toolOutputLinesV1(found,"both");
  for(const part of["l3dfill-run1.txt","11.1 MB","340","🗑️generated","rewritten","neu geschrieben"])expect(lines[0]).toContain(part);
  expect(toolOutputLinesV1(found,"de")[0]).not.toContain("rewritten");
 });
 test("a policy that lists no extension reports nothing and the class of the file stays an input",()=>{
  const none={...WATCH_POLICY_V1,toolOutput:{...WATCH_POLICY_V1.toolOutput,extensions:[]}};
  expect(toolOutputFindingsV1(cases[0]!.rows,none)).toEqual([]);
  expect(classifyPathV1(cases[0]!.rows[0]!.path)).toBe("ticket-input");
 });
});

test("the Python oracle reads the same vectors and agrees",()=>{
 const run=spawnSync(process.platform==="win32"?"python":"python3",[join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(run.status,run.stdout+run.stderr).toBe(0);
});
