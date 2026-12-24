import {afterAll,expect,test} from "bun:test";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {LRUCache} from "lru-cache";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {declareV1,judgeStalenessV1,openTreeDigestsV1,stalenessOnArrivalV1,workspaceRowsV1,type StalenessEntryV1,type StalenessVerdictV1} from "../🟦️.ts";
import fixtures from "./🧫️fixtures/🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const python=testPythonV1(),oracle=join(import.meta.dir,"🐍️oracle/🐍️.py"),scratch:string[]=[];
const directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`staleness-${label}-`));scratch.push(path);return path;};
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
type Scenario=typeof fixtures.scenarios[number];
const label=(verdict:StalenessVerdictV1):string=>verdict.state==="stale"?`stale:${verdict.reason}`:verdict.state;
const write=(root:string,files:Readonly<Record<string,string|undefined>>)=>{for(const [path,text] of Object.entries(files)){if(text===undefined)continue;const full=join(root,path);mkdirSync(dirname(full),{recursive:true});writeFileSync(full,text);}};
const tombstonesOf=(scenario:Scenario)=>new Map((scenario.retired as readonly Readonly<{blob:string;path?:string;content?:string;toolchain?:string}>[]).map(row=>[sha(row.blob),row.path===undefined?{toolchain:sha(row.toolchain!)}:{path:row.path,sha256:sha(row.content!)}]));
type EntryRowV1=Readonly<{key:string;storedAt:number;refs:readonly string[];declared:boolean;kind?:string;toolchain?:string;sources?:Readonly<Record<string,string|undefined>>;externs?:readonly string[];self?:string;units?:readonly string[];version?:number}>;
const entriesOf=(scenario:Scenario):StalenessEntryV1[]=>scenario.entries.map((row:EntryRowV1)=>({key:row.key,storedAt:row.storedAt,refs:row.refs.map(sha),declaration:row.declared?{...declareV1({kind:(row.kind??"rust-unit") as "rust-unit",toolchain:sha(row.toolchain!),sources:Object.entries(row.sources!).sort(([a],[b])=>a<b?-1:1).flatMap(([path,text])=>text===undefined?[]:[{path,sha256:sha(text)}]),externs:row.externs!.map(sha),self:row.self===undefined?undefined:sha(row.self),units:(row.units??[]).map(sha)}),...row.version===undefined?{}:{version:row.version as 2}}:undefined}));

test("the verdicts equal the expectation of every scenario of the shared fixture and the independent Python model",async()=>{
 for(const scenario of fixtures.scenarios){
  const root=directory("judge"),tree=await openTreeDigestsV1(root);write(root,scenario.tree);
  const verdicts=await judgeStalenessV1(entriesOf(scenario),{now:scenario.now,graceMilliseconds:scenario.grace,digest:tree.digest,toolchains:scenario.toolchains===null?undefined:new Set(scenario.toolchains.map(sha)),retired:tombstonesOf(scenario)});
  expect<unknown>(Object.fromEntries([...verdicts].map(([key,verdict])=>[key,label(verdict)])),scenario.name).toEqual(scenario.expected);
 }
});

test.skipIf(!python)("the independent Python model reaches the same verdicts",()=>{
 const result=Bun.spawnSync([python!,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify(fixtures)),stdout:"pipe",stderr:"pipe"});
 expect(result.exitCode,result.stderr.toString()).toBe(0);
 const model=JSON.parse(result.stdout.toString()) as Record<string,string>[];
 fixtures.scenarios.forEach((scenario,index)=>expect<unknown>(model[index],scenario.name).toEqual(scenario.expected));
});

test("tree digests equal the SHA-256 of the file, are remembered by size, time and inode, survive a restart and notice an edit",async()=>{
 const root=directory("tree"),memo=join(directory("memo"),"digests.jsonl");write(root,{"a/x.rs":"one","b.rs":"two"});
 const first=await openTreeDigestsV1(root,memo);
 expect(await first.digest("a/x.rs")).toBe(sha("one"));expect(await first.digest("b.rs")).toBe(sha("two"));expect(await first.digest("missing.rs")).toBeNull();expect(await first.digest("a")).toBeNull();expect(await first.digest("../escape")).toBeNull();
 expect(first.hashed).toBe(2);await first.digest("a/x.rs");expect(first.hashed,"a second ask costs a stat").toBe(2);await first.flush();
 const second=await openTreeDigestsV1(root,memo);expect(await second.digest("a/x.rs")).toBe(sha("one"));expect(second.hashed,"the memory survived the restart").toBe(0);
 writeFileSync(join(root,"a/x.rs"),"changed");utimesSync(join(root,"a/x.rs"),new Date(Date.now()+5000),new Date(Date.now()+5000));
 expect(await second.digest("a/x.rs")).toBe(sha("changed"));expect(second.hashed).toBe(1);
});

const remembered=(memo:string):string[]=>readFileSync(memo,"utf8").split("\n").filter(line=>line!=="").map(line=>(JSON.parse(line) as [string])[0]);

test("the digest memory keeps at most its bound, the least recently asked leave first and a gone file leaves at once, as the shared vectors say",async()=>{
 for(const row of fixtures.memo){
  const root=directory("bound"),memo=join(directory("bound-memo"),"digests.jsonl");write(root,Object.fromEntries(row.asks.map(path=>[path,path])));
  const tree=await openTreeDigestsV1(root,memo,row.rows),oracle=new LRUCache<string,string>({max:row.rows});let hashed=0;
  for(const [at,path] of row.asks.entries()){
   for(const [index,name] of row.removed as unknown as readonly (readonly [number,string])[])if(index===at)rmSync(join(root,name),{force:true});
   const answer=await tree.digest(path);
   if(answer===null){oracle.delete(path);continue;}
   expect(answer,row.name).toBe(sha(path));
   if(oracle.get(path)===undefined){hashed++;oracle.set(path,answer);}
  }
  await tree.flush();
  expect({hashed:tree.hashed,kept:remembered(memo)},row.name).toEqual({hashed:row.hashed,kept:row.kept});
  expect({hashed,kept:[...oracle.rkeys()]},`${row.name} (lru-cache)`).toEqual({hashed:row.hashed,kept:row.kept});
 }
});

test.skipIf(!python)("the independent Python model keeps the same paths in the digest memory",()=>{
 const result=Bun.spawnSync([python!,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify({memo:fixtures.memo})),stdout:"pipe",stderr:"pipe"});
 expect(result.exitCode,result.stderr.toString()).toBe(0);
 expect(JSON.parse(result.stdout.toString())).toEqual(fixtures.memo.map(row=>({hashed:row.hashed,kept:row.kept})));
});

test("a memory written above the bound is cut to its newest paths on the next start and the cut is persisted; the authored bound is far above the paths of the tree",async()=>{
 const root=directory("restart"),memo=join(directory("restart-memo"),"digests.jsonl");write(root,{a:"a",b:"b",c:"c"});
 const first=await openTreeDigestsV1(root,memo);for(const path of ["a","b","c"])await first.digest(path);await first.flush();
 const second=await openTreeDigestsV1(root,memo,2);await second.flush();
 expect(remembered(memo)).toEqual(["b","c"]);
 expect(await second.digest("c")).toBe(sha("c"));expect(second.hashed).toBe(0);
 expect(schema.definitions.TreeDigestMemo.const.rows).toBeGreaterThanOrEqual(131072);
});

test("workspace rows keep sources below the workspace, drop generated roots, lane tokens, registry files and unreadable files, and sort",()=>{
 const workspace="/work/tree",rows=workspaceRowsV1({workspace,cwd:workspace,generatedRoots:[".cache","target"],dependencies:[
  {path:"zeta/src/lib.rs",sha256:sha("z")},{path:"/work/tree/alpha/src/lib.rs",sha256:sha("a")},{path:"/work/tree/.cache/b/out/gen.rs",sha256:sha("g")},{path:"target/debug/build/x/out/y.rs",sha256:sha("t")},
  {path:"/home/u/.cargo/registry/src/serde/lib.rs",sha256:sha("s")},{path:"@@semio-lane@@/x.rs",sha256:sha("l")},{path:"broken/lib.rs",sha256:null},{path:"zeta/src/lib.rs",sha256:sha("z")}]});
 expect(rows).toEqual([{path:"alpha/src/lib.rs",sha256:sha("a")},{path:"zeta/src/lib.rs",sha256:sha("z")}]);
});

test("the publish gate refuses a declaration whose sources differ, looks again after the recheck so a lagging replica passes, and refuses a toolchain that is not the fleet's",async()=>{
 const root=directory("gate"),tree=await openTreeDigestsV1(root);write(root,{"c/lib.rs":"v2"});
 const declaration=(text:string,toolchain="t1")=>declareV1({kind:"rust-unit",toolchain:sha(toolchain),sources:[{path:"c/lib.rs",sha256:sha(text)}],externs:[]});
 const waits:number[]=[],input={digest:tree.digest,recheckMilliseconds:7,wait:async(milliseconds:number)=>{waits.push(milliseconds);}};
 expect(await stalenessOnArrivalV1(declaration("v2"),input)).toBeUndefined();expect(waits).toEqual([]);
 expect(await stalenessOnArrivalV1(declaration("v1"),input)).toEqual({reason:"edited",detail:"c/lib.rs"});expect(waits).toEqual([7]);
 const lagging={...input,wait:async()=>{writeFileSync(join(root,"c/lib.rs"),"v1-replicated-late");utimesSync(join(root,"c/lib.rs"),new Date(Date.now()+9000),new Date(Date.now()+9000));}};
 expect(await stalenessOnArrivalV1(declaration("v1-replicated-late"),lagging),"the tree caught up during the recheck").toBeUndefined();
 expect((await stalenessOnArrivalV1(declareV1({kind:"rust-unit",toolchain:sha("t1"),sources:[{path:"gone.rs",sha256:sha("x")}],externs:[]}),input))?.reason).toBe("deleted");
 expect((await stalenessOnArrivalV1(declaration("v1-replicated-late","t1"),{...input,toolchains:new Set([sha("t2")])}))?.reason).toBe("toolchain");
});

const seeded=(seed:number)=>()=>{seed=(seed*1664525+1013904223)>>>0;return seed/4294967296;};
const randomScenario=(seed:number):Scenario=>{
 const next=seeded(seed),pick=<T>(rows:readonly T[]):T=>rows[Math.floor(next()*rows.length)]!,files=Array.from({length:8},(_,index)=>`f${index}.rs`),kinds=["rust-unit","rust-unit","build-script-run","stage-output","graph"],entries:EntryRowV1[]=[],now=10_000_000,grace=600_000;
 for(let index=0;index<40;index++){
  const earlier=entries.slice(0,index),declared=next()<0.85,sources=Object.fromEntries(Array.from({length:next()<0.4?0:1+Math.floor(next()*3)},()=>[pick(files),`v${Math.floor(next()*2)}`]));
  entries.push({key:`k${index}`,storedAt:next()<0.15?now-Math.floor(next()*grace):0,refs:[`blob:k${index}`,...next()<0.2?[`blob:shared${Math.floor(next()*3)}`]:[]],declared,...declared?{kind:pick(kinds),toolchain:next()<0.9?"t1":"t2",sources,externs:earlier.length===0?[]:Array.from({length:Math.floor(next()*3)},()=>next()<0.1?"blob:gone":`blob:${pick(earlier).key}`),self:`self:k${index}`,units:earlier.length===0||next()<0.6?[]:[`self:${pick(earlier).key}`]}:{}});
 }
 const tree=Object.fromEntries(files.flatMap(path=>next()<0.1?[]:[[path,`v${Math.floor(next()*2)}`]]));
 return {name:`seed ${seed}`,now,grace,toolchains:next()<0.5?null:["t1"],retired:next()<0.5?[]:[{blob:"blob:gone",path:pick(files),content:"v0"}],tree,entries,expected:{}} as unknown as Scenario;
};

test.skipIf(!python)("200 seeded acyclic scenarios: the index judge reaches the verdicts of the independent Python model",async()=>{
 const scenarios=Array.from({length:200},(_,index)=>randomScenario(20261204+index)),units=(scenario:Scenario)=>({...scenario,entries:scenario.entries.map((row:EntryRowV1)=>row.declared?{...row,units:(row.units??[]).map(name=>sha(name)),self:row.self===undefined?undefined:sha(row.self)}:row)});
 const result=Bun.spawnSync([python!,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify({scenarios:scenarios.map(units)})),stdout:"pipe",stderr:"pipe"});
 expect(result.exitCode,result.stderr.toString()).toBe(0);
 const model=JSON.parse(result.stdout.toString()) as Record<string,string>[];
 for(const [index,scenario] of scenarios.entries()){
  const root=directory("random"),tree=await openTreeDigestsV1(root);write(root,scenario.tree);
  const verdicts=await judgeStalenessV1(entriesOf(scenario),{now:scenario.now,graceMilliseconds:scenario.grace,digest:tree.digest,toolchains:scenario.toolchains===null?undefined:new Set(scenario.toolchains.map(sha)),retired:tombstonesOf(scenario)});
  expect<unknown>(Object.fromEntries([...verdicts].map(([key,verdict])=>[key,label(verdict)])),scenario.name).toEqual(model[index]);
 }
},120_000);
