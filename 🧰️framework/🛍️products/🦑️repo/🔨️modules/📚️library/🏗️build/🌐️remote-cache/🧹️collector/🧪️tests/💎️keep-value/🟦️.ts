import {expect,test} from "bun:test";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {join} from "node:path";
import {entryReusedV1,keepValueV1,planRemoteCacheBlobBoundV1,type RemoteCacheBlobRowV1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};

const python=testPythonV1(),oracle=join(import.meta.dir,"🐍️.py"),policy=schema.definitions.Policy.const,HOUR=3600000;

const seeded=(seed:number)=>()=>{seed=(seed*1664525+1013904223)>>>0;return seed/4294967296;};
const hash=(index:number)=>index.toString(16).padStart(64,"0");

type CaseV1=Readonly<{reused:boolean;idleMilliseconds:number;bytes:number}>;
type PlanV1=Readonly<{rows:readonly RemoteCacheBlobRowV1[];sizes:Record<string,number>;bound:number}>;

const cases=(seed:number):CaseV1[]=>{
 const random=seeded(seed);
 return Array.from({length:60},()=>({reused:random()<0.5,idleMilliseconds:Math.floor(random()*[1,HOUR,24*HOUR,400*HOUR][Math.floor(random()*4)]!),bytes:Math.floor(random()*[1,1000,1e6,1e10][Math.floor(random()*4)]!)}));
};

const plans=(seed:number):PlanV1=>{
 const random=seeded(seed),sizes:Record<string,number>={},rows:RemoteCacheBlobRowV1[]=[];
 for(let blob=0;blob<30;blob++)sizes[hash(blob)]=random()<0.15?0:1+Math.floor(random()*5000);
 for(let index=0;index<70;index++){
  const refs=Array.from({length:Math.floor(random()*4)},()=>hash(Math.floor(random()*30))),bytes=[...new Set(refs)].reduce((sum,blob)=>sum+sizes[blob]!,0);
  rows.push({key:`main/ac/${index.toString(16).padStart(2,"0")}/${hash(index)}`,accessed:Math.floor(random()*1000),tier:Math.floor(random()*3),refs,guarded:random()<0.1,young:random()<0.5,value:keepValueV1({reused:random()<0.4,idleMilliseconds:Math.floor(random()*60*HOUR),bytes})});
 }
 const total=new Set(rows.flatMap(row=>[...row.refs])),bytes=[...total].reduce((sum,blob)=>sum+sizes[blob]!,0);
 return {rows,sizes,bound:Math.floor(bytes*[0.2,0.5,0.8,1.2][seed%4]!)};
};

const ours=(input:PlanV1)=>planRemoteCacheBlobBoundV1(input.rows,blob=>input.sizes[blob]!,input.bound);

test("a read entry outweighs one nobody read, the weight halves per half life and a larger entry is worth less per byte",()=>{
 const base={reused:false,idleMilliseconds:0,bytes:1024};
 expect(keepValueV1({...base,reused:true})).toBeGreaterThan(keepValueV1(base));
 expect(keepValueV1({...base,idleMilliseconds:policy.halfLifeSeconds*1000*5})).toBeLessThan(keepValueV1(base));
 expect(keepValueV1({...base,bytes:1024*1024})).toBeLessThan(keepValueV1(base));
 expect(keepValueV1({reused:false,idleMilliseconds:policy.halfLifeSeconds*1000*60,bytes:1})).toBe(keepValueV1({reused:false,idleMilliseconds:policy.halfLifeSeconds*1000*policy.maximumHalvings,bytes:1}));
 expect(keepValueV1({reused:true,idleMilliseconds:0,bytes:Number.MAX_SAFE_INTEGER})).toBe(0);
});

test("an entry counts as read again only when the read follows the store by more than the slack",()=>{
 expect(entryReusedV1(1000,1000+policy.reuseSlackSeconds*1000)).toBe(false);
 expect(entryReusedV1(1000,1001+policy.reuseSlackSeconds*1000)).toBe(true);
 expect(entryReusedV1(5000,1000)).toBe(false);
});

test("the plan keeps what was read again: a large idle entry nobody read leaves before a small one a machine restored, whatever the order of reads",()=>{
 const sizes={[hash(1)]:100000,[hash(2)]:100,[hash(3)]:100},rows:RemoteCacheBlobRowV1[]=[
  {key:"main/ac/00/a",accessed:10,tier:2,refs:[hash(1)],guarded:false,value:keepValueV1({reused:false,idleMilliseconds:20*HOUR,bytes:100000})},
  {key:"main/ac/00/b",accessed:1,tier:2,refs:[hash(2)],guarded:false,value:keepValueV1({reused:true,idleMilliseconds:20*HOUR,bytes:100})},
  {key:"main/ac/00/c",accessed:5,tier:2,refs:[hash(3)],guarded:false,value:keepValueV1({reused:false,idleMilliseconds:20*HOUR,bytes:100})}
 ];
 const result=planRemoteCacheBlobBoundV1(rows,blob=>sizes[blob]!,50000);
 expect(result.keys).toEqual(["main/ac/00/a"]);
 const without=planRemoteCacheBlobBoundV1(rows.map(row=>({...row,value:undefined})),blob=>sizes[blob]!,50000);
 expect(without.keys).toEqual(["main/ac/00/b","main/ac/00/c","main/ac/00/a"]);
});

test("entries of one keep value leave least recently read first and a row without a value orders as before",()=>{
 const rows:RemoteCacheBlobRowV1[]=[3,1,2].map(at=>({key:`main/ac/00/k${at}`,accessed:at,tier:2,refs:[hash(at)],guarded:false,value:7})),sizes={[hash(1)]:10,[hash(2)]:10,[hash(3)]:10};
 expect(planRemoteCacheBlobBoundV1(rows,blob=>sizes[blob]!,15).keys).toEqual(["main/ac/00/k1","main/ac/00/k2"]);
 expect(planRemoteCacheBlobBoundV1(rows.map(({value:_,...row})=>row),blob=>sizes[blob]!,15).keys).toEqual(["main/ac/00/k1","main/ac/00/k2"]);
});

test.skipIf(!python)("keepValueV1 and the plan equal an independent Python model on 240 seeded value cases and 120 seeded stores with shared blobs, guards, ties and bounds above and below the fill",()=>{
 const caseSets=Array.from({length:4},(_,index)=>cases(index+1)).flat(),planSets=Array.from({length:120},(_,index)=>plans(index+1)),
  run=Bun.spawnSync([python!,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify({policy,cases:caseSets,plans:planSets})),stdout:"pipe",stderr:"pipe"});
 expect(run.exitCode,new TextDecoder().decode(run.stderr)).toBe(0);
 const answer=JSON.parse(new TextDecoder().decode(run.stdout)) as {values:number[];plans:{keys:string[];after:number}[]};
 expect(caseSets.map(keepValueV1)).toEqual(answer.values);
 planSets.forEach((input,index)=>{const result=ours(input);expect({keys:result.keys,after:result.after}).toEqual(answer.plans[index]!);});
});
