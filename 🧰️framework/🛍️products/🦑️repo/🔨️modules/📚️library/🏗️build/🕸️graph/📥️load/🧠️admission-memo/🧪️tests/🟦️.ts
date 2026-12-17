/** 🧠️ Contract: the closed owner admission of a selected read and the facts of each of its owners are remembered on the machine, keyed by the scope and the admission format (the hash of the admission modules and schemas and of the declared inferrer stamps only, never of the whole graph implementation or of the bytes of a discovery module); the admission is served again only while every fact it was derived from holds, a memo that no longer holds still lends the facts of the owners whose own rows hold, and a corrupt, foreign, other-format or oversized memo is a miss, never an error.
 * @see ../🟦️.ts */
import{createPathRowDecoderV1}from"../../📍️path-table/🟦️.ts";
import{expect,test}from"bun:test";
import{createHash}from"node:crypto";
import{mkdtempSync,readdirSync,readFileSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{fileURLToPath}from"node:url";
import{tmpdir}from"node:os";
import{join}from"node:path";
import ts from"typescript";
import{Database}from"bun:sqlite";
import cases from"./🧫️cases.json";
import lookupCases from"./🔣️lookup.json";
import{admissionMemoObservationDigestV1,ownersOfAdmissionMemoV1,packAdmissionMemoV1,readAdmissionMemoV1,writeAdmissionMemoV1,type AdmissionMemoV1}from"../🟦️.ts";
import{observeOwnerWithRetryV1}from"../../🛟️owner-isolation/🟦️.ts";
import{createPackedRowListBuilderV1,createPackedRowStoreV1}from"../../../../🧠️memory/🗜️packed-rows/🟨️.mjs";
import{observationsHold}from"../../../../👁️observation/🟨️.mjs";
import{graphAdmissionFormatHashV1,graphAdmissionFormatUrlsV1,graphAdmissionStampsV1,graphSelfUrlsV1}from"../../../🔐️authority/🟦️.ts";

const format="a".repeat(64);
const row=(path:string,version=1)=>({kind:"file",path,fact:{version}});
const record=(scope="s".repeat(8)):AdmissionMemoV1=>packAdmissionMemoV1({format,scope,admission:{owners:["o"],files:["o/📋️project.json"],targets:{},inputs:{},catalogProviders:[]},observations:[row("/w/o/📋️project.json"),row("/w/shared.json")],owners:[{suffix:"o\0[[],[]]",facts:{closure:1},rows:[row("/w/o/📋️project.json"),row("/w/o/src.ts")]}]});
const accept=(value:AdmissionMemoV1)=>value.format===format;
const collect=async<T>(values:AsyncIterable<T>)=>{const all:T[]=[];for await(const value of values)all.push(value);return all;};
const pages={admit:()=>undefined,facts:(entry:{facts:unknown})=>entry.facts,release:()=>undefined};
const directory=()=>mkdtempSync(join(tmpdir(),"admission-memo-"));
const LOAD=fileURLToPath(new URL("../../🟦️.ts",import.meta.url)),tree=ts.createSourceFile("load.ts",readFileSync(process.env.R140_LOAD_SOURCE??LOAD,"utf8"),ts.ScriptTarget.Latest,true);
const extract=(name:string)=>{const node=tree.statements.find((each):each is ts.FunctionDeclaration=>ts.isFunctionDeclaration(each)&&each.name?.text===name);if(!node)throw Error("Actual function required: "+name);return ts.transpileModule(ts.createPrinter().printNode(ts.EmitHint.Unspecified,node,tree).replace("export ",""),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText;};

test("one memo lookup materializes its rows once while retaining each proof branch",async()=>{
 using db=new Database(":memory:");
 const oracle=db.query("select case when ?1 or ?2 then 'memo' when ?3='different' then 'checkpoint' else 'discovery' end as outcome, case when ?1 then 0 when ?2 or ?3!='different' then 1 else 2 end as holds");
 for(const item of lookupCases.cases){
  const expected=oracle.get(item.trusted?1:0,item.held?1:0,item.checkpoint) as {outcome:string;holds:number};
  expect(expected).toEqual({outcome:item.outcome,holds:item.holds});
  let reads=0,holds=0,outcome="";const rows=[row("/memo")],other=[row("/other")];
  const entry={facts:"memo",get rows(){reads++;return [...rows];}},memo=new Map([["key",entry]]);
  const ask=Function("ownerFactsMemoV1","GRAPH_LIMITS_V1","observeOwnerWithRetryV1","ownerFactsPagesV1",extract("sameObservationRowsV1")+extract("rememberOwnerFactsV1")+extract("forgetOwnerFactV1")+extract("observeOwnerFactsMemoizedV1")+";return observeOwnerFactsMemoizedV1;")(memo,{ownerFactsMemoEntries:100},observeOwnerWithRetryV1,pages) as (input:unknown)=>Promise<unknown>;
  const result=await ask({key:"key",trust:{has:()=>item.trusted,add:()=>undefined},hold:async(value:readonly unknown[])=>{holds++;return value[0]===other[0]||item.held;},recover:async()=>item.checkpoint==="none"?undefined:{facts:"checkpoint",rows:item.checkpoint==="same"?[...rows]:other},observation:{retainObservedRowsV1:()=>undefined,captureObservedSourceInputsV1:async(observe:()=>Promise<unknown>)=>({value:await observe(),observations:[]})},observe:async()=>"discovery",outcome:(kind:string)=>{outcome=kind;}});
  expect(reads,item.name).toBe(1);expect(holds,item.name).toBe(expected.holds);expect(outcome,item.name).toBe(expected.outcome);expect(result,item.name).toBe(expected.outcome);
 }
});

test("a written memo is served for its format and scope and its observations are the caller's to hold",async()=>{
 const root=directory();try{
  const path=join(root,"s.admission.json");await writeAdmissionMemoV1(path,record(),1<<20);
  const hit=await readAdmissionMemoV1(path,"s".repeat(8),accept);
  expect(hit?.admission).toEqual(record().admission);expect([...hit!.observations]).toEqual([...record().observations]);expect(hit!.observations.length).toBe(record().observations.length);expect(hit!.observations.ids.length).toBe(hit!.observations.length);
  expect(await collect(ownersOfAdmissionMemoV1(hit!))).toEqual([{suffix:"o\0[[],[]]",facts:{closure:1},rows:[row("/w/o/📋️project.json"),row("/w/o/src.ts")]}]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the rows of an owner are stored once as indexes, an owner row the capture did not retain is appended",()=>{
 const memo=record();
 expect(memo.observations.length).toBe(3);expect(memo.owners[0]!.rows).toEqual([0,2]);
});

test("the verified memo identity detects same-size replacement with the same timestamp",async()=>{
 const root=directory(),database=new Database(":memory:");
 try{
  const path=join(root,"s.admission.json"),memo=record(),oracle=(value:AdmissionMemoV1)=>{
   const text=database.query("select group_concat(value,char(10)) as rows from (select value from json_each(?) order by key)").get(JSON.stringify(value.observations)) as {rows:string};
   return createHash("sha256").update(JSON.stringify([value.version,value.format,value.scope,value.admission])+"\n"+text.rows).digest("hex");
  };
  await writeAdmissionMemoV1(path,memo,1<<20);utimesSync(path,1,1);
  const original=await readAdmissionMemoV1(path,memo.scope,accept);
  expect(original?.observedDigest).toBe(oracle(memo));
  expect(original?.observedDigest).toBe(admissionMemoObservationDigestV1(memo));
  await original?.close();
  const updated={...memo,observations:[row("/w/o/📋️project.json",2),...memo.observations.slice(1)]};
  await writeAdmissionMemoV1(path,updated,1<<20);utimesSync(path,1,1);
  const replacement=await readAdmissionMemoV1(path,memo.scope,accept);
  expect(replacement?.storedAt).toBe(original?.storedAt);
  expect(replacement?.observedDigest).toBe(oracle(updated));
  expect(replacement?.observedDigest).not.toBe(original?.observedDigest);
  await replacement?.close();
 }finally{database.close();rmSync(root,{recursive:true,force:true});}
});

test("a memo of another admission format, another scope, a corrupt file or a missing file is a miss",async()=>{
 const root=directory();try{
  const path=join(root,"s.admission.json");await writeAdmissionMemoV1(path,record(),1<<20);
  expect(await readAdmissionMemoV1(path,"t".repeat(8),accept)).toBeUndefined();
  expect(await readAdmissionMemoV1(path,"s".repeat(8),value=>value.format==="b".repeat(64))).toBeUndefined();
  writeFileSync(path,readFileSync(path,"utf8").slice(0,40));
  expect(await readAdmissionMemoV1(path,"s".repeat(8),accept)).toBeUndefined();
  writeFileSync(path,JSON.stringify({...record(),admission:{owners:"not a list"}}));
  expect(await readAdmissionMemoV1(path,"s".repeat(8),accept)).toBeUndefined();
  writeFileSync(path,JSON.stringify({...record(),version:1}));
  expect(await readAdmissionMemoV1(path,"s".repeat(8),accept)).toBeUndefined();
  expect(await readAdmissionMemoV1(join(root,"absent.json"),"s".repeat(8),accept)).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a memo above the limit is not written and a write leaves no temporary file behind",async()=>{
 const root=directory();try{
  const path=join(root,"s.admission.json");
  expect(await writeAdmissionMemoV1(path,record(),50)).toBe(false);expect(readdirSync(root)).toEqual([]);
  expect(await writeAdmissionMemoV1(path,record(),1<<20)).toBe(true);expect(readdirSync(root)).toEqual(["s.admission.json"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the admission format changes with an admission module or a declared stamp and keeps with every other graph module and with the bytes of a discovery module",()=>{
 const hashes=(changed:string[],stamps=graphAdmissionStampsV1())=>graphAdmissionFormatHashV1(path=>(changed.some(name=>path.endsWith(name))?"changed:":"same:")+path,stamps);
 const base=hashes([]),formatPaths=graphAdmissionFormatUrlsV1().map(url=>fileURLToPath(url));
 const discovery=[fileURLToPath(new URL("../../../../📥️inference/🔎️owner-discovery/🟨️.mjs",import.meta.url)),fileURLToPath(new URL("../../../../📥️inference/🔎️owner-discovery/🕸️wasm-outputs/🟦️.ts",import.meta.url))];
 const unrelated=[...graphSelfUrlsV1().map(url=>fileURLToPath(url)),fileURLToPath(new URL("../../../../👁️observation/🟨️.mjs",import.meta.url)),...discovery].filter(path=>!formatPaths.includes(path));
 expect(unrelated.length).toBeGreaterThan(5);
 for(const path of unrelated)expect(hashes([path]),path).toBe(base);
 for(const path of formatPaths)expect(hashes([path]),path).not.toBe(base);
 expect(formatPaths.some(path=>path.includes("owner-discovery"))).toBe(false);expect(formatPaths.some(path=>path.endsWith("admission.json"))).toBe(true);
 const stamps=graphAdmissionStampsV1();
 expect(stamps.length).toBeGreaterThan(10);expect(stamps).toEqual([...stamps].sort());expect(stamps.some(stamp=>stamp==="owner-discovery=semio.graph-inferrer.owner-discovery/1"||/^owner-discovery=semio\.graph-inferrer\.owner-discovery\/[1-9][0-9]*$/.test(stamp))).toBe(true);
 for(const index of stamps.keys())expect(hashes([],stamps.map((stamp,at)=>at===index?stamp+"+":stamp)),stamps[index]).not.toBe(base);
 expect(hashes([],[...stamps].reverse().sort())).toBe(base);
});

test("a memo of another admission format misses after a format change and hits after an unrelated one",async()=>{
 const root=directory();try{
  const path=join(root,"s.admission.json"),at=(changed:string[])=>graphAdmissionFormatHashV1(file=>(changed.some(name=>file.endsWith(name))?"changed:":"same:")+file);
  const [unrelated]=graphSelfUrlsV1().map(url=>fileURLToPath(url)),discovery=fileURLToPath(new URL("../../../../📥️inference/🔎️owner-discovery/🟨️.mjs",import.meta.url)),[format0]=graphAdmissionFormatUrlsV1().map(url=>fileURLToPath(url)),remembered=at([]);
  await writeAdmissionMemoV1(path,{...record(),format:remembered},1<<20);
  for(const edited of [unrelated!,discovery]){const kept=await readAdmissionMemoV1(path,"s".repeat(8),value=>value.format===at([edited]));expect(kept,edited).toBeDefined();await kept!.close();}
  expect(await readAdmissionMemoV1(path,"s".repeat(8),value=>value.format===at([format0!]))).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("facts lent by a memo that no longer holds re-derive only the owner whose own row changed",async()=>{
 const owners=Array.from({length:6},(_,index)=>"owner-"+index),tree=new Map<string,number>(owners.map(name=>["/w/"+name+"/src",1]));
 const memoOf=new Map<string,{facts:unknown;rows:readonly unknown[]}>(),limits={ownerFactsMemoEntries:100};
 const remember=Function("ownerFactsMemoV1","GRAPH_LIMITS_V1","observeOwnerWithRetryV1","ownerFactsPagesV1",extract("rememberOwnerFactsV1")+";"+extract("forgetOwnerFactV1")+";"+extract("observeOwnerFactsMemoizedV1")+";return observeOwnerFactsMemoizedV1;")(memoOf,limits,observeOwnerWithRetryV1,pages) as (input:unknown)=>Promise<unknown>;
 const hold=async(rows:readonly {path:string;fact:{version:number}}[])=>rows.every(each=>tree.get(each.path)===each.fact.version);
 const derived:string[]=[];
 const observation={captureObservedSourceInputsV1:async(observe:()=>Promise<unknown>)=>{const value=await observe();return{value,observations:[row("/w/"+(value as {name:string}).name+"/src",tree.get("/w/"+(value as {name:string}).name+"/src"))]};},retainObservedRowsV1:()=>{}};
 const ask=(name:string)=>remember({key:"scope\0f\0"+name,hold,observation,observe:async()=>{derived.push(name);return{name};}});
 for(const name of owners)await ask(name);
 expect(derived).toEqual(owners);
 const memo=packAdmissionMemoV1({format,scope:"s".repeat(8),admission:{owners,files:[],targets:{},inputs:{},catalogProviders:[]},observations:[],owners:[...memoOf].map(([key,entry])=>({suffix:key.slice("scope\0f\0".length),facts:entry.facts,rows:entry.rows}))});
 memoOf.clear();derived.length=0;
 for await(const owner of ownersOfAdmissionMemoV1(memo))memoOf.set("scope\0f\0"+owner.suffix,{facts:owner.facts,rows:owner.rows});
 tree.set("/w/owner-3/src",2);
 for(const name of owners)await ask(name);
 expect(derived).toEqual(["owner-3"]);
});

test("the selected inventory checks the registry scope, then asks the memo, derives only on a miss and remembers what it derived, keyed by the admission format",()=>{
 const source=readFileSync(process.env.R140_LOAD_SOURCE??join(import.meta.dir,"..","..","🟦️.ts"),"utf8"),inventory=source.indexOf("const inventory=async(");
 const scope=source.indexOf("ownerRegistryDigestV1(readBuildOwnerRegistryV1(",inventory),read=source.indexOf("readAdmissionMemoV1(memoPath,scope",inventory),derive=source.indexOf("captureObservedSourceInputsV1(",read),write=source.indexOf("writeAdmissionMemoV1(memoPath,",derive);
 expect(inventory).toBeGreaterThan(0);expect(scope).toBeGreaterThan(inventory);expect(read).toBeGreaterThan(scope);expect(derive).toBeGreaterThan(read);expect(write).toBeGreaterThan(derive);
 expect(source).toContain("remembered===undefined&&selected&&scope&&captured!==undefined");
 expect(source).toContain("value.format===loadedGraphAdmissionFormatV1");
 const checked=source.indexOf("await buildGraphSourceFactsHoldV1(lent.observations",read),seed=source.indexOf("ownersOfAdmissionMemoV1(lent,known)",checked);
 expect(checked).toBeGreaterThan(read);expect(seed).toBeGreaterThan(checked);expect(source.slice(seed,derive)).toMatch(/finally\s*\{\s*await lent\?\.close\(\);/u);
 expect(source).toContain("ownerFactsPagesV1.admit(entry)");expect(source).not.toContain("readFile(memoPath");
 expect(source.slice(inventory,write)).not.toContain("loadedGraphModuleAuthorityV1");
});


test("only a cold owner with integer row positions borrows the corresponding observations",async()=>{
 const db=new Database(":memory:");
 try{
  const oracle=db.query(`SELECT json_extract(owner.value,'$.suffix') AS suffix FROM json_each(?) owner
   WHERE owner.type='object' AND json_type(owner.value,'$.rows')='array'
   AND json_extract(owner.value,'$.suffix') NOT IN (SELECT value FROM json_each(?))
   AND NOT EXISTS (SELECT 1 FROM json_each(owner.value,'$.rows') pos WHERE pos.type!='integer' OR pos.value<0 OR pos.value>=?)
   ORDER BY owner.key`).all(JSON.stringify(cases.owners),JSON.stringify(cases.known),cases.observations.length);
  expect(oracle).toEqual(cases.expected.map(({suffix})=>({suffix})));
  let reads=0;
  const observations=new Proxy(cases.observations,{get(target,key,receiver){if(typeof key==="string"&&/^\d+$/.test(key))reads++;return Reflect.get(target,key,receiver);}});
  const memo={...record(),owners:cases.owners,observations} as unknown as AdmissionMemoV1;
  expect(await collect(ownersOfAdmissionMemoV1(memo,new Set(cases.known)))).toEqual(cases.expected);
  expect(reads).toBe(3);
 }finally{db.close();}
});

test("packing never serializes a row: the owners that hold the instances of the capture, equal copies and new rows are all numbered by their columns",()=>{
 let encodings=0;
 const make=(path:string)=>({kind:"exists",path,fact:true,toJSON(){encodings++;return {kind:"exists",path,fact:true};}}),rows=[make("a"),make("b")];
 const shared=packAdmissionMemoV1({...record(),observations:rows,owners:[{suffix:"x",facts:1,rows:[rows[1]!,rows[0]!]},{suffix:"y",facts:2,rows:[rows[0]!]}]});
 expect(shared.owners.map(owner=>owner.rows)).toEqual([[1,0],[0]]);expect(encodings).toBe(0);
 const other=packAdmissionMemoV1({...record(),observations:rows,owners:[{suffix:"x",facts:1,rows:[make("b"),make("c"),make("b")]}]});
 expect(other.owners[0]!.rows).toEqual([1,2,1]);expect(other.observations.length).toBe(3);expect(encodings).toBe(0);
});

test("the row index of a pack equals an independent index by text, for shared instances, equal copies and new rows",()=>{
 const universe=Array.from({length:60},(_,at)=>row("/w/f"+(at%45)+".ts",at%3)),texts=universe.map(each=>JSON.stringify(each));
 let seed=7;const next=(limit:number)=>(seed=(seed*1103515245+12345)%2147483648)%limit;
 const observations=universe.slice(0,40),owners=Array.from({length:30},(_,owner)=>({suffix:"o"+owner,facts:owner,rows:Array.from({length:25},()=>{const pick=next(universe.length);return next(3)===0?JSON.parse(JSON.stringify(universe[pick])):universe[pick]!;})}));
 const memo=packAdmissionMemoV1({...record(),observations,owners});
 const oracle=observations.map(each=>JSON.stringify(each)),index=new Map<string,number>();oracle.forEach((text,at)=>{if(!index.has(text))index.set(text,at);});
 const expected=owners.map(owner=>owner.rows.map(each=>{const text=JSON.stringify(each);let found=index.get(text);if(found===undefined){found=oracle.push(text)-1;index.set(text,found);}return found;}));
 expect(memo.owners.map(owner=>owner.rows)).toEqual(expected);expect(memo.observations.map(each=>JSON.stringify(each))).toEqual(oracle);
 for(const owner of memo.owners)for(const at of owner.rows)expect(at).toBeLessThan(memo.observations.length);
 expect(texts.length).toBe(universe.length);
});

test("a memo is written in chunks to the exact bytes of its JSON, and a memo above the limit stops writing at once",async()=>{
 const root=directory();try{
  const path=join(root,"big.admission.json"),rows=Array.from({length:4000},(_,at)=>row("/w/"+"x".repeat(900)+at,at)),memo=packAdmissionMemoV1({...record(),observations:rows,owners:[{suffix:"o",facts:{closure:"🧬".repeat(10)},rows:rows.slice(0,3000)},{suffix:"p",facts:null,rows:[]}]});
  const text=JSON.stringify(memo);expect(text.length).toBeGreaterThan(3*(1<<20));
  expect(await writeAdmissionMemoV1(path,memo,Buffer.byteLength(text))).toBe(true);
  const stored=JSON.parse(readFileSync(path,"utf8")),decode=createPathRowDecoderV1(stored.inventory)!;
  expect(stored.observations.map(decode)).toEqual(JSON.parse(text).observations);expect({...stored,inventory:undefined,observations:undefined,owners:undefined}).toEqual({...JSON.parse(text),inventory:undefined,observations:undefined,owners:undefined});expect(stored.owners).toEqual(JSON.parse(text).owners);expect(readFileSync(path).length).toBeLessThan(text.length);
  const size=readFileSync(path).length;rmSync(path);
  expect(await writeAdmissionMemoV1(path,memo,size-1)).toBe(false);expect(readdirSync(root)).toEqual([]);
  expect(await writeAdmissionMemoV1(path,memo,1<<20)).toBe(false);expect(readdirSync(root)).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the owner facts a process remembers share one row instance per distinct row, so retention follows the distinct rows and not the owners",async()=>{
 const universe=Array.from({length:4000},(_,at)=>row("/w/dir/"+at+".ts",at)),owners=Array.from({length:200},(_,owner)=>"owner-"+owner);
 const memoOf=new Map<string,{facts:unknown;rows:readonly unknown[]}>(),limits={ownerFactsMemoEntries:100};
 const ask=Function("ownerFactsMemoV1","GRAPH_LIMITS_V1","observeOwnerWithRetryV1","ownerFactsPagesV1",extract("rememberOwnerFactsV1")+";"+extract("forgetOwnerFactV1")+";"+extract("observeOwnerFactsMemoizedV1")+";return observeOwnerFactsMemoizedV1;")(memoOf,limits,observeOwnerWithRetryV1,pages) as (input:unknown)=>Promise<unknown>;
 const{shareObservationRowsV1}=await import("../../../../👁️observation/🟨️.mjs");
 const observation={captureObservedSourceInputsV1:async(observe:()=>Promise<unknown>)=>({value:await observe(),observations:[]}),retainObservedRowsV1:()=>{},shareObservationRowsV1};
 const fresh=(owner:number)=>JSON.parse(JSON.stringify(Array.from({length:500},(_,at)=>universe[(owner*37+at)%universe.length])));
 for(const [owner,name] of owners.entries()){
  await ask({key:"scope\0f\0"+name,hold:async()=>true,observation,observe:async()=>({name}),recover:async()=>({facts:{name},rows:fresh(owner)})});
 }
 expect(memoOf.size).toBe(limits.ownerFactsMemoEntries);
 const rows=[...memoOf.values()].flatMap(entry=>entry.rows),distinct=new Set(rows);
 expect(rows.length).toBe(100*500);expect(distinct.size).toBeLessThanOrEqual(universe.length);
 const byText=new Map<string,unknown>();for(const each of rows){const text=JSON.stringify(each);expect(byText.get(text)??each).toBe(each);byText.set(text,each);}
});

test("a memo is read as a stream: a foreign format is refused before its observations are read, and a reader that stops early releases the file",async()=>{
 const root=directory();try{
  const path=join(root,"s.admission.json"),owners=Array.from({length:50},(_,at)=>({suffix:"o"+at+"\0[[],[]]",facts:{closure:at},rows:[0]}));
  const big=packAdmissionMemoV1({format,scope:"s".repeat(8),admission:{owners:["o"],files:[],targets:{},inputs:{},catalogProviders:[]},observations:[row("/w/a")],owners:owners.map(owner=>({...owner,rows:[row("/w/a")]}))});
  await writeAdmissionMemoV1(path,big,1<<24);
  let asked=0;
  expect(await readAdmissionMemoV1(path,"s".repeat(8),value=>{asked++;expect(value.observations).toEqual([]);return false;})).toBeUndefined();expect(asked).toBe(1);
  const hit=await readAdmissionMemoV1(path,"s".repeat(8),accept);
  const seen:string[]=[];for await(const owner of ownersOfAdmissionMemoV1(hit!)){seen.push(owner.suffix);if(seen.length===3)break;}
  expect(seen).toEqual(owners.slice(0,3).map(owner=>owner.suffix));await hit!.close();await hit!.close();
  const again=await readAdmissionMemoV1(path,"s".repeat(8),accept);expect((await collect(ownersOfAdmissionMemoV1(again!))).map(owner=>owner.suffix)).toEqual(owners.map(owner=>owner.suffix));
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the observations of a read memo are verified in chunks and judged exactly as the array of the same rows, stale rows included",async()=>{
 const root=directory(),files=Array.from({length:23},(_,at)=>join(root,"f"+at+".txt"));
 try{
  files.forEach((file,at)=>writeFileSync(file,"x"+at));
  const rows=files.map(file=>({kind:"exists",path:file,fact:true})),pack=(list:readonly {kind:string;path:string;fact:unknown}[])=>{const builder=createPackedRowListBuilderV1(createPackedRowStoreV1());for(const each of list)builder.push(each.kind,each.path,each.fact);return builder.finish();};
  const run=async(source:unknown,chunk:number,exhaustive:boolean)=>{const stale:string[]=[],verified:number[]=[];const holds=await observationsHold(source as never,64,new Set(),new Set(),undefined,each=>stale.push(each.path),count=>verified.push(count),exhaustive,undefined,chunk);return{holds,stale:stale.sort(),verified};};
  for(const chunk of [1,5,23,100]){
   const whole=await run(rows,chunk,false),chunked=await run(pack(rows),chunk,false);
   expect(whole.holds).toBe(true);expect(chunked.holds).toBe(true);expect(chunked.verified.at(-1)).toBe(rows.length);expect(chunked.verified).toEqual([...chunked.verified].sort((a,b)=>a-b));
  }
  rmSync(files[3]!);rmSync(files[17]!);
  for(const chunk of [1,5,23,100]){
   const array=await run(rows,chunk,true),packed=await run(pack(rows),chunk,true);
   expect(packed.holds).toBe(false);expect(array.holds).toBe(false);expect(packed.stale).toEqual([files[3]!,files[17]!].sort());expect(packed.stale).toEqual(array.stale);
   const first=await run(pack(rows),chunk,false);expect(first.holds).toBe(false);expect(first.stale.length).toBeGreaterThan(0);expect(first.stale.length).toBeLessThanOrEqual(2);
  }
  expect(await observationsHold(pack([]) as never)).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the owners of a read memo resolve their rows from the packed observations, a row that is out of range or missing refuses the owner",async()=>{
 const path=join(directory(),"s.admission.json"),observations=[row("/w/a.json"),row("/w/b.json",2),row("/w/c.json",3)],memo=packAdmissionMemoV1({format,scope:"s".repeat(8),admission:{owners:["o"],files:["o/📋️project.json"],targets:{},inputs:{},catalogProviders:[]},observations,owners:[{suffix:"o\0[[],[]]",facts:{n:1},rows:[observations[2]!,observations[0]!]},{suffix:"p\0[[],[]]",facts:{n:2},rows:[observations[1]!]}],store:createPackedRowStoreV1()});
 expect(await writeAdmissionMemoV1(path,memo,2**30)).toBe(true);
 const read=(await readAdmissionMemoV1(path,"s".repeat(8),accept))!,owners=await collect(ownersOfAdmissionMemoV1(read));
 expect(owners.map(owner=>owner.suffix)).toEqual(["o\0[[],[]]","p\0[[],[]]"]);expect(owners[0]!.rows).toEqual([observations[2],observations[0]]);expect(owners[1]!.rows).toEqual([observations[1]]);
 const bad=await collect(ownersOfAdmissionMemoV1({observations:read.observations,owners:[{suffix:"x",facts:1,rows:[0,3]},{suffix:"y",facts:1,rows:[-1]},{suffix:"z",facts:1,rows:[1]}]}));
 expect(bad.map(owner=>owner.suffix)).toEqual(["z"]);
 expect((await collect(ownersOfAdmissionMemoV1({observations,owners:[{suffix:"w",facts:1,rows:[2]}]}))).map(owner=>owner.rows)).toEqual([[observations[2]]]);
 await read.close();
});
