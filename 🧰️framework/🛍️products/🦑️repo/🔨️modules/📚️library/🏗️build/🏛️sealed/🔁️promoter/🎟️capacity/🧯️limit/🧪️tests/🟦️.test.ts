import{expect,test}from"bun:test";
import{spawn,spawnSync}from"node:child_process";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import{sealedPolicyV1}from"../../../../🟦️.ts";
import{ownTreeMegabytesV1,publicationLimitGuardV1,publicationOwnLimitV1,publicationRetryV1,publicationStoppedV1,readPublicationStopsV1,treeBytesV1,writePublicationStopsV1}from"../🟦️.ts";
import{publicationSegmentedV1,withSealedPromotionCapacityV1}from"../../🟦️.ts";
import table from"./limit.json"with{type:"json"};

const here=dirname(fileURLToPath(import.meta.url)),oracle=JSON.parse(spawnSync("python3",["-I",join(here,"🐍️.py"),here],{encoding:"utf8"}).stdout);
const settle=()=>new Promise(next=>setTimeout(next,5));

test("limits, retries and process trees equal the Python oracle on machines of 16 to 64 GB",()=>{
 expect(table.rules).toEqual(sealedPolicyV1.promotion.ownLimit);
 expect(table.machines.map(row=>publicationOwnLimitV1(row.bookedMegabytes,table.rules))).toEqual(table.machines.map(row=>row.limitMegabytes));
 expect(oracle.limits).toEqual(table.machines.map(row=>row.limitMegabytes));
 for(const[index,row]of table.retries.entries()){
  const got=publicationRetryV1((row.record??undefined) as never,{now:table.now,asked:row.asked},table.rules);
  expect([got.action,got.waitMilliseconds],row.name).toEqual(row.expect as[typeof got.action,number]);
  expect(oracle.retries[index],row.name).toEqual(row.expect);
 }
 for(const row of table.stopped)expect(publicationStoppedV1((row.previous??undefined) as never,{now:table.now,peakMegabytes:1},table.rules).stops).toBe(row.stops);
 expect(table.trees.map(row=>treeBytesV1(row.rows as never,row.root))).toEqual(table.trees.map(row=>row.expect));
 expect(oracle.trees).toEqual(table.trees.map(row=>row.expect));
});

test("the guard stops once when the tree passes the limit, with no guard of the machine and no word of pressure",async()=>{
 let tick!:()=>void,held=3072,stops=0;
 const guard=publicationLimitGuardV1(new AbortController().signal,{booked:()=>2048,held:async()=>held,every:run=>{tick=run;return()=>{};},stopped:()=>{stops++;}},table.rules);
 tick();await settle();expect(guard.signal.aborted).toBe(false);
 held=3073;tick();await settle();tick();await settle();
 expect(guard.signal.aborted).toBe(true);expect(guard.over()).toBe(true);expect(stops).toBe(1);expect(String(guard.signal.reason)).toContain("3072 MB");expect(String(guard.signal.reason)).toContain("Grenze");
 guard.close();
});

test("a publication that passed its limit says so once, rests, runs segmented when asked and is forgotten after a sound run",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"limit-"));
 try{
  const environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory},said:string[]=[];
  const handle=()=>({granted:Promise.resolve({jobs:1,megabytes:1536,environment:{SEMIO_HOST_CAPACITY_GRANT:"new"}}),release:()=>{},ended:async()=>{},serve:async()=>false}) as never;
  let megabytes=9000,tick!:()=>void,worked=0,segmented=false;
  const run=(asked:boolean)=>withSealedPromotionCapacityV1(environment,line=>{said.push(line);},undefined,async(_admitted,stop,due)=>{worked++;segmented=publicationSegmentedV1(due);tick();await settle();stop.throwIfAborted();},{asked,read:()=>undefined,reserve:handle,guard:async()=>undefined,held:async()=>megabytes,every:next=>{tick=next;return()=>{};}});
  await expect(run(false)).rejects.toThrow("own limit");
  expect(said.filter(line=>line.includes("own limit"))).toHaveLength(1);
  expect(readPublicationStopsV1(directory)).toMatchObject({stops:1,peakMegabytes:9000});
  await expect(run(false)).rejects.toMatchObject({code:"SEMIO_PUBLICATION_DEFERRED"});
  expect(worked).toBe(1);
  megabytes=900;await run(true);
  expect(segmented).toBe(true);expect(worked).toBe(2);
  expect(readPublicationStopsV1(directory)).toBeUndefined();
  writePublicationStopsV1(directory,{version:1,stops:1,atMs:0,peakMegabytes:1});await run(false);
  expect(segmented).toBe(false);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test.skipIf(process.platform==="win32")("the measured tree holds its own process and its children",async()=>{
 const alone=await ownTreeMegabytesV1(),child=spawn(process.execPath,["-e","const held=Buffer.alloc(268435456,7);console.log(held.length);setInterval(()=>{},1000);"],{stdio:["ignore","pipe","ignore"]});
 try{await new Promise(next=>child.stdout!.once("data",next));expect(await ownTreeMegabytesV1()).toBeGreaterThan(alone+200);}finally{child.kill("SIGKILL");}
},60_000);
