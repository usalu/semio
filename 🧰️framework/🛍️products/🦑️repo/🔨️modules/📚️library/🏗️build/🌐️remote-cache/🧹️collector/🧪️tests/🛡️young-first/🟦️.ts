import {expect,test} from "bun:test";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {join} from "node:path";
import {planRemoteCacheBlobBoundV1,planRemoteCacheCollectionV1,type RemoteCacheBlobRowV1} from "../../🟦️.ts";

const python=testPythonV1(),oracle=join(import.meta.dir,"🐍️.py"),HOUR=3600000,MINIMUM=24*HOUR;

const seeded=(seed:number)=>()=>{seed=(seed*1664525+1013904223)>>>0;return seed/4294967296;};
const hash=(index:number)=>index.toString(16).padStart(64,"0");

type CaseV1=Readonly<{rows:readonly (RemoteCacheBlobRowV1&{storedAt:number})[];sizes:Record<string,number>;bound:number;now:number;minimum:number}>;

const scenario=(seed:number):CaseV1=>{
 const random=seeded(seed),now=1_800_000_000_000,rows:(RemoteCacheBlobRowV1&{storedAt:number})[]=[],sizes:Record<string,number>={};
 for(let blob=0;blob<40;blob++)sizes[hash(blob)]=random()<0.2?0:1+Math.floor(random()*1000);
 for(let index=0;index<80;index++){
  const refs=Array.from({length:Math.floor(random()*4)},()=>hash(Math.floor(random()*40))),storedAt=now-Math.floor(random()*72*HOUR),accessed=storedAt+Math.floor(random()*(now-storedAt));
  rows.push({key:`main/ac/${index.toString(16).padStart(2,"0")}/${hash(index)}`,accessed,storedAt,tier:Math.floor(random()*3),refs,guarded:random()<0.1,young:now-storedAt<MINIMUM});
 }
 const total=new Set(rows.flatMap(row=>[...row.refs])),bytes=[...total].reduce((sum,blob)=>sum+sizes[blob]!,0);
 return {rows,sizes,bound:Math.floor(bytes*[0.2,0.5,0.8,1.2][seed%4]!),now,minimum:MINIMUM};
};

const plan=(input:CaseV1)=>planRemoteCacheBlobBoundV1(input.rows,blob=>input.sizes[blob]!,input.bound);

test("the young-first law never takes a guarded entry, takes entries below the minimum age last and the rest oldest-read first",()=>{
 for(let seed=1;seed<=60;seed++){
  const input=scenario(seed),result=plan(input),taken=new Set(result.keys);
  for(const row of input.rows)if(row.guarded)expect(taken.has(row.key)).toBe(false);
  const order=result.keys.map(key=>input.rows.find(row=>row.key===key)!);
  for(let at=1;at<order.length;at++){const before=order[at-1]!,after=order[at]!;expect(Number(before.young)<Number(after.young)||before.young===after.young&&(before.tier<after.tier||before.tier===after.tier&&before.accessed<=after.accessed)).toBe(true);}
 }
});

test("an entry whose blobs all count zero (held by the unit cache) is never taken and frees nothing",()=>{
 const input=scenario(5),zero=Object.fromEntries(Object.keys(input.sizes).map(blob=>[blob,0])),result=plan({...input,sizes:zero,bound:0});
 expect(result.keys).toEqual([]);
 expect(result.before).toBe(0);
});

test("blocked says that only guarded entries remain above the bound",()=>{
 const input=scenario(3),all={...input,rows:input.rows.map(row=>({...row,guarded:true}))},result=plan(all);
 expect(result.keys).toEqual([]);
 expect(result.blocked).toBe(result.before>all.bound);
 const open=plan({...input,bound:input.bound*100});
 expect(open.blocked).toBe(false);
});

test.skipIf(!python)("the blob plan equals an independent Python model on 240 seeded stores with shared blobs, ties, guards and bounds above and below the fill",()=>{
 const inputs=Array.from({length:240},(_,index)=>scenario(index+1)),run=Bun.spawnSync([python!,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify(inputs)),stdout:"pipe",stderr:"pipe"});
 expect(run.exitCode,new TextDecoder().decode(run.stderr)).toBe(0);
 const answers=JSON.parse(new TextDecoder().decode(run.stdout)) as {keys:string[];after:number;blocked:boolean}[];
 inputs.forEach((input,index)=>{
  const result=plan(input);
  expect({keys:result.keys,after:result.after,blocked:result.blocked}).toEqual(answers[index]!);
 });
});

test("the entry plan takes entries below the minimum age only after every older one and still brings the fill within the budget",()=>{
 const now=1_800_000_000_000,rows=[...Array.from({length:6},(_,index)=>({key:`main/ac/00/${hash(index)}`,size:100,accessed:now-index*HOUR})),{key:`main/ac/00/${hash(9)}`,size:100,accessed:now-40*HOUR}],metas=new Map(rows.map((row,index)=>[row.key,{slot:hash(index),storedAt:row.accessed}]));
 const drops=planRemoteCacheCollectionV1(rows,{maximumBytes:300,maximumAgeMilliseconds:0,now,minimumAgeMilliseconds:MINIMUM},new Set(),{metas,graceMilliseconds:600000});
 expect(drops.map(drop=>drop.key)).toEqual([`main/ac/00/${hash(9)}`,`main/ac/00/${hash(5)}`,`main/ac/00/${hash(4)}`,`main/ac/00/${hash(3)}`,`main/ac/00/${hash(2)}`]);
 const unguarded=planRemoteCacheCollectionV1(rows,{maximumBytes:300,maximumAgeMilliseconds:0,now},new Set(),{metas,graceMilliseconds:600000});
 expect(unguarded.length).toBeGreaterThan(1);
});

test("a dangling action result is dropped whatever its age",()=>{
 const now=1_800_000_000_000,rows=[{key:`main/ac/00/${hash(1)}`,size:10,accessed:now}],drops=planRemoteCacheCollectionV1(rows,{maximumBytes:1000,maximumAgeMilliseconds:0,now,minimumAgeMilliseconds:MINIMUM},new Set([rows[0]!.key]));
 expect(drops.map(drop=>drop.reason)).toEqual(["dangling"]);
});
