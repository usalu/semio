/** 🔢️ Contract: the version rule counts what it would drop exactly as the independent Python model does on seeded slots, ranks the entries that are current against the tree before the latest written (a lagging worker does not push out the current entry), and keeps a blob that a kept entry references.
 * @see ./🐍️.py */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {judgeRemoteCacheVersionsV1,type RemoteCacheVersionRowV1} from "../🟦️.ts";

const seeded=(seed:number)=>()=>{seed=(Math.imul(seed,1103515245)+12345)>>>0;return seed/4294967296;};
const NOW=1_900_000_000_000,DAY=86_400_000;

const make=(seed:number,slots:number):{rows:RemoteCacheVersionRowV1[];sizes:Record<string,number>}=>{
 const random=seeded(seed),rows:RemoteCacheVersionRowV1[]=[],sizes:Record<string,number>={};
 for(let ref=0;ref<slots*3;ref++)sizes[String(ref)]=random()<0.1?-1:100+Math.floor(random()*900);
 for(let slot=0;slot<slots;slot++)for(let version=0,count=1+Math.floor(random()*5);version<count;version++){
  const storedAt=NOW-Math.floor(random()*2*DAY),refs=Array.from({length:1+Math.floor(random()*3)},()=>Math.floor(random()*slots*3));
  rows.push({slot:"s"+slot,storedAt,accessed:storedAt+Math.floor(random()*DAY*2),current:random()<0.4,refs:[...new Set(refs)]});
 }
 return {rows,sizes};
};

test.skipIf(!Bun.which("python3"))("the counters equal the Python model on 60 seeded stores, for one, two and three versions",()=>{
 const cases=[1,2,3].flatMap(versionsPerSlot=>Array.from({length:20},(_,index)=>({versionsPerSlot,now:NOW,recent:DAY,...make(index+1,40+index*7)})));
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify({cases}),encoding:"utf8"});expect(run.status).toBe(0);
 const model=(JSON.parse(run.stdout) as {reports:unknown[]}).reports;
 cases.forEach((row,index)=>expect(judgeRemoteCacheVersionsV1(row.rows,{versionsPerSlot:row.versionsPerSlot,now:NOW,recentMilliseconds:DAY,sizeOf:ref=>row.sizes[String(ref)]!}),`case ${index}`).toEqual(model[index] as never));
});

test("a worker behind the tree that writes last does not push out the current entry, and a blob of a kept entry is never counted",()=>{
 const rows:RemoteCacheVersionRowV1[]=[
  {slot:"a",storedAt:100,accessed:100,current:true,refs:[1,2]},
  {slot:"a",storedAt:200,accessed:200,current:false,refs:[2,3]},
  {slot:"a",storedAt:50,accessed:NOW,current:false,refs:[4]},
 ];
 const one=judgeRemoteCacheVersionsV1(rows,{versionsPerSlot:1,now:NOW,recentMilliseconds:DAY,sizeOf:ref=>ref*10});
 expect(one).toMatchObject({kept:1,superseded:2,laggingWrites:1,supersededBlobs:2,supersededBytes:70,requestedAgain:1});
 const two=judgeRemoteCacheVersionsV1(rows,{versionsPerSlot:2,now:NOW,recentMilliseconds:DAY,sizeOf:ref=>ref*10});
 expect(two).toMatchObject({kept:2,superseded:1,supersededBlobs:1,supersededBytes:40});
});
