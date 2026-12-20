import {expect,test} from "bun:test";
import {appendFileSync,mkdirSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {casTransientDirectoryV1,casTransientsCacheSizeV1,casTransientsWorkV1,dropCasTransientsCacheV1,readCasTransientsV1} from "../🟦️.ts";

const python=testPythonV1(),oracle=join(import.meta.dir,"🐍️.py"),REQUESTER=1000;
const seeded=(seed:number)=>()=>{seed=(seed*1664525+1013904223)>>>0;return seed/4294967296;};
const digest=(index:number)=>index.toString(16).padStart(64,"0");
type Line={d:string;u:number;a?:number;h?:string};

const history=(seed:number,count:number,digests:number,now:number):Line[]=>{
 const random=seeded(seed),actions=["","a","b","op-a","op-b","c"];
 return Array.from({length:count},()=>{
  const at=now-Math.floor(random()*40000),action=actions[Math.floor(random()*actions.length)]!,until=at+Math.floor(random()*6000);
  return {d:digest(Math.floor(random()*digests)),u:until,...random()<0.9?{a:at}:{},...action===""&&random()<0.5?{}:{h:action}};
 }).sort((left,right)=>(left.a??0)-(right.a??0));
};

const model=(cases:readonly (readonly Line[])[]):Record<string,number>[]=>{
 const run=Bun.spawnSync([python!,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify({requester:REQUESTER,cases})),stdout:"pipe",stderr:"pipe"});
 expect(run.stderr.toString()).toBe("");
 return (JSON.parse(run.stdout.toString()) as {leases:Record<string,number>[]}).leases;
};

const withRoot=async(body:(root:string)=>Promise<void>):Promise<void>=>{
 const root=mkdtempSync(join(tmpdir(),"leases-"));
 try{mkdirSync(casTransientDirectoryV1(root),{recursive:true});await body(root);}finally{dropCasTransientsCacheV1(root);rmSync(root,{recursive:true,force:true});}
};

const write=(root:string,name:string,lines:readonly Line[]):void=>{appendFileSync(join(casTransientDirectoryV1(root),name),lines.map(line=>JSON.stringify(line)).join("\n")+"\n");};

test.skipIf(!python)("the lease state equals an independent Python model on 25 seeded histories read in three growing steps, (chronological per step, as a ledger is written) with ended leases settled between the reads",async()=>{
 const now=1_800_000_000_000,cases=Array.from({length:25},(_,index)=>history(20261202+index,300,24,now)),expected=model(cases);
 for(const [index,lines] of cases.entries())await withRoot(async root=>{
  const third=Math.floor(lines.length/3);
  write(root,"w1.jsonl",lines.slice(0,third));
  await readCasTransientsV1(root,REQUESTER,undefined,now-20000,0);
  write(root,"w2.jsonl",lines.slice(third,2*third));
  await readCasTransientsV1(root,REQUESTER,undefined,now-1000,0);
  write(root,"w1.jsonl",lines.slice(2*third));
  const leases=await readCasTransientsV1(root,REQUESTER,undefined,now+1500,0);
  expect(Object.fromEntries(leases)).toEqual(expected[index]!);
 });
});

test("a digest whose leases all ended is settled to one number and its rows are dropped, a renewal brings rows back and the answer is the same map until a segment grows",async()=>{
 await withRoot(async root=>{
  const now=1_800_000_000_000;
  write(root,"w.jsonl",[...Array.from({length:200},(_,index)=>({d:digest(index),u:now+500,a:now-400,h:"x"+index})),{d:digest(1000),u:now+90_000,a:now,h:"live"}]);
  const first=await readCasTransientsV1(root,REQUESTER,undefined,now,0);
  expect(first.size).toBe(201);
  expect(casTransientsCacheSizeV1(root)).toEqual({digests:201,settled:0});
  write(root,"w.jsonl",[{d:digest(1001),u:now+5200,a:now+5000,h:"tick"}]);
  const later=await readCasTransientsV1(root,REQUESTER,undefined,now+5000,0);
  expect(casTransientsCacheSizeV1(root)).toEqual({digests:1,settled:201});
  expect(later.get(digest(7))).toBe(now+500);
  expect(later.get(digest(1000))).toBe(now+REQUESTER);
  expect(await readCasTransientsV1(root,REQUESTER,undefined,now+5100,0)).toBe(later);
  write(root,"w.jsonl",[{d:digest(7),u:now+20_000,a:now+6000,h:"again"}]);
  const renewed=await readCasTransientsV1(root,REQUESTER,undefined,now+6100,0);
  expect(renewed).not.toBe(later);
  expect(renewed.get(digest(7))).toBe(now+6000+REQUESTER);
  expect(renewed.size).toBe(202);
 });
});

test("dropping the cache forgets the state and the next read rebuilds the same answer from the segments",async()=>{
 await withRoot(async root=>{
  const now=1_800_000_000_000;write(root,"w.jsonl",history(9,120,10,now));
  const before=new Map(await readCasTransientsV1(root,REQUESTER,undefined,now+2000,0));
  dropCasTransientsCacheV1(root);
  expect(casTransientsCacheSizeV1(root)).toEqual({digests:0,settled:0});
  expect(new Map(await readCasTransientsV1(root,REQUESTER,undefined,now+2000,0))).toEqual(before);
 });
});

test.skipIf(!python)("concurrent reads of one root never skip lines: a segment that grew between two reads in flight is read once, and a later read still equals the independent Python model on every line",async()=>{
 const now=1_800_000_000_000,lines=history(20261204,600,40,now),expected=model([lines])[0]!;
 await withRoot(async root=>{
  const third=Math.floor(lines.length/3);
  write(root,"w.jsonl",lines.slice(0,third));
  await readCasTransientsV1(root,REQUESTER,undefined,now-20000,0);
  write(root,"w.jsonl",lines.slice(third,2*third));
  const [left,right]=await Promise.all([readCasTransientsV1(root,REQUESTER,undefined,now-1000,0),readCasTransientsV1(root,REQUESTER,undefined,now-1000,0)]);
  expect(Object.fromEntries(left)).toEqual(Object.fromEntries(right));
  write(root,"w.jsonl",lines.slice(2*third));
  expect(Object.fromEntries(await readCasTransientsV1(root,REQUESTER,undefined,now+1500,0))).toEqual(expected);
 });
});

test("the settled digests stay bounded: a digest whose lease ended longer ago than the retention of the segments is forgotten, as compaction forgets its lines",async()=>{
 await withRoot(async root=>{
  const now=1_800_000_000_000,retention=2*1_800_000;
  write(root,"w.jsonl",Array.from({length:500},(_,index)=>({d:digest(index),u:now+500,a:now-400,h:"x"+index})));
  await readCasTransientsV1(root,REQUESTER,undefined,now,0);
  write(root,"w.jsonl",[{d:digest(1000),u:now+5200,a:now+5000,h:"tick"}]);
  await readCasTransientsV1(root,REQUESTER,undefined,now+5000,0);
  expect(casTransientsCacheSizeV1(root)).toEqual({digests:1,settled:500});
  write(root,"w.jsonl",[{d:digest(1001),u:now+retention+90_000,a:now+retention+60_000,h:"later"}]);
  const later=await readCasTransientsV1(root,REQUESTER,undefined,now+retention+60_000,0);
  expect(casTransientsCacheSizeV1(root)).toEqual({digests:1,settled:0});
  expect(later.has(digest(7))).toBe(false);
  expect(later.get(digest(1001))).toBe(now+retention+60_000+REQUESTER);
 });
});

test.skipIf(!python)("a read after a few new lines equals the independent Python model of every prefix, over 25 seeded histories of dated lines read in twelve small steps whose clock advances past the settle interval",async()=>{
 const now=1_800_000_000_000,steps=12,cases=Array.from({length:25},(_,index)=>history(20261220+index,240,30,now).filter(line=>line.a!==undefined)),cut=(lines:readonly Line[],step:number):number=>Math.ceil(lines.length*step/steps);
 const prefixes=cases.flatMap(lines=>Array.from({length:steps},(_,step)=>lines.slice(0,cut(lines,step+1)))),expected=model(prefixes);
 for(const [index,lines] of cases.entries())await withRoot(async root=>{
  for(let step=0;step<steps;step++){
   write(root,"w.jsonl",lines.slice(cut(lines,step),cut(lines,step+1)));
   const leases=await readCasTransientsV1(root,REQUESTER,undefined,now-20000+step*1500,0);
   expect(Object.fromEntries(leases),`history ${index} step ${step}`).toEqual(expected[index*steps+step]!);
  }
 });
});

test("the work of a read follows the lines that arrived, not the digests ever leased: thirty reads after one new line each parse thirty lines and recompute thirty digests of twenty thousand, with the clock fixed and with the clock past the settle interval",async()=>{
 const now=1_800_000_000_000;
 for(const advancing of [false,true])await withRoot(async root=>{
  write(root,"w.jsonl",Array.from({length:20000},(_,index)=>({d:digest(index),u:now+60_000,a:now,h:"x"+index})));
  await readCasTransientsV1(root,REQUESTER,undefined,now,0);
  expect(casTransientsWorkV1(root)).toMatchObject({lines:20000,digests:20000});
  for(let step=1;step<=30;step++){write(root,"w.jsonl",[{d:digest(30000+step),u:now+60_000,a:now,h:"n"+step}]);const leases=await readCasTransientsV1(root,REQUESTER,undefined,now+(advancing?step*1500:0),0);expect(leases.get(digest(30000+step))).toBe(now+REQUESTER);}
  expect(casTransientsWorkV1(root),`clock ${advancing?"advancing":"fixed"}`).toMatchObject({lines:20030,digests:20030});
 });
});

test("the actions of a digest whose leases ended are dropped while one stays in force: a blob leased by two thousand actions holds only the live ones, and the answer is the Python model's",async()=>{
 await withRoot(async root=>{
  const now=1_800_000_000_000,lines:Line[]=[];
  for(let action=0;action<2000;action++)lines.push({d:digest(1),u:now+500,a:now-400,h:"a"+action},{d:digest(1),u:now+500,a:now-400,h:"op-a"+action});
  lines.push({d:digest(1),u:now+80_000,a:now+9000,h:"op-live"});
  write(root,"w.jsonl",lines);
  await readCasTransientsV1(root,REQUESTER,undefined,now,0);
  expect(casTransientsWorkV1(root).actions).toBe(4001);
  write(root,"w.jsonl",[{d:digest(2),u:now+9500,a:now+9000,h:"tick"}]);
  const leases=await readCasTransientsV1(root,REQUESTER,undefined,now+9000,0);
  expect(casTransientsWorkV1(root).actions).toBe(2);
  if(python)expect(Object.fromEntries(leases)).toEqual(model([[...lines,{d:digest(2),u:now+9500,a:now+9000,h:"tick"}]])[0]!);
  expect(leases.get(digest(1))).toBe(now+80_000);
 });
});
