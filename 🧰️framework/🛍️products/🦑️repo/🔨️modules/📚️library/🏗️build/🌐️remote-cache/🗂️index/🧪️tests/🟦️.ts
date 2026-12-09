import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {shareRemoteCacheMetaStringsV1,type RemoteCacheMetaV1} from "../../🏷️retention/🟦️.ts";
import {RemoteCacheDigestTableV1,RemoteCacheIndexV1} from "../🟦️.ts";
import fixtures from "./🧫️fixtures/🔣️.json" with {type:"json"};

const python=testPythonV1(),oracle=join(import.meta.dir,"🐍️oracle","🐍️.py"),sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const seeded=(seed:number)=>()=>{seed=(seed*1664525+1013904223)>>>0;return seed/4294967296;};
type Operation=Readonly<{op:string;key:string;size?:number;accessed?:number;slot?:string;storedAt?:number;refs?:readonly string[];declaration?:Readonly<{kind:string;toolchain:string;self?:string;sources:readonly (readonly [string,string])[];externs:readonly string[];units?:readonly string[]}>}>;
type Scenario=Readonly<{name:string;operations:readonly Operation[];slots:readonly Readonly<{namespace:string;slot:string;limit:number}>[];expected?:unknown}>;
const metaOf=(row:Operation):RemoteCacheMetaV1=>({version:1,slot:sha(row.slot!),storedAt:row.storedAt!,refs:row.refs!.map(sha),...row.declaration===undefined?{}:{declaration:{version:2,kind:row.declaration.kind as "rust-unit",toolchain:sha(row.declaration.toolchain),...row.declaration.self===undefined?{}:{self:sha(row.declaration.self)},sources:row.declaration.sources.map(([path,text])=>({path,sha256:sha(text)})),externs:row.declaration.externs.map(sha),...row.declaration.units===undefined?{}:{units:row.declaration.units.map(sha)}}}});
const replay=(scenario:Scenario)=>{
 const index=new RemoteCacheIndexV1(),labels=new Map<string,string>();
 for(const row of scenario.operations){
  for(const label of row.refs??[])labels.set(sha(label),label);
  if(row.op==="put")index.upsert(row.key,row.size!,row.accessed!);
  else if(row.op==="remove")index.remove(row.key);
  else if(row.op==="refs")index.setRefs(index.row(row.key),row.refs!.map(sha));
  else{const meta=metaOf(row),at=index.row(row.key);index.setMeta(at,meta);expect<unknown>(index.meta(at),`${scenario.name}: the sidecar reads back as it was taken in`).toEqual(meta);}
 }
 const referenced:Record<string,number>={};
 for(const key of index.keys())for(const id of index.refIds(index.row(key))){const label=labels.get(index.digests.hex(id))!;referenced[label]=(referenced[label]??0)+1;}
 for(const [hash,label] of labels){const id=index.digests.find(hash);expect(id===-1?0:index.digests.referencedBy(id),`${scenario.name}: reference count of ${label}`).toBe(referenced[label]??0);}
 return {index,answer:{entries:index.size,bytes:index.bytes,slotted:index.slotted,slots:scenario.slots.map(ask=>index.keysOfSlot(ask.namespace,sha(ask.slot),ask.limit).map(row=>row.key)),referenced:Object.fromEntries(Object.entries(referenced).sort(([left],[right])=>left<right?-1:1))}};
};
const randomScenario=(seed:number):Scenario=>{
 const next=seeded(seed),operations:Operation[]=[],keys=Array.from({length:12},(_,index)=>`${index%3===0?"other":"main"}/ac/0${index%4}/k${index}`),present=new Set<string>(),label=(prefix:string,count:number)=>`${prefix}${Math.floor(next()*count)}`;
 for(let step=0;step<160;step++){
  const key=keys[Math.floor(next()*keys.length)]!,roll=next();
  if(!present.has(key)||roll<0.2){operations.push({op:"put",key,size:Math.floor(next()*1000),accessed:step});present.add(key);continue;}
  if(roll<0.3){operations.push({op:"remove",key});present.delete(key);continue;}
  const refs=Array.from({length:Math.floor(next()*4)},()=>label("b",20));
  if(roll<0.45){operations.push({op:"refs",key,refs});continue;}
  operations.push({op:"meta",key,slot:label("s",4),storedAt:Math.floor(next()*6),refs,...next()<0.5?{}:{declaration:{kind:"rust-unit",toolchain:label("t",2),...next()<0.5?{self:label("k",12)}:{},sources:Array.from({length:Math.floor(next()*3)},()=>[label("src/",5),label("v",3)] as const),externs:Array.from({length:Math.floor(next()*3)},()=>label("b",20)),...next()<0.5?{}:{units:[label("k",12)]}}}});
 }
 return {name:`seed ${seed}`,operations,slots:[...["main","other"].flatMap(namespace=>Array.from({length:4},(_,slot)=>({namespace,slot:`s${slot}`,limit:1+Math.floor(next()*4)})))]};
};

test("every scenario of the shared fixture answers its expectation and the independent Python model",()=>{
 for(const scenario of fixtures.scenarios as unknown as readonly Scenario[])expect<unknown>(replay(scenario).answer,scenario.name).toEqual(scenario.expected);
 if(!python)return;
 const run=Bun.spawnSync([python,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify(fixtures)),stdout:"pipe",stderr:"pipe"});
 expect(run.exitCode,run.stderr.toString()).toBe(0);
 expect<unknown>(JSON.parse(run.stdout.toString())).toEqual(fixtures.scenarios.map(scenario=>scenario.expected));
});

test.skipIf(!python)("120 seeded operation scripts answer what the independent Python model answers",()=>{
 const scenarios=Array.from({length:120},(_,index)=>randomScenario(20261204+index));
 const run=Bun.spawnSync([python!,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify({scenarios})),stdout:"pipe",stderr:"pipe"});
 expect(run.exitCode,run.stderr.toString()).toBe(0);
 const model=JSON.parse(run.stdout.toString()) as unknown[];
 scenarios.forEach((scenario,index)=>expect<unknown>(replay(scenario).answer,scenario.name).toEqual(model[index]));
});

test("the digest table finds, frees and reuses ids like a map of 200 000 random operations, a paused table reuses no id and a name that is no digest is held as text",()=>{
 const table=new RemoteCacheDigestTableV1(),model=new Map<string,{id:number;uses:number}>(),next=seeded(7),pool=Array.from({length:5000},(_,index)=>sha(`d${index}`));
 for(let step=0;step<200_000;step++){
  const hex=pool[Math.floor(next()*pool.length)]!,known=model.get(hex);
  if(known===undefined||next()<0.55){const id=table.intern(hex);if(known)expect(id).toBe(known.id);model.set(hex,{id,uses:(known?.uses??0)+1});}
  else{table.release(known.id);if(--known.uses===0)model.delete(hex);}
  if(step%997===0)for(const [text,row] of model){expect(table.find(text)).toBe(row.id);expect(table.hex(row.id)).toBe(text);}
 }
 expect(table.count).toBe(model.size);
 for(const hex of pool)expect(table.find(hex)).toBe(model.get(hex)?.id??-1);
 const kept=table.intern(sha("kept"));const pass=table.pause();table.release(kept);const fresh=table.intern(sha("fresh"));
 expect(fresh,"an id freed while paused is not handed out again").not.toBe(kept);expect(table.hex(kept),"its digest still reads").toBe(sha("kept"));
 table.resume(pass);table.release(fresh);expect(table.intern(sha("again"))).toBe(fresh);
 const text=table.intern("selection"),upper=table.intern("ABC"),count=table.count;
 expect([table.hex(text),table.hex(upper),table.find("selection"),table.intern("selection")]).toEqual(["selection","ABC",text,text]);
 table.release(text);table.release(text);table.release(upper);
 expect([table.find("selection"),table.find("ABC"),table.count]).toEqual([-1,-1,count-2]);
},60_000);

test("a paused index keeps the key and the columns of a removed row and reuses no row until it resumes",()=>{
 const index=new RemoteCacheIndexV1(),first=index.upsert("main/ac/00/one",5,1);index.setMeta(first,{slot:sha("s"),storedAt:3,refs:[sha("b")]});
 const blob=index.refIds(first)[0]!;const pass=index.pause();index.remove("main/ac/00/one");const second=index.upsert("main/ac/00/two",7,2);
 expect(second).not.toBe(first);expect(index.alive(first)).toBe(false);expect(index.key(first)).toBe("main/ac/00/one");expect(index.digests.find(sha("b"))).toBe(-1);expect(index.digests.hex(blob)).toBe(sha("b"));
 index.resume(pass);index.remove("main/ac/00/two");expect(index.upsert("main/ac/00/three",1,1)).toBe(second);
 expect(index.size).toBe(1);expect(index.bytes).toBe(1);expect(index.slotted).toBe(0);expect(index.digests.count).toBe(0);
});

const realistic=(index:number,next:()=>number):RemoteCacheMetaV1=>({version:1,slot:sha(`slot${index%40000}`),storedAt:1_800_000_000_000+index,refs:Array.from({length:1+Math.floor(next()*8)},(_,row)=>sha(`out${index}-${row}`)),...next()<0.5?{}:{declaration:{version:2,kind:"rust-unit",self:sha(`self${index}`),toolchain:sha("toolchain"),sources:Array.from({length:Math.floor(next()*12)},()=>{const file=Math.floor(next()*3000);return {path:`✏️s/🔌️plugins/📦️packages/crate${file}/src/🦀️.rs`,sha256:sha(`v${file}`)};}),externs:Array.from({length:Math.floor(next()*10)},()=>sha(`out${Math.floor(next()*index)}-0`)),units:Array.from({length:Math.floor(next()*10)},()=>sha(`self${Math.floor(next()*index)}`))}}});
const settled=async():Promise<number>=>{const specifier="bun:jsc",jsc=await import(specifier) as {heapSize():number};Bun.gc(true);Bun.gc(true);return jsc.heapSize();};

test("forty thousand sidecars of the fleet's shape take under three fifths of the heap the shared parsed sidecars take (a third on the sidecars of the fleet cache), and the footprint the index reports is within a factor of two of the heap it holds",async()=>{
 const count=40_000,keys=Array.from({length:count},(_,index)=>`main/ac/${(index%256).toString(16).padStart(2,"0")}/${sha(`key${index}`)}`);
 let next=seeded(3),base=await settled();let parsed:Map<string,RemoteCacheMetaV1>|undefined=new Map(keys.map((key,index)=>[key,shareRemoteCacheMetaStringsV1(JSON.parse(JSON.stringify(realistic(index,next))) as RemoteCacheMetaV1)]));
 const parsedBytes=(await settled())-base;expect(parsed.size).toBe(count);parsed=undefined;
 next=seeded(3);base=await settled();let index:RemoteCacheIndexV1|undefined=new RemoteCacheIndexV1();
 for(const [at,key] of keys.entries()){const row=index.upsert(key,500,at);index.setMeta(row,JSON.parse(JSON.stringify(realistic(at,next))) as RemoteCacheMetaV1);}
 const indexBytes=(await settled())-base,reported=index.footprintBytes;expect(index.size).toBe(count);
 expect(indexBytes,`index ${indexBytes} B against parsed sidecars ${parsedBytes} B`).toBeLessThan(parsedBytes*0.6);
 expect(reported).toBeGreaterThan(indexBytes/2);expect(reported).toBeLessThan(indexBytes*2);
 index=undefined;
},60_000);

test("twenty rounds that replace, remove and add a quarter of 20 000 rows keep the retained heap and the footprint flat",async()=>{
 const index=new RemoteCacheIndexV1(),next=seeded(11),count=20_000,key=(serial:number)=>`main/ac/${(serial%256).toString(16).padStart(2,"0")}/${sha(`key${serial}`)}`;let serial=0;
 for(;serial<count;serial++)index.setMeta(index.upsert(key(serial),500,serial),realistic(serial,next));
 const heaps:number[]=[],footprints:number[]=[];
 for(let round=0;round<20;round++){
  const rows=index.rows();
  for(let at=0;at<rows.length;at+=4){const victim=index.key(rows[at]!);if(at%8===0)index.setMeta(rows[at]!,realistic(serial++,next));else{index.remove(victim);index.setMeta(index.upsert(key(serial),500,serial),realistic(serial,next));serial++;}}
  index.shrink();heaps.push(await settled());footprints.push(index.footprintBytes);
 }
 expect(index.size).toBe(count);
 const early=Math.max(...heaps.slice(3,8)),late=Math.max(...heaps.slice(15));
 expect(late,`heap ${heaps.map(bytes=>Math.round(bytes/1048576)).join(",")} MiB`).toBeLessThan(early*1.15);
 expect(Math.max(...footprints.slice(15))).toBeLessThan(Math.max(...footprints.slice(3,8))*1.15);
},120_000);
