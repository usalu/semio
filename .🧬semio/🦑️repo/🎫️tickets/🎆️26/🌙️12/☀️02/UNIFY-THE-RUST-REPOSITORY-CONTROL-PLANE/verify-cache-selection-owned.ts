import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {spawn} from "node:child_process";
import {once} from "node:events";
import {createInterface} from "node:readline";
import {readProcessTableV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🪓️termination/🟦️.ts";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {semioActionKeyV1,semioSelectFilesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🟦️.ts";
import {withNativeSemioCacheSelectionsV1,decodeCacheSelectionV1,encodeCacheSelectionInventoryV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/📥️cache-inputs/🔍️selection/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/📥️cache-inputs/🔍️selection/🔣️.json" with {type:"json"};
const policy=schema.definitions.Port.const;
const executable=process.env.SEMIO_TEST_SELECTION_WORKER;
if(!executable)throw Error("Exact optimized selection worker required");
process.env.SEMIO_TOOL_REPO=executable;
process.env.SEMIO_ADMITTED_CACHE_SELECTION="1";
process.env.SEMIO_ADMITTED_GRAPH_WORKER="1";
const paths=Object.freeze(Array.from({length:policy.minimumInventoryPaths},(_,i)=>`a/${i.toString().padStart(6,"0")}.${i%11===0?"ts":"txt"}`).concat(["a/probe.ts","a/𐀀.ts","a/\ue000.ts","missing.rs"]).sort());
const include=["**/*.ts","**/*.rs","**/observed.txt"],exclude=["a/000000.ts"];
const withOriginal=(body:Parameters<typeof withScriptProcessEnvelope<void>>[1])=>withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:semio-cache-selection",maximumElapsedMilliseconds:10000},{proof:"semio-cache-inputs"},Date.now()),body);

test("issued selection preserves cache key rows, falls back once and retires its owned process",()=>withOriginal(async original=>{
 const control=createIssuedResourceControlV1(original,"test:semio-cache-selection",7500);
 await withNativeSemioCacheSelectionsV1(process.cwd(),original,control,async select=>{
  expect(select).toBeDefined();
  const retained=semioSelectFilesV1(paths,include,exclude),native=await select!(paths,include,exclude,control.signal);
  expect(native).toEqual(retained);
  const key=(files:readonly string[])=>semioActionKeyV1({task:"app:probe",execution:{kind:"noop"},args:[],outputs:[],files:files.map(path=>[path,"sha"]),environment:[],dependencies:[]});
  expect(key(native!)).toBe(key(retained));
  expect(await select!(paths,include,["!a/**"],control.signal)).toBeUndefined();
  expect(await select!(paths,["a/probe.ts"],[],control.signal)).toEqual(["a/probe.ts"]);
  await expect(select!([...paths],include,exclude,control.signal)).rejects.toThrow("Invalid Semio cache selection exchange");
 });
}));


const seal=process.env.SEMIO_TEST_SELECTION_REAL_SOURCE;
if(seal)test("physical owned channel pairs large Semio cache selections",()=>withOriginal(async original=>{
 const raw=readFileSync(join(seal,".snapshot.rows")),receipt=JSON.parse(readFileSync(join(seal,".snapshot.json"),"utf8"));
 expect(createHash("sha256").update(raw).digest("hex")).toBe(receipt.digest);
 const inventory=raw.toString("utf8").split("\n").filter(line=>line.startsWith("f\t")).map(line=>line.split("\t")[1]!).sort();
 const project=JSON.parse(readFileSync(join(seal,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/📋️project.json"),"utf8"));
 const include=project.targets["test-discover"].inputs.filter((pattern:string)=>pattern.startsWith("{workspaceRoot}/")).map((pattern:string)=>pattern.slice("{workspaceRoot}/".length));
 const control=createIssuedResourceControlV1(original,"test:semio-cache-full-inventory",9000);
 const old:number[]=[],first:number[]=[],warm:number[]=[];
 const subject=(rows:string[])=>createHash("sha256").update(JSON.stringify(rows)).digest("hex");
 const retained=()=>{
  const start=performance.now(),rows=semioSelectFilesV1(inventory,include,[]);
  old.push(performance.now()-start);
  return subject(rows);
 };
 const native=()=>{
  const start=performance.now();
  return withNativeSemioCacheSelectionsV1(process.cwd(),original,control,async select=>{
   const rows=await select!(inventory,include,[],control.signal);
   first.push(performance.now()-start);
   const reuse=performance.now();
   const again=await select!(inventory,include,[],control.signal);
   warm.push(performance.now()-reuse);
   expect(again).toEqual(rows!);
   return subject(rows!);
  });
 };
 for(let i=0;i<5;i++){
  if(i%2===0){const value=retained();expect(await native()).toBe(value);}
  else{const value=await native();expect(retained()).toBe(value);}
 }
 const statistics=(samples:number[])=>({samples,median:[...samples].sort((a,b)=>a-b)[samples.length>>1]});
 console.log(JSON.stringify({version:1,digest:receipt.digest,retained:statistics(old),nativeFirst:statistics(first),nativeWarm:statistics(warm)}));
}),12000);


test("compares the portable native boundary with actual Bun glob matches at multiple depths",async()=>{
 const names=["a",".a","a.x","a.b","b","aaa","x","foo","foobar","a-a","01","𐀀","é","a\nb","a\rb","😀","a\\b","[a]","(b)"];
 const inventory=[...new Set(names.flatMap(name=>[name,`a/${name}`,`foo/a/${name}`,`a/b/c/${name}`]))].sort();
 const patterns=["**","*","a","a.x","**/*","a/*","**/a","**/foo","a/**","**/**","**/**/a","a/**/a.*","a/*/a/**","a/*.*","a*","*a","*a*","a*.*","*.x","*/foo","**/😀","**/é","**/a.x","**/a*/a*","foo/**/foo","**/0*","**/.a"];
 const deferred=["!**","a**a","***","x/a**","**/*?","**/{a,b}","**/[ab]","**/a\\*"];
 const child=spawn(executable,[policy.argument],{stdio:["pipe","pipe","pipe"]}),exit=once(child,"exit"),line=createInterface({input:child.stdout})[Symbol.asyncIterator]();
 const send=(text:string)=>new Promise<void>((ok,reject)=>child.stdin.write(text,error=>error?reject(error):ok()));
 const query=async(include:string[],exclude:string[])=>{
  await send(JSON.stringify({version:1,kind:"query",include,exclude})+"\n");
  return JSON.parse((await line.next()).value);
 };
 try{
  expect((await line.next()).value).toBe(policy.ready);
  await send((await encodeCacheSelectionInventoryV1(inventory,new AbortController().signal))!);
  expect(JSON.parse((await line.next()).value).kind).toBe("ready");
  for(const pattern of patterns){
   for(const [include,exclude] of [[[pattern],[]],[["**"],[pattern]]]){
    const response=await query(include!,exclude!);
    expect(response.kind,pattern).toBe("selection");
    expect(decodeCacheSelectionV1(inventory,response.indices),pattern).toEqual(semioSelectFilesV1(inventory,include!,exclude!));
   }
  }
  for(const pattern of deferred)expect((await query(["**",pattern],[])).kind,pattern).toBe("defer");
  await send('{"version":1,"kind":"finish"}\n');child.stdin.end();
  expect(await exit).toEqual([0,null]);
 }finally{if(child.exitCode===null&&child.signalCode===null)child.kill();}
});


if(process.platform!=="win32")test("cancelling the scheduler retires a live selector without leaving a child",()=>withOriginal(async original=>{
 const control=createIssuedResourceControlV1(original,"test:semio-cache-cancel",7500),controller=new AbortController();
 const children=()=>readProcessTableV1()!.filter(row=>row.parent===process.pid&&row.group===row.pid);
 const before=new Set(children().map(row=>row.pid));
 const marker=Error("cache selection cancelled by scheduler");
 let child:ReturnType<typeof children>[number]|undefined;
 const operation=withNativeSemioCacheSelectionsV1(process.cwd(),original,control,async select=>{
  expect(await select!(paths,include,exclude,controller.signal)).toBeDefined();
  const live=children().filter(row=>!before.has(row.pid));
  expect(live).toHaveLength(1);
  child=live[0]!;
  expect(child.startMs).toBeGreaterThan(0);
  const pending=select!(paths,include,exclude,controller.signal);
  controller.abort(marker);
  await pending;
 });
 await expect(operation).rejects.toThrow("cache selection cancelled by scheduler");
 expect(readProcessTableV1()!.some(row=>row.pid===child?.pid&&row.startMs===child.startMs)).toBe(false);
}));
