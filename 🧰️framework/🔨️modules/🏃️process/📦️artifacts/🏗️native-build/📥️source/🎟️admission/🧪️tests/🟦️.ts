import{test,expect}from"bun:test";
import{refuseProcessV1}from"../../../../../📖️texts/🟦️.ts";
import{isRepoErrorV1,renderRepoErrorV1}from"../../../../../🏗️build/🗣️language/🚨️error/🟦️.ts";
import{concurrentEditV1}from"../../../../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import Ajv from"ajv";
import{Database}from"bun:sqlite";
import{admitCargoSourceBoundariesV1,cargoSourceBoundaryPressureV1,cargoSourceBoundaryWarningV1,effectiveCargoSourceBoundaryV1,type DeferredCargoSourcesV1}from"../🟦️.ts";
import{readCargoCompilationGraphV1}from"../../../🕸️units/🟦️.ts";
import{readRustSourceClosureV1,rustSourceCountsV1}from"../../🟦️.ts";
import{receiveScriptProcessInvocation,createIssuedResourceControlV1}from"../../../../../📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import graphSchema from"../../../🕸️units/🧬️schema/🔣️.json"with{type:"json"};
import graphCorpus from"../../../🕸️units/🧪️tests/🧫️fixtures/🔣️.json"with{type:"json"};
import type{ResourceLeaseControl,LeaseWait}from"../../../../../🔒️leases/🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import corpus from"./🔣️.json"with{type:"json"};
import {existsSync,readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";

test("the authored XLSX commands envelope admits the observed library closure only",async()=>{
 let root=dirname(fileURLToPath(import.meta.url));while(!existsSync(join(root,"🧰️framework"))){const parent=dirname(root);if(parent===root)throw Error("Repository root missing");root=parent;}
 const boundary=JSON.parse(readFileSync(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json"),"utf8")).storage.sourceBoundary;
 const identity={manifest:"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎮️commands/📦️packages/🦀️rust/Cargo.toml",packageName:"semio-s-artifact-stdio-xlsx-base-commands",target:"semio_s_artifact_stdio_xlsx_base_commands",kind:"library"};
 expect(new Ajv({strict:true}).compile(schema)(boundary)).toBe(true);
 const selected=effectiveCargoSourceBoundaryV1(boundary,null,identity),other=effectiveCargoSourceBoundaryV1(boundary,null,{...identity,kind:"test"});
 const db=new Database(":memory:");try{const oracle=db.query<{admitted:number},[number,number]>("select ? <= ? as admitted");expect(oracle.get(270186,selected.maxSourceBytes)?.admitted).toBe(1);expect(oracle.get(270186,other.maxSourceBytes)?.admitted).toBe(0);}finally{db.close();}
 expect(selected.maxSourceFiles).toBe(boundary.maxSourceFiles);expect(selected.maxActiveLines).toBe(4096);expect(other.maxActiveLines).toBe(boundary.maxActiveLines);
 const manifest=join(root,identity.manifest),entry=join(dirname(manifest),"../../🦀️.rs");
 const inputs=await readRustSourceClosureV1([entry],root,[],async path=>{try{return readFileSync(path)}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error;}},{manifestDirectory:dirname(manifest),generated:()=>undefined});
 const observed=rustSourceCountsV1(inputs);expect(observed.bytes).toBeLessThanOrEqual(selected.maxSourceBytes);expect(observed.files).toBeLessThanOrEqual(selected.maxSourceFiles);expect(observed.lines).toBeLessThanOrEqual(selected.maxActiveLines);
});

test("neutral source admission fills every actual compiler unit even when package closure keys coincide",async()=>receiveScriptProcessInvocation(process.env,async original=>{
 const control=createIssuedResourceControlV1(original,"cargo:duplicate-source-admission",0),db=new Database(":memory:"),validate=new Ajv({strict:false}).compile(graphSchema);try{for(const row of corpus.cases){const raw=graphCorpus.cases[graphCorpus.identicalUnits.case]!.units[graphCorpus.identicalUnits.unit]!,units=row.flags.map(()=>({...structuredClone(raw),dependencies:[]})),graph=readCargoCompilationGraphV1({version:1,units,roots:units.map((_,index)=>index)},graphCorpus.metadata,"/repo");graph.units.forEach((unit,index)=>{unit.compilerFlags=["--cfg",row.flags[index]!];});db.exec("drop table if exists expected;create table expected(id text primary key,cfg text,bytes integer)");for(const unit of graph.units)db.query("insert into expected values(?,?,?)").run(unit.id,JSON.stringify([unit.compilerFlags[1]]),Buffer.byteLength(corpus.source));let cfgCalls=0;await admitCargoSourceBoundariesV1(graph,"/repo",{version:1,maxSourceBytes:4096,maxSourceFiles:8,maxActiveLines:100},control,{async recheck(){},async cfg(unit){cfgCalls++;return[unit.compilerFlags[1]!];},async read(path){expect(path).toBe(graph.units[0]!.entry);return new TextEncoder().encode(corpus.source);}});expect(cfgCalls,row.id).toBe(graph.units.length);expect(validate(graph),JSON.stringify(validate.errors)).toBe(true);const actual=graph.units.map(unit=>({id:unit.id,cfg:JSON.stringify(unit.compilerCfg),bytes:unit.sourceInputs.reduce((sum,input)=>sum+input.bytes,0)})).sort((left,right)=>left.id.localeCompare(right.id)),expected=db.query<{id:string;cfg:string;bytes:number},[]>("select id,cfg,bytes from expected order by id").all();expect(actual,row.id).toEqual(expected);for(const unit of graph.units)expect(unit.sourceInputs.length,row.id).toBe(1);}}finally{db.close();}
}));

const policy={version:1 as const,maxSourceBytes:65536,maxSourceFiles:64,maxActiveLines:100};
function progressGraph(units:number){const raw=graphCorpus.cases[graphCorpus.identicalUnits.case]!.units[graphCorpus.identicalUnits.unit]!;return readCargoCompilationGraphV1({version:1,units:Array.from({length:units},()=>({...structuredClone(raw),dependencies:[]})),roots:Array.from({length:units},(_,index)=>index)},{...graphCorpus.metadata,packages:graphCorpus.metadata.packages.map(row=>({...row,metadata:{semio:{"rust-source-boundary":{maxSourceBytes:65536,maxSourceFiles:64,maxActiveLines:100}}}}))},"/repo");}
function progressControl(signal:AbortSignal,publish:ResourceLeaseControl["publish"]):ResourceLeaseControl{return{signal,remainingMilliseconds:()=>60000,publish,async yieldContinuation(){}};}
function progressEvent(event:LeaseWait){expect(event.mode).toBe("shared");expect(event.elapsedMs).toBe(0);expect(event.resource.startsWith("cargo:source-admission:")).toBe(true);return JSON.parse(event.resource.slice("cargo:source-admission:".length));}

test("source admission progress vectors match an independent SQLite event oracle",async()=>{
 const validate=new Ajv({strict:false}).compile(schema.definitions.progress),db=new Database(":memory:");try{for(const row of corpus.progress.cases){let cfgCalls=0;const graph=progressGraph(row.units),source=corpus.source+row.embedded.map((_,index)=>`const _: &str = include_str!("data${index}");\n`).join(""),bytes=[new TextEncoder().encode(source),...row.embedded.map(value=>new TextEncoder().encode(value))],events:unknown[]=[];db.exec("drop table if exists units;drop table if exists reads;create table units(n integer,name text);create table reads(n integer,bytes integer)");graph.units.forEach((unit,index)=>db.query("insert into units values(?,?)").run(index+1,unit.packageName));bytes.forEach((value,index)=>db.query("insert into reads values(?,?)").run(index+1,value.byteLength));const control=progressControl(new AbortController().signal,event=>{const value=progressEvent(event);expect(validate(value),JSON.stringify(validate.errors)).toBe(true);events.push(value);});await admitCargoSourceBoundariesV1(graph,"/repo",policy,control,{async recheck(){},async cfg(_unit,received){expect(received).toBe(control);return["unit"+cfgCalls++];},async read(path,received){expect(received).toBe(control);const embedded=/data(\d+)$/u.exec(path);return embedded?bytes[Number(embedded[1])+1]!:bytes[0]!;}});const expected=db.query<{value:string},[number,number]>(`with checkpoints as (select 'cfg' phase,0 completed,0 rank union all select 'read',0,1 union all select 'read',n,2+n from reads where n % ? = 0 union all select 'complete',count(*),1000000 from reads) select json_object('version',1,'phase',phase,'unit',units.n,'units',?,'packageName',name,'readOperations',(units.n-1)*(select count(*) from reads)+completed,'files',(units.n-1)*(select count(*) from reads)+completed,'bytes',(units.n-1)*(select sum(bytes) from reads)+coalesce((select sum(bytes) from reads where n<=completed),0)) value from units cross join checkpoints order by units.n,rank`).all(corpus.progress.readCheckpoint,row.units).map(value=>JSON.parse(value.value));expect(events,row.id).toEqual(expected);expect(events.length,row.id).toBe(row.units*(3+Math.floor(bytes.length/corpus.progress.readCheckpoint)));}}finally{db.close();}
});

test("source admission awaits unit progress before cfg and preserves the supplied control",async()=>{
 let resume!:()=>void,observed!:()=>void,cfgCalls=0,reads=0;const gate=new Promise<void>(resolve=>resume=resolve),published=new Promise<void>(resolve=>observed=resolve),control=progressControl(new AbortController().signal,async event=>{if(progressEvent(event).phase==="cfg"){observed();await gate;}}),run=admitCargoSourceBoundariesV1(progressGraph(1),"/repo",policy,control,{async recheck(){},async cfg(_unit,received){expect(received).toBe(control);cfgCalls++;return[];},async read(_path,received){expect(received).toBe(control);reads++;return new TextEncoder().encode(corpus.source);}});await published;expect(cfgCalls).toBe(0);expect(reads).toBe(0);resume();await run;expect(cfgCalls).toBe(1);expect(reads).toBe(1);
});

test("source admission awaits first-read progress before its read port",async()=>{
 let resume!:()=>void,observed!:()=>void,reads=0;const gate=new Promise<void>(resolve=>resume=resolve),published=new Promise<void>(resolve=>observed=resolve),control=progressControl(new AbortController().signal,async event=>{if(progressEvent(event).phase==="read"){observed();await gate;}}),run=admitCargoSourceBoundariesV1(progressGraph(1),"/repo",policy,control,{async recheck(){},async cfg(){return[];},async read(){reads++;return new TextEncoder().encode(corpus.source);}});await published;expect(reads).toBe(0);resume();await run;expect(reads).toBe(1);
});

test("source admission refuses rejected progress and cancelled cfg before source reads",async()=>{
 for(const stop of ["observer","cancellation"]){const abort=new AbortController(),events:unknown[]=[],failure=Error("observer stopped"),control=progressControl(abort.signal,event=>{events.push(progressEvent(event));if(stop==="observer")throw failure;}),calls={cfg:0,read:0};const run=admitCargoSourceBoundariesV1(progressGraph(1),"/repo",policy,control,{async recheck(){},async cfg(){calls.cfg++;abort.abort(Error("cfg cancelled"));return[];},async read(){calls.read++;return new TextEncoder().encode(corpus.source);}});await expect(run).rejects.toThrow(stop==="observer"?"observer stopped":"cfg cancelled");expect(calls).toEqual({cfg:stop==="observer"?0:1,read:0});expect(events).toHaveLength(1);}
});

test("source admission reads a closure shared by identical units once and still refuses a tighter unit exactly",async()=>{
 const run=async(units:number,tighten:boolean)=>{const graph=progressGraph(units);if(tighten)graph.units[units-1]!.boundary={maxSourceBytes:1,maxSourceFiles:64,maxActiveLines:100};const reads:string[]=[];await admitCargoSourceBoundariesV1(graph,"/repo",policy,progressControl(new AbortController().signal,()=>{}),{async recheck(){},async cfg(){return[];},async read(path){reads.push(path);return new TextEncoder().encode(corpus.source);}});return{graph,reads};};
 const shared=await run(5,false),single=await run(1,false);expect(shared.reads).toEqual(single.reads);expect(shared.graph.units.map(unit=>unit.sourceInputs)).toEqual(shared.graph.units.map(()=>single.graph.units[0]!.sourceInputs));
 await expect(run(5,true)).rejects.toThrow("source.boundary-exceeded");
});

test("a physical read refused for the remaining budget is the crate's boundary breach, naming the crate and the crossing totals",async()=>{
 const graph=progressGraph(1),source=new TextEncoder().encode(corpus.source),limit=source.byteLength-1,unit=graph.units[0]!;unit.boundary={maxSourceBytes:limit,maxSourceFiles:64,maxActiveLines:100};
 const failure=await admitCargoSourceBoundariesV1(graph,"/repo",policy,progressControl(new AbortController().signal,()=>{}),{async recheck(){},async cfg(){return[];},async read(path,_control,request){if(source.byteLength>request.maximumBytes)throw refuseProcessV1("refused","source.read-bytes-exceeded",{file:path,observedBytes:String(source.byteLength),maximumBytes:request.maximumBytes});return source;}}).then(()=>null,(error:unknown)=>error);
 expect(isRepoErrorV1(failure)).toBe(true);
 expect(failure).toMatchObject({key:"process.source.boundary-exceeded",values:{crate:unit.packageName,files:1,maxFiles:64,bytes:source.byteLength,maxBytes:limit}});
 expect((failure as Error).cause).toMatchObject({key:"process.source.read-bytes-exceeded"});
});

test("a source that moved under the admission is admitted again from a new snapshot instead of failing the command",async()=>{
 const graph=progressGraph(1),source=new TextEncoder().encode(corpus.source);let reads=0,cfgCalls=0;
 await admitCargoSourceBoundariesV1(graph,"/repo",policy,progressControl(new AbortController().signal,()=>{}),{async recheck(){},async cfg(){cfgCalls++;return[];},async read(path){if(++reads===1)throw concurrentEditV1("identity",path,"Cargo Source changed since its earlier observation","snapshot");return source;}});
 expect(cfgCalls).toBe(2);expect(graph.units[0]!.sourceInputs.length).toBeGreaterThan(0);
});


test("only a direct build-script of the selected package may defer compiler reads",async()=>{
 const source=new TextEncoder().encode('const _: &str=include_str!(concat!(env!("OUT_DIR"), "/bindings.json"));');
 const producerSource=new TextEncoder().encode('fn main() {}');
 for(const relation of ["exact","missing-edge","foreign-package","wrong-kind","file-limit"]){
  const graph=progressGraph(2),[selected,producer]=graph.units;
  producer!.kind=relation==="wrong-kind"?"library":"build-script-run";
  producer!.entry="/repo/build.rs";
  if(relation==="foreign-package")producer!.packageId="foreign";
  if(relation!=="missing-edge")selected!.dependencies=[{unit:producer!.id,externName:"build_script",public:false,noprelude:false}];
  const deferred:DeferredCargoSourcesV1=new Map();
  const selectedPolicy=relation==="file-limit"?{...policy,maxSourceFiles:1}:policy;
  const admission=admitCargoSourceBoundariesV1(graph,"/repo",selectedPolicy,progressControl(new AbortController().signal,()=>{}),{
   async recheck(){},async cfg(){return [];},async read(path){return path===producer!.entry?producerSource:source;},
  },undefined,deferred);
  if(relation==="file-limit"){
   await expect(admission,relation).rejects.toMatchObject({key:"process.source.boundary-exceeded",values:{files:2,maxFiles:1}});
   continue;
  }
  if(relation!=="exact"){await expect(admission,relation).rejects.toThrow("source.generated-needs-compiler");continue;}
  await admission;
  expect([...deferred.get(selected!.id)!.files]).toEqual([["bindings.json",false]]);
  expect(deferred.get(selected!.id)!.authored.bytes).toBe(source.byteLength);
 }
});


test("authored source envelopes select an exact manifest, package, target and compiler kind",()=>{
 const authored={version:1 as const,maxSourceBytes:262144,maxSourceFiles:32,maxActiveLines:4000,unitLimits:[{manifest:"tool/Cargo.toml",packageName:"repo-tool",target:"repo_tool",kind:"library" as const,maxSourceBytes:1048576,maxSourceFiles:64,maxActiveLines:8000}]};
 expect(new Ajv({strict:false}).compile(schema)(authored)).toBe(true);
 const db=new Database(":memory:");
 try{
  const oracle=db.query(`SELECT min(json_extract(value,'$.maximum'),CASE WHEN value->>'manifest'='tool/Cargo.toml' AND value->>'packageName'='repo-tool' AND value->>'target'='repo_tool' AND value->>'kind'='library' THEN 1048576 ELSE 262144 END) AS cap FROM json_each(?)`).all(JSON.stringify(corpus.unitLimits));
  expect(oracle).toEqual(corpus.unitLimits.map(row=>({cap:row.expected})));
  for(const row of corpus.unitLimits)expect(effectiveCargoSourceBoundaryV1(authored,{maxSourceBytes:row.maximum,maxSourceFiles:128,maxActiveLines:16384},row).maxSourceBytes).toBe(row.expected);
 }finally{db.close();}
});

test("authored active-line overflow carries the crate and both counts before compilation",async()=>{
 const row=corpus.activeLineLimit,graph=progressGraph(1),unit=graph.units[0]!,db=new Database(":memory:");
 try{
  const expected=db.query<{lines:number},[string]>("SELECT count(*) AS lines FROM json_each(?)").get(JSON.stringify(row.lines))!;
  const run=admitCargoSourceBoundariesV1(graph,"/repo",{...policy,maxActiveLines:row.limit},progressControl(new AbortController().signal,()=>{}),{
   async recheck(){},async cfg(){return[];},async read(){return new TextEncoder().encode(row.lines.join("\n"));}
  });
  const refusal:unknown=await run.catch(error=>error);
  expect(refusal).toMatchObject({key:row.key,values:{crate:unit.packageName,lines:expected.lines,maxLines:row.limit}});
  if(!isRepoErrorV1(refusal))throw Error("Expected a structured source refusal");
  for(const [language,message] of Object.entries(row.messages))expect(renderRepoErrorV1(refusal,language)).toBe(message);
 }finally{db.close();}
});

test("source boundary pressure names only the counts between ninety percent and the limit",()=>{
  const limits={version:1 as const,maxSourceBytes:1000,maxSourceFiles:32,maxActiveLines:4000};
  expect(cargoSourceBoundaryPressureV1(limits,{files:10,bytes:900,lines:3600})).toEqual([]);
  expect(cargoSourceBoundaryPressureV1(limits,{files:30,bytes:901,lines:3601})).toEqual([{count:"files",observed:30,limit:32},{count:"bytes",observed:901,limit:1000},{count:"lines",observed:3601,limit:4000}]);
  expect(cargoSourceBoundaryPressureV1(limits,{files:33,bytes:1001,lines:4001})).toEqual([]);
  expect(cargoSourceBoundaryPressureV1(limits,{files:1,bytes:500,lines:1},0.4)).toEqual([{count:"bytes",observed:500,limit:1000}]);
  expect(cargoSourceBoundaryWarningV1("demo",{count:"bytes",observed:950,limit:1000})).toBe("warning: Rust crate demo uses 950 of 1000 bytes (95%); split it before it exceeds the limit");
});

test("embedded data counts toward the embedded ceiling, never toward the source boundary",async()=>{
 const source=new TextEncoder().encode(corpus.source+'const _: &str = include_str!("schema.json");\n'),data=new Uint8Array(source.byteLength*4).fill(120);
 const run=async(maxSourceBytes:number)=>{
  const graph=progressGraph(1),unit=graph.units[0]!;unit.boundary={maxSourceBytes,maxSourceFiles:64,maxActiveLines:100};
  await admitCargoSourceBoundariesV1(graph,"/repo",policy,progressControl(new AbortController().signal,()=>{}),{async recheck(){},async cfg(){return[];},async read(path,_control,request){const bytes=path.endsWith("schema.json")?data:source;if(bytes.byteLength>request.maximumBytes)throw refuseProcessV1("refused","source.read-bytes-exceeded",{file:path,observedBytes:String(bytes.byteLength),maximumBytes:request.maximumBytes});return bytes;}});
  return graph.units[0]!.sourceInputs;
 };
 const inputs=await run(source.byteLength);
 expect(inputs.map(input=>input.bytes).sort((a,b)=>a-b)).toEqual([source.byteLength,data.byteLength].sort((a,b)=>a-b));
 expect(rustSourceCountsV1([{bytes:source.byteLength,activeLines:3,kind:"source"},{bytes:data.byteLength,activeLines:0,kind:"embedded"}])).toEqual({files:1,bytes:source.byteLength,lines:3,embedded:{files:1,bytes:data.byteLength}});
 await expect(run(source.byteLength-1)).rejects.toMatchObject({key:"process.source.boundary-exceeded"});
});
