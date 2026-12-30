/** 🔚️ Contract: the collection drops a piece of the live output of a command once it was neither stored nor read for an hour, judged by its content, a bounded pass at a time; everything else stays. A shared fixture and an independent Python model judge the decision, real stores in temporary folders the collection. */
import {afterAll,expect,test} from "bun:test";
import {createHash,randomBytes} from "node:crypto";
import {mkdir,mkdtemp,readFile,rm,stat,utimes,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {createCasSlicerV1,type CasSlicerV1} from "../../../🗄️cas/⏳️slices/🟦️.ts";
import {decodeCheckoutTestChunkV1,encodeCheckoutTestChunkV1,CHECKOUT_TEST_POLICY_V1,type CheckoutTestChunkV1} from "../../../🌐️remote-execution/🚀️offload/🔬️checkout-test/📐️policy/🟦️.ts";
import checkoutSchema from "../../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🧬️schema/🔣️.json" with {type:"json"};
import {encodeProtobufV1,REAPI_V1} from "../../../🌐️remote-execution/📡️wire/📦️protobuf/🟦️.ts";
import {collectRemoteCacheDirectoryV1} from "../../🧹️collector/🟦️.ts";
import {RemoteCacheStoreV1,type RemoteCacheStoreOptionsV1} from "../../💾️store/🟦️.ts";
import {writeRemoteCacheMetaV1} from "../../🏷️retention/🟦️.ts";
import {RemoteCacheEndedOutputV1,remoteCacheEndedOutputPieceV1,REMOTE_CACHE_ENDED_OUTPUT_POLICY_V1,type RemoteCacheEndedCandidateV1,type RemoteCacheEndedPassV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

type CaseV1=Readonly<{name:string;error:unknown;output?:boolean;extra?:string;exitCode?:number;declared?:boolean;referenced?:boolean;claimed?:boolean;storedSeconds:number;readSeconds:number;expected:string}>;

const python=testPythonV1(),oracle=join(import.meta.dir,"🐍️.py"),HOUR=3600000,folders:string[]=[];
afterAll(async()=>{for(const folder of folders)await rm(folder,{recursive:true,force:true});});

const keyOf=(name:string)=>createHash("sha256").update(name).digest("hex");
const relative=(key:string)=>`main/ac/${key.slice(0,2)}/${key}`;
const chunk=(index:number,data="bGluZQo="):CheckoutTestChunkV1=>({version:1,nonce:"758137d572d785440752d7492a7bd6f9",index,offset:index*5,origin:"g1-m21",data,last:false});
const pieceValue=(index:number,data?:string):Uint8Array=>encodeProtobufV1(REAPI_V1.actionResult,{stderr_raw:encodeCheckoutTestChunkV1(chunk(index,data)),exit_code:0});
const noteValue=(name:string):Uint8Array=>encodeProtobufV1(REAPI_V1.actionResult,{stderr_raw:new TextEncoder().encode(JSON.stringify({version:1,roots:[name]})),exit_code:0});

const temporary=async()=>{const folder=await mkdtemp(join(tmpdir(),"ended-"));folders.push(folder);return folder;};
const plant=async(root:string,key:string,value:Uint8Array,row:Readonly<{storedAt:number;accessed:number;refs?:readonly string[];declared?:boolean;sidecar?:boolean}>)=>{
 const path=join(root,...relative(key).split("/"));await mkdir(dirname(path),{recursive:true});await writeFile(path,value);await utimes(path,row.accessed/1000,row.accessed/1000);
 if(row.sidecar===false)return;
 await mkdir(join(root,".tmp"),{recursive:true});
 await writeRemoteCacheMetaV1(root,join(root,".tmp"),relative(key),{version:1,slot:key,storedAt:row.storedAt,refs:row.refs??[],...row.declared?{declaration:{version:2,kind:"rust-unit",toolchain:keyOf("toolchain"),sources:[],externs:[]}}:{}});
};
const present=(root:string,key:string)=>stat(join(root,...relative(key).split("/"))).then(()=>true,()=>false);
const retention={minimumAgeMilliseconds:86400000,targetHours:48,consistencyBatch:4096,dropLogBytes:67108864};
const openStore=async(extra:Partial<RemoteCacheStoreOptionsV1>={})=>{
 const directory=await temporary(),store=await RemoteCacheStoreV1.open({directory,maximumBytes:1<<30,maximumEntryBytes:1<<20,maximumAgeMilliseconds:0,snapshotMilliseconds:0,startupScan:"await",retention,...extra});
 await store.collect();
 return {store,root:join(directory,"v1")};
};
const journalOf=async(root:string)=>(await readFile(join(root,".retention","evictions.jsonl"),"utf8").catch(()=>"")).split("\n").filter(Boolean).map(line=>JSON.parse(line) as Record<string,unknown>);

const model=()=>{const run=Bun.spawnSync([python!,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify(fixture)),stdout:"pipe",stderr:"pipe"});expect(run.exitCode,new TextDecoder().decode(run.stderr)).toBe(0);return JSON.parse(new TextDecoder().decode(run.stdout)) as {value:string;verdict:string}[];};

test.skipIf(!python)("a real store drops and keeps every case of the shared fixture as the independent Python model decides",async()=>{
 const cases=fixture.cases as readonly CaseV1[],answers=model(),claimed=new Set(cases.filter(row=>row.claimed).map(row=>keyOf(row.name)));
 const {store,root}=await openStore({claimed:(_namespace,_kind,key)=>claimed.has(key)}),now=Date.now();
 for(const [index,row] of cases.entries())await plant(root,keyOf(row.name),Buffer.from(answers[index]!.value,"base64"),{storedAt:now-row.storedSeconds*1000,accessed:now-row.readSeconds*1000,declared:row.declared===true,refs:row.referenced?[keyOf("blob")]:[]});
 await store.scan(8);await store.collect();
 for(const [index,row] of cases.entries()){
  const got=await present(root,keyOf(row.name))?"keep":"drop";
  expect(answers[index]!.verdict,`model: ${row.name}`).toBe(row.expected);
  if(row.output!==true)expect(got,row.name).toBe(row.expected);
  else expect(remoteCacheEndedOutputPieceV1(Buffer.from(answers[index]!.value,"base64")),row.name).toBe(false);
 }
 await store.close();
});

test("the piece of the cache is the chunk of the checkout test offload",()=>{
 expect(schema.definitions.Piece).toEqual(checkoutSchema.definitions.Chunk as never);
 expect(REMOTE_CACHE_ENDED_OUTPUT_POLICY_V1.maximumPieceBytes).toBe(CHECKOUT_TEST_POLICY_V1.stream.maximumChunkBytes*2);
 expect(REMOTE_CACHE_ENDED_OUTPUT_POLICY_V1.idleMilliseconds).toBe(HOUR);
 const largest=Buffer.alloc(CHECKOUT_TEST_POLICY_V1.stream.maximumChunkBytes,7).toString("base64");
 expect(remoteCacheEndedOutputPieceV1(pieceValue(4095,largest))).toBe(true);
 const good=chunk(3),corpus:unknown[]=[good,{...good,data:""},{...good,last:true},{...good,version:2},{...good,nonce:"x"},{...good,index:-1},{...good,offset:1.5},{...good,origin:""},{...good,data:"*"},{...good,last:"no"},{...good,more:1},{version:1,roots:[]},[],null,3,{...good,data:"A".repeat(40000)}];
 for(const field of Object.keys(good)){const less:Record<string,unknown>={...good};delete less[field];corpus.push(less);}
 for(const value of corpus){
  const bytes=new TextEncoder().encode(JSON.stringify(value));
  expect(remoteCacheEndedOutputPieceV1(encodeProtobufV1(REAPI_V1.actionResult,{stderr_raw:bytes,exit_code:0})),JSON.stringify(value).slice(0,200)).toBe(decodeCheckoutTestChunkV1(bytes)!==undefined);
 }
 expect(remoteCacheEndedOutputPieceV1(new Uint8Array([58,200]))).toBe(false);
 expect(remoteCacheEndedOutputPieceV1(new Uint8Array())).toBe(false);
});

const rowsOf=(count:number,notes:number)=>Array.from({length:count},(_,index):RemoteCacheEndedCandidateV1&{note:boolean}=>({key:`k${index}`,size:200,accessed:0,stamp:1,declared:false,referenced:false,note:index<notes}));
const passOf=(rows:ReturnType<typeof rowsOf>,reads:string[],extra:Partial<RemoteCacheEndedPassV1>={}):RemoteCacheEndedPassV1=>({extent:rows.length,at:position=>rows[position],read:async key=>{reads.push(key);return rows[Number(key.slice(1))]!.note?noteValue(key):pieceValue(1);},now:2*HOUR,...extra});

test("a pass is bounded by count and time, can be cancelled and reads a value that is no piece only once",async()=>{
 const rules={...REMOTE_CACHE_ENDED_OUTPUT_POLICY_V1,valuesPerPass:10,readWidth:4,rememberedKeys:100},rows=rowsOf(35,5),reads:string[]=[],judge=new RemoteCacheEndedOutputV1(rules),gone=new Set<string>();
 const run=async()=>{const before=reads.length,ended=await judge.judge({...passOf(rows,reads),at:position=>gone.has(rows[position]!.key)?undefined:rows[position]});for(const key of ended.keys())gone.add(key);return {read:reads.length-before,ended:ended.size};};
 expect(await run()).toEqual({read:10,ended:5});
 expect([await run(),await run(),await run()].map(row=>row.ended)).toEqual([10,10,5]);
 expect(gone.size).toBe(30);
 expect(await run()).toEqual({read:0,ended:0});
 expect(reads.length).toBe(35);
 expect(judge.remembered).toBe(5);
 let ticks=0;
 expect((await new RemoteCacheEndedOutputV1({...rules,valuesPerPass:1000,passMilliseconds:5}).judge(passOf(rowsOf(100,0),[],{clock:()=>ticks++}))).size).toBe(4);
 let calls=0;
 const cancelled:string[]=[];
 expect((await new RemoteCacheEndedOutputV1({...rules,readWidth:1}).judge(passOf(rowsOf(100,0),cancelled,{stopped:()=>++calls>3}))).size).toBe(3);
 expect(cancelled.length).toBe(3);
 let open=0,most=0;
 await new RemoteCacheEndedOutputV1({...rules,valuesPerPass:100}).judge(passOf(rowsOf(50,0),[],{width:3,read:async()=>{most=Math.max(most,++open);await Promise.resolve();open--;return pieceValue(1);}}));
 expect(most).toBe(3);
});

test("more values that are no piece than it remembers do not starve the pieces behind them",async()=>{
 const judge=new RemoteCacheEndedOutputV1({...REMOTE_CACHE_ENDED_OUTPUT_POLICY_V1,valuesPerPass:10,rememberedKeys:4}),rows=rowsOf(40,30),reads:string[]=[],found=new Set<string>();
 for(let pass=0;pass<4;pass++)for(const key of (await judge.judge(passOf(rows,reads))).keys())found.add(key);
 expect(found.size).toBe(10);
 expect(judge.remembered).toBe(4);
});

test("some hundred ended pieces leave a real store over several bounded passes while the notes stay",async()=>{
 const pieces=Array.from({length:300},(_,index)=>keyOf(`piece-${index}`)),notes=Array.from({length:30},(_,index)=>keyOf(`note-${index}`));
 const {store,root}=await openStore({endedOutput:{...REMOTE_CACHE_ENDED_OUTPUT_POLICY_V1,valuesPerPass:100,passMilliseconds:600000}}),old=Date.now()-2*HOUR;
 await Promise.all(pieces.map((key,index)=>plant(root,key,pieceValue(index),{storedAt:old,accessed:old,sidecar:index%2===0})));
 for(const key of notes)await plant(root,key,noteValue(key),{storedAt:old,accessed:old});
 await store.scan(32);
 const left:number[]=[];
 for(let pass=0;pass<6;pass++){await store.collect();left.push(store.usage().entries);}
 expect(left[0]).toBeGreaterThan(200);
 expect(left[0]).toBeLessThan(330);
 expect(left[1]).toBeLessThan(left[0]!);
 expect(left[2]).toBeLessThan(left[1]!);
 expect(left.slice(-2)).toEqual([30,30]);
 for(const key of notes)expect(await present(root,key)).toBe(true);
 expect(store.usage().retained!.drops).toEqual({dangling:0,stale:0,age:0,budget:0,"ended-output":300});
 expect(store.usage().retained!.medianAgeMilliseconds).toBeNull();
 const journal=await journalOf(root),collections=journal.filter(row=>row.kind==="collection");
 expect(collections.length).toBeGreaterThanOrEqual(3);
 expect(collections.reduce((sum,row)=>sum+((row.reasons as Record<string,number>)["ended-output"]??0),0)).toBe(300);
 expect(journal.filter(row=>row.kind==="drop")).toEqual([]);
 expect(store.recentlyDropped("main","ac",pieces[0]!)).toBe(false);
 await store.close();
},300000);

test("a piece read or replaced between judging and removal stays",async()=>{
 let armed=false,done=false,between:(()=>Promise<void>)|undefined;
 const slicer=():CasSlicerV1=>{const inner=createCasSlicerV1(8);return {turn:()=>{if(armed&&!done){done=true;return between!();}return inner.turn();},longestMilliseconds:()=>inner.longestMilliseconds(),turns:()=>inner.turns()};};
 const {store,root}=await openStore({slicer,onStep:point=>{if(point==="before-unlink")armed=true;}}),old=Date.now()-2*HOUR,keys=Array.from({length:8},(_,index)=>keyOf(`held-${index}`));
 for(const [index,key] of keys.entries())await plant(root,key,pieceValue(index),{storedAt:old,accessed:old});
 await store.scan(8);
 let read="",replaced="";
 between=async()=>{
  const standing:string[]=[];for(const key of keys)if(await present(root,key))standing.push(key);
  [read,replaced]=[standing[0]!,standing[1]!];
  expect(await store.read("main","ac",read)).toBeDefined();
  await store.put("main","ac",replaced,(async function*(){yield pieceValue(99);})(),{mode:"replace"});
 };
 await store.collect();
 expect(done).toBe(true);
 expect(await present(root,read)).toBe(true);
 expect(await present(root,replaced)).toBe(true);
 expect(store.usage().entries).toBe(2);
 await store.close();
});

test("the collection of a directory from outside counts ended output on its own",async()=>{
 const root=await temporary(),old=Date.now()-2*HOUR;
 for(let index=0;index<20;index++)await plant(root,keyOf(`outside-${index}`),pieceValue(index),{storedAt:old,accessed:old});
 await plant(root,keyOf("outside-note"),noteValue("x"),{storedAt:old,accessed:old});
 const request={root,maximumBytes:1<<30,maximumAgeMilliseconds:0,verifyResults:true};
 const planned=await collectRemoteCacheDirectoryV1({...request,dryRun:true}),applied=await collectRemoteCacheDirectoryV1({...request,dryRun:false});
 for(const outcome of [planned,applied])expect(outcome.locked?undefined:outcome.value.removed).toMatchObject({entries:20,"ended-output":20,age:0,budget:0});
 expect(await present(root,keyOf("outside-note"))).toBe(true);
});
