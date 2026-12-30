import{afterAll,expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{machinePathV1}from"../../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from"../../🧬️schema/🔣️.json"with{type:"json"};
import{OWNER_POOL_POLICY_V1 as P,ownerPoolIdV1,ownerPoolSizingV1}from"../../🟦️.ts";
import{runOwnerPoolV1}from"../../🏃️runner/🟨️.mjs";
import{ownerPoolPriceV1}from"../../💰️price/🟦️.ts";
import{memoryWaveSourceV1,simulatedChildrenV1,virtualClockV1,type OwnerPoolClaimTableV1}from"../🧫️fixtures/🕰️virtual.ts";

/** 💰️ The price of one child across starts of the pool: assumed until enough owners were finished, remembered on the machine, never pulled down by a child that is only loaded. */
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const environment={SEMIO_REMOTE_CACHE_ENDPOINT:"http://127.0.0.1:1",SEMIO_REMOTE_CACHE_ACCESS:"read-write",SEMIO_REMOTE_CACHE_TOKEN:"w",SEMIO_REMOTE_CACHE_INSTANCE:"main"};
type Status={childMegabytes?:number;childMeasured?:boolean;reasonText?:{en:string;de:string}|null};

async function run(input:Readonly<{record?:string;count:number;burn:number;rss:{loaded:number;working:number};milliseconds:number;total?:number}>){
 const clock=virtualClockV1(),root=mkdtempSync(join(tmpdir(),"owner-pool-price-"));scratch.push(root);
 const file=machinePathV1(root,".cache","f",P.priceFileName);
 if(input.record!==undefined){mkdirSync(dirname(file),{recursive:true});writeFileSync(file,input.record);}
 const units=Array.from({length:input.count},(_all,index)=>({name:`owner-${index}`,kind:"k",expectedMilliseconds:400,json:{name:`owner-${index}`}}));
 const base={version:1 as const,identity:"price",globals:{registryDigest:"r",commandRevision:"c",late:false}},manifest={head:{...base,id:ownerPoolIdV1(base,units),createdMs:clock.now(),publisher:"p"},session:new Uint8Array(),units};
 const table:OwnerPoolClaimTableV1=new Map(),children=simulatedChildrenV1({clock,table,burn:input.burn,rss:input.rss}),asked:number[]=[],seen:Status[]=[],controller=new AbortController();
 const status={update(patch:Status){if(patch.childMegabytes!==undefined)seen.push(patch);}};
 await clock.drive((async()=>{
  const running=runOwnerPoolV1({root,totalMegabytes:input.total??16384,environment:{...process.env,...environment},signal:controller.signal,source:memoryWaveSourceV1([manifest]),spawn:children.spawn,now:clock.now,sleep:clock.sleep,priority:0,targetPollMilliseconds:100,pollMilliseconds:500,ramp:false,status,
   capacity:async(ask:{childMegabytes:number})=>{asked.push(ask.childMegabytes);return{children:3,reason:null};}});
  await clock.sleep(input.milliseconds);controller.abort();await running;
 })());
 return{asked,seen,file,clock};
}
const light={loaded:500,working:600},idle={count:3,burn:3600000,rss:{loaded:500,working:500},milliseconds:20000};
const recordOf=(childMegabytes:number)=>JSON.stringify({version:1,childMegabytes,samples:32,measuredMs:Date.now()-60000});

test("a start without a remembered price assumes the default, and children that are only loaded or run their first owner do not lower it",async()=>{
 const {asked,seen,file}=await run(idle);
 expect(asked.length).toBeGreaterThan(10);expect([...new Set(asked)]).toEqual([2100]);
 expect(seen.at(-1)!.childMeasured).toBe(false);
 expect(existsSync(file),"nothing was measured, nothing is kept").toBe(false);
},60000);

test("a start takes a remembered price above the default, and an unreadable record counts for nothing",async()=>{
 for(const [record,price] of [[recordOf(2397),2397],["{not json",2100],[recordOf(0),2100],[recordOf(99999),2100]] as const){
  const {asked,file}=await run({...idle,record,milliseconds:3000});
  expect([...new Set(asked)],record).toEqual([price]);
  expect(readFileSync(file,"utf8"),"a start never rewrites the record").toBe(record);
 }
},60000);

test("after enough finished owners the measured price alone holds, comes down below a remembered one and is kept for the next start",async()=>{
 const {asked,seen,file}=await run({record:recordOf(2397),count:40,burn:200,rss:light,milliseconds:60000});
 expect(asked[0]).toBe(2397);
 expect(asked.at(-1)).toBe(690);expect(seen.at(-1)).toMatchObject({childMegabytes:690,childMeasured:true});
 const kept=JSON.parse(readFileSync(file,"utf8"));
 expect(validateJsonSchemaSubset({$ref:"#/definitions/Price"},kept,schema)).toEqual([]);
 expect(kept.childMegabytes).toBe(690);
 expect(readdirSync(dirname(file)).filter(name=>name.startsWith(P.priceFileName))).toEqual([P.priceFileName]);
},60000);

test("a machine of 16 GB with 6.6 GB free and a floor of 2 GB starts two children at the assumed price, one of 8 GB with 3 GB free none and with 3.7 GB one",()=>{
 const at=(totalMegabytes:number,availableMegabytes:number)=>ownerPoolSizingV1({host:{cores:8,totalMegabytes,availableMegabytes,pressure:"normal",load:null,swapOutMegabytesPerSecond:null,foreground:{cpu:0,unrealizedMegabytes:0,waiting:[]}},children:0,childMegabytes:P.childMegabytesDefault});
 expect(at(16384,6758)).toMatchObject({children:2,limit:{floorMegabytes:2048,needMegabytes:2100}});
 expect(at(8192,3072).children).toBe(0);
 expect(at(8192,3700).children).toBe(1);
});

test("the waiting text names the price as assumed or measured in English and German",()=>{
 for(const language of["en","de"] as const)for(const key of["priceMeasured","priceAssumed"] as const)expect(schema.definitions.Texts.const[language][key].length).toBeGreaterThan(0);
 for(const language of["en","de"] as const)expect(schema.definitions.Texts.const[language].reasonMemory).toContain("({source})");
});

test("an idle machine plans its first child with its own lower price, every further one with the assumed price until this pool measured",async()=>{
 const {asked}=await run({...idle,record:recordOf(541),milliseconds:6000});
 expect(asked[0]).toBe(541);expect([...new Set(asked.slice(1))],"three children are allowed, but only the first is cheap").toEqual([2100]);
 const oracle=new Database(":memory:");
 try{for(const children of[0,1,3])for(const remembered of[null,260,1075,2100,2397])for(const samples of[[],[600,600],[600,600,1900],[600,600,600,600,600,600,600,600]]){
  const measured=samples.length>=P.priceSamplesMinimum,row=oracle.query("SELECT CASE WHEN ?1 THEN 690 WHEN ?2=0 AND ?3 IS NOT NULL AND max(?3,?4)<max(2100,?3) THEN max(?3,?4) ELSE max(2100,coalesce(?3,0),?4) END AS megabytes").get(Number(measured),children,remembered,samples.length===3?2185:samples.length===2?690:0) as{megabytes:number};
  const price=ownerPoolPriceV1({samples,children,totalMegabytes:16384,...remembered===null?{}:{remembered}});
  expect(price.megabytes,JSON.stringify({children,remembered,samples})).toBe(row.megabytes);expect(price.measured).toBe(measured);
 }}finally{oracle.close();}
},60000);

test("calm machines whose room was too small for the assumed price take part with their own, and the machine's floor and booked work stay",()=>{
 const machines=[[4627,2020],[3205,777],[4610,2249],[5543,2457],[5324,1514],[4026,2006],[3905,2457]] as const;
 const children=(childMegabytes:number)=>machines.map(([availableMegabytes,unrealizedMegabytes])=>ownerPoolSizingV1({host:{cores:10,totalMegabytes:16384,availableMegabytes,pressure:"normal",load:null,swapOutMegabytesPerSecond:0,foreground:{cpu:0,unrealizedMegabytes,waiting:[]}},children:0,childMegabytes}).children);
 expect(children(P.childMegabytesDefault)).toEqual([0,0,0,0,0,0,0]);
 expect(children(260).map(count=>Math.min(count,1))).toEqual([1,1,1,1,1,0,0]);
});
