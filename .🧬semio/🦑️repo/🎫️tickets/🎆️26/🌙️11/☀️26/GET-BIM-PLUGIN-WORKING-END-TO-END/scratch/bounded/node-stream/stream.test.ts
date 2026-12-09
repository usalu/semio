/** 🌊 Contract: streaming neutral assembly equals the eager assembly exactly, its batches follow the Python oracle, its resident set is one batch, and an abort stops it at the next batch. */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{createHash}from"node:crypto";
import{mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{heapStats}from"bun:jsc";
import{assembleOwnersEagerV1,planNodeBatchesV1,streamNeutralOwnersV1}from"./stream.mjs";
import{neutralBuildTargetV1}from"../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📜️contract/🟦️.ts";
import{openOwnerSpillV1}from"../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🪶️bounded/💾️owner-spill/🟨️.mjs";
import vectors from"./vectors/node-batches.json";

const neutralize=(value:Record<string,any>,identity?:string)=>neutralBuildTargetV1(value,identity);
const node=(index:number,weight:number)=>({name:`p${index}`,root:`libs/p${index}`,projectType:"library",metadata:{nativeRoot:`libs/p${index}`},targets:Object.fromEntries(Array.from({length:6},(_,t)=>[`t${t}`,{executor:t%3===0?"repo:noop":"repo:script",options:{command:`run ${index} ${t}`,env:{A:"x".repeat(weight)}},inputs:Array.from({length:40},(_,i)=>`{projectRoot}/src/${index}/${t}/${i}/${"y".repeat(weight/8)}`),outputs:[`dist/${index}/${t}`],dependsOn:t?[`t${t-1}`]:[],cache:true,...t===2?{configurations:{ci:{command:`ci ${index}`}}}:{}}]))});
const size=(project:any)=>JSON.stringify(project).length;
const canonical=(value:unknown):string=>JSON.stringify(value,(_,v)=>v&&typeof v==="object"&&!Array.isArray(v)?Object.fromEntries(Object.entries(v).sort(([a],[b])=>a<b?-1:a>b?1:0)):v);

test("the batches equal the independent Python oracle for every vector",()=>{
 const python=spawnSync("python3",["-I",join(import.meta.dir,"vectors/oracle-node-batches.py"),"--check"],{encoding:"utf8"});expect(python.status,python.stderr).toBe(0);
 for(const row of vectors.cases)expect(planNodeBatchesV1(row.sizes,row.budget),JSON.stringify(row)).toEqual(row.batches);
});

const spilled=(count:number,weight:number)=>{
 const directory=mkdtempSync(join(tmpdir(),"node-stream-")),spill=openOwnerSpillV1({file:join(directory,"projects.bin")}),names:string[]=[],sizes:number[]=[];
 for(let index=0;index<count;index++){const project=node(index,weight);spill.spill(project.name,project);names.push(project.name);sizes.push(size(project));}
 return{directory,spill,names,sizes,close:()=>{spill.close({remove:true});rmSync(directory,{recursive:true,force:true});}};
};

test("streamed batches concatenate to exactly the eager assembly, in the same order, with the batch plan of the oracle, and the canonical digest agrees with Python",async()=>{
 const store=spilled(120,200);
 try{
  const eager=assembleOwnersEagerV1(Object.fromEntries(store.names.map(name=>[name,store.spill.take(name)])),neutralize),budget=Math.floor(store.sizes.reduce((a,b)=>a+b,0)/9),streamed:[string,unknown][]=[],sizesSeen:number[][]=[];
  for await(const batch of streamNeutralOwnersV1({names:store.names,read:name=>store.spill.take(name),neutralize,estimate:size,budgetBytes:budget})){streamed.push(...batch);sizesSeen.push(batch.map(([name])=>store.names.indexOf(name)));}
  expect(Object.keys(eager)).toEqual(streamed.map(([name])=>name));
  expect(canonical(Object.fromEntries(streamed))).toBe(canonical(eager));
  expect(sizesSeen).toEqual(planNodeBatchesV1(store.sizes,budget));expect(sizesSeen.length).toBeGreaterThan(5);
  const left=join(store.directory,"eager.json"),right=join(store.directory,"streamed.json");
  writeFileSync(left,JSON.stringify(eager));writeFileSync(right,JSON.stringify(Object.fromEntries(streamed)));
  const digest=(file:string)=>spawnSync("python3",["-I",join(import.meta.dir,"vectors/oracle-node-batches.py"),"--digest",file],{encoding:"utf8"}).stdout.trim();
  expect(digest(left)).toBe(digest(right));expect(digest(left)).toMatch(/^[a-f0-9]{64}$/);
  expect(createHash("sha256").update(canonical(eager)).digest("hex")).toHaveLength(64);
 }finally{store.close();}
});

test("an owner larger than the budget is a batch of its own and an empty closure yields nothing",async()=>{
 const store=spilled(3,200);
 try{
  const seen:number[]=[];for await(const batch of streamNeutralOwnersV1({names:store.names,read:name=>store.spill.take(name),neutralize,estimate:size,budgetBytes:1}))seen.push(batch.length);
  expect(seen).toEqual([1,1,1]);
  for await(const _ of streamNeutralOwnersV1({names:[],read:()=>undefined,neutralize,estimate:size,budgetBytes:10}))throw Error("nothing expected");
 }finally{store.close();}
});

test("an abort stops the stream at the next batch and an error of the neutralizer reaches the consumer",async()=>{
 const store=spilled(30,100);
 try{
  const controller=new AbortController();let batches=0;
  await expect((async()=>{for await(const _ of streamNeutralOwnersV1({names:store.names,read:name=>store.spill.take(name),neutralize,estimate:size,budgetBytes:size(node(0,100))*2,signal:controller.signal})){if(++batches===2)controller.abort(new Error("cancelled"));}})()).rejects.toThrow("cancelled");
  expect(batches).toBe(2);
  await expect((async()=>{for await(const _ of streamNeutralOwnersV1({names:["p0"],read:()=>({targets:{t:{executor:"nope"}}}),neutralize,estimate:size,budgetBytes:10}));})()).rejects.toThrow("Unsupported project executor");
 }finally{store.close();}
});

const settle=()=>{for(let at=0;at<3;at++)Bun.gc(true);return heapStats().heapSize;};
test("the resident set is one batch: the peak of the streamed assembly stays under a quarter of the eager peak while the consumer writes each batch out and lets it go",async()=>{
 const store=spilled(1500,2400);
 try{
  const total=store.sizes.reduce((a,b)=>a+b,0),budget=Math.floor(total/60),base=settle();
  let peakEager=0;
  {const projects=Object.fromEntries(store.names.map(name=>[name,store.spill.take(name)])),neutral=assembleOwnersEagerV1(projects,neutralize);peakEager=settle()-base;expect(Object.keys(neutral).length).toBe(1500);}
  settle();const quiet=settle();
  let peakStream=0,written=0;const hash=createHash("sha256");
  for await(const batch of streamNeutralOwnersV1({names:store.names,read:name=>store.spill.take(name),neutralize,estimate:size,budgetBytes:budget})){hash.update(JSON.stringify(batch));written+=batch.length;peakStream=Math.max(peakStream,settle()-quiet);}
  expect(written).toBe(1500);
  console.log(JSON.stringify({totalMegabytes:+(total/1048576).toFixed(1),budgetMegabytes:+(budget/1048576).toFixed(2),peakEagerMegabytes:+(peakEager/1048576).toFixed(1),peakStreamMegabytes:+(peakStream/1048576).toFixed(1)}));
  expect(peakEager).toBeGreaterThan(total/2);
  expect(peakStream).toBeLessThan(peakEager/4);
  expect(peakStream).toBeLessThan(budget*12);
 }finally{store.close();}
},60000);
