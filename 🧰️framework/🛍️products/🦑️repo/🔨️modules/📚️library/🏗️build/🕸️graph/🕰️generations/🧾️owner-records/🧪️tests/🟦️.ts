import {afterAll,expect,test} from "bun:test";
import {copyFileSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {indexEnvironmentV1} from "../../🧩️environment-components/🟨️.mjs";
import {OWNER_RECORD_MESSAGES_V1,OWNER_RECORD_POLICY_V1 as P,assembleOwnerViewV1,auditSampleV1,closureReadyV1,createOwnerRecordStoreV1,makeOwnerRecordV1,movedComponentV1,readOwnerRecordV1,renderOwnerRecordMessageV1,publishOwnerRowsV1,verifierQueueV1,verifyOwnersV1} from "../🟨️.mjs";

const ORACLE=fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url)),COMPONENTS=fileURLToPath(new URL("../../🧩️environment-components/🧪️tests/🐍️oracle/🐍️.py",import.meta.url)),scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const fixture=async(seed:number,count:number):Promise<any[]>=>{
 const directory=mkdtempSync(join(tmpdir(),"owner-records-oracle-"));scratch.push(directory);
 const script=join(directory,"owners.py"),components=join(directory,"components.py"),file=join(directory,"worlds.json");copyFileSync(ORACLE,script);copyFileSync(COMPONENTS,components);
 const child=Bun.spawn(["python3","-I",script,file,String(seed),String(count),components],{stdout:"pipe",stderr:"pipe"});
 expect(await child.exited).toBe(0);return JSON.parse(readFileSync(file,"utf8")).worlds;
};
const closed=(reads:any)=>{const out:any={};for(const key of["owners","paths","packages","modules","workspaces"])if(reads[key].length)out[key]=reads[key];if(reads.lock)out.lock=true;return out;};
const byName=(records:any[])=>{const heads=new Map<string,any[]>();for(const record of records)(heads.get(record.name)??heads.set(record.name,[]).get(record.name)!).push(record);return heads;};
const memory=()=>{
 const files=new Map<string,{bytes:Uint8Array;at:number}>(),clock={now:0};
 const fs={
  async read(path:string){return files.get(path)?.bytes;},
  async write(path:string,bytes:Uint8Array,options?:{ifAbsent?:boolean}){if(options?.ifAbsent&&files.has(path))return false;files.set(path,{bytes,at:clock.now});return true;},
  async names(directory:string){return[...files.keys()].filter(path=>path.startsWith(directory+"/")&&!path.slice(directory.length+1).includes("/")).map(path=>path.slice(directory.length+1));},
  async list(directory:string){return[...files.entries()].filter(([path])=>path.startsWith(directory+"/")).map(([path,row])=>({name:path.slice(directory.length+1),modifiedMs:row.at}));},
  async remove(path:string){files.delete(path);},
 };
 return{files,clock,fs:fs as any};
};
const world=async()=>{
 const[first]=await fixture(31,1),index1=indexEnvironmentV1(first.env1),index2=indexEnvironmentV1(first.env2);
 const rowOf=(name:string)=>{const row=first.env1.owners.find((owner:string[])=>owner[0]===name);return{name,root:row[1],nativeRoot:row[2]};};
 const readsOf=(name:string)=>closed(first.records.find((record:any)=>record.name===name&&record.row).reads);
 const names:string[]=[...new Set<string>(first.records.map((record:any)=>record.name))];
 return{first,index1,index2,rowOf,readsOf,names};
};

test("records, views, queues, audit samples and closure answers equal the CPython oracle on random worlds, for a pinned environment, an edit, a code change and newer records of another implementation",async()=>{
 let stale=0,chosen=0,factsMoved=0;
 for(const w of await fixture(1129,40)){
  const index1=indexEnvironmentV1(w.env1),index2=indexEnvironmentV1(w.env2),records=w.records.map((record:any)=>({...record})),heads=byName(records);
  for(const record of records){
   if(record.seq===1&&record.implementation==="i1"){const made=makeOwnerRecordV1({row:{name:record.name,root:record.row[1],nativeRoot:record.row[2]},reads:closed(record.reads),inference:record.inference,inputs:record.inputs,fragment:record.fragment,implementation:record.implementation,seq:record.seq,at:record.at,by:record.by},index1);
    const{reads:_,row:__,...stored}=record;expect(JSON.parse(JSON.stringify(made))).toEqual(stored);}
  }
  const cases:[string,any,string][]=[["pinned",index1,"i1"],["edited",index2,"i1"],["code",index1,"i3"],["newer-code",index1,"i2"],["edited-newer-code",index2,"i2"],["facts",index1,"i1"],["facts-edited",index2,"i1"]];
  for(const[key,index,implementation]of cases){
   const expected=w.scenarios[key],stored=new Map([...heads].map(([name,list])=>[name,list.map(({reads:_,row:__,...rest}:any)=>rest)])),facts=expected.facts?(name:string)=>expected.facts[name]:undefined,view=assembleOwnerViewV1({heads:stored as any,index,implementation,names:w.names,facts});
   expect(view.chosen.map(record=>record.id)).toEqual(expected.view.chosen);expect(view.stale).toEqual(expected.view.stale);expect([...view.missing]).toEqual(expected.view.missing);
   expect(view.generation).toBe(expected.view.generation);expect([view.usable,view.total]).toEqual([expected.view.usable,expected.view.total]);
   expect(verifierQueueV1(view,expected.wanted)).toEqual(expected.queue);expect(auditSampleV1(view,5)).toEqual(expected.audit);
   const closure=closureReadyV1(view,expected.closureNames);expect({ready:closure.ready,blockers:closure.blockers}).toEqual(expected.closure);
   stale+=view.stale.length;chosen+=view.usable;if(key==="facts")factsMoved+=view.stale.filter(row=>row.component==="facts").length;
  }
 }
 expect(stale).toBeGreaterThan(100);expect(chosen).toBeGreaterThan(100);expect(factsMoved).toBeGreaterThan(20);
});

test("an environment edit stales only the owners whose components moved, a verifier republishes only those, the generation seals again, and the untouched records stay byte-identical",async()=>{
 const w=await world(),port=memory(),store=createOwnerRecordStoreV1({fs:port.fs,root:"r",now:()=>port.clock.now}),names=w.names,implementation="a".repeat(64);
 const derive=(counter:string[])=>async(name:string)=>{counter.push(name);return{row:w.rowOf(name),reads:w.readsOf(name),inference:"b".repeat(64),fragment:"f-"+name};};
 const all:string[]=[];
 const first=await verifyOwnersV1({queue:names,derive:derive(all),store,index:w.index1,implementation,by:"t",now:()=>port.clock.now});
 expect(first.published).toBe(names.length);
 const viewOf=async(index:any)=>assembleOwnerViewV1({heads:(await store.heads(names)).heads,index,implementation,names});
 const sealed=await viewOf(w.index1);expect([sealed.usable,sealed.total]).toEqual([names.length,names.length]);
 const edited=await viewOf(w.index2),flagged=w.first.flagged.filter((name:string)=>names.includes(name)).sort();
 expect(edited.stale.map(row=>row.name)).toEqual(flagged);expect(edited.generation).not.toBe(sealed.generation);
 const before=new Map([...port.files].map(([path,row])=>[path,row.bytes]));
 const rerun:string[]=[];
 const second=await verifyOwnersV1({queue:verifierQueueV1(edited),derive:derive(rerun),store,index:w.index2,implementation,by:"t",now:()=>port.clock.now});
 expect(rerun.sort()).toEqual(flagged);expect(second.published).toBe(flagged.length);
 const resealed=await viewOf(w.index2);expect(resealed.usable).toBe(resealed.total);
 for(const[path,bytes]of before)expect(port.files.get(path)!.bytes).toBe(bytes);
 const rolledBack=await viewOf(w.index1);expect(rolledBack.generation).toBe(sealed.generation);
});

test("a cancelled verification keeps every finished owner published and the next run queues only the rest; progress and the bilingual texts are reported",async()=>{
 const w=await world(),port=memory(),store=createOwnerRecordStoreV1({fs:port.fs,root:"r"}),controller=new AbortController(),implementation="c".repeat(64),said:string[]=[],steps:number[]=[];
 const derive=async(name:string,signal?:AbortSignal)=>{if(name===w.names[2])controller.abort();signal?.throwIfAborted();return{row:w.rowOf(name),reads:w.readsOf(name),inference:"d".repeat(64),fragment:"f"};};
 const run=await verifyOwnersV1({queue:w.names,derive,store,index:w.index1,implementation,by:"t",signal:controller.signal,progress:row=>{steps.push(row.done);},say:(key,fields)=>{said.push(renderOwnerRecordMessageV1(key,fields,"en"),renderOwnerRecordMessageV1(key,fields,"de"));}});
 expect([run.cancelled,run.published,run.done]).toEqual([true,2,2]);expect(steps).toEqual([1,2]);
 expect(said.at(-2)).toBe("graph: owner verification cancelled after 2 of "+w.names.length+" owners, the verified owners stay published");expect(said.at(-1)).toContain("abgebrochen");
 const view=assembleOwnerViewV1({heads:(await store.heads(w.names)).heads,index:w.index1,implementation,names:w.names});
 expect(view.usable).toBe(2);expect(verifierQueueV1(view)).toEqual(w.names.filter((name:string)=>!view.chosen.some(record=>record.name===name)).sort());
 const failing=await verifyOwnersV1({queue:["x","y"],derive:async name=>{if(name==="x")throw Error("boom");return undefined;},store,index:w.index1,implementation,by:"t"});
 expect(failing.failed).toEqual([{name:"x",reason:"boom"},{name:"y",reason:"absent"}]);expect(failing.published).toBe(0);
});

test("the store never overwrites: writing twice is a no-op, concurrent writers of one owner both stay and every reader picks the same head, damaged files are skipped and counted, an owner without files is missing",async()=>{
 const w=await world(),port=memory(),store=createOwnerRecordStoreV1({fs:port.fs,root:"r"}),name=w.names[0],implementation="e".repeat(64);
 const make=(inference:string,seq:number)=>makeOwnerRecordV1({row:w.rowOf(name),reads:w.readsOf(name),inference,fragment:"f",implementation,seq,at:1,by:"t"},w.index1);
 const one=make("1".repeat(64),0),two=make("2".repeat(64),0);
 expect(await store.put(one)).toBe(true);expect(await store.put(one)).toBe(false);expect(await store.nextSeq(name)).toBe(1);
 expect(await store.put(two)).toBe(true);expect(await store.nextSeq(name)).toBe(1);
 const head=(await store.heads([name])).heads.get(name)!;expect(head.map(record=>record.id)).toEqual([one,two].map(record=>record.id).sort().reverse());
 await store.put(make("3".repeat(64),1));
 const damaged=[...port.files.keys()].find(path=>path.includes("-"+two.id.slice(0,P.idDigits)))!;port.files.set(damaged,{bytes:Buffer.from("{}"),at:0});
 const again=await store.heads([name,"nobody"]);expect(again.corrupt).toBe(1);expect(again.heads.has("nobody")).toBe(false);expect(again.heads.get(name)!.length).toBe(2);
 expect(()=>readOwnerRecordV1(Buffer.from(JSON.stringify({...one,id:"0".repeat(64)})))).toThrow();
 expect(()=>readOwnerRecordV1(Buffer.from(JSON.stringify({...one,keys:[...one.keys].reverse()})))).toThrow();
 expect(()=>readOwnerRecordV1(Buffer.from(JSON.stringify({...one,extra:1})))).toThrow();
});

test("the sweep keeps the newest records, the pinned ones and the young ones; a rollback finds an older record again; a record without recorded reads reads the whole table",async()=>{
 const w=await world(),port=memory(),store=createOwnerRecordStoreV1({fs:port.fs,root:"r",now:()=>port.clock.now}),name=w.names[1],implementation="f".repeat(64);
 const records=[0,1,2,3,4,5].map(seq=>makeOwnerRecordV1({row:w.rowOf(name),reads:w.readsOf(name),inference:String(seq).repeat(64),fragment:"f",implementation,seq,at:1,by:"t"},w.index1));
 for(const[at,record]of records.entries()){port.clock.now=at*1000;await store.put(record);}
 port.clock.now=P.minimumAgeMilliseconds+2500;
 const result=await store.sweep({names:[name],pinned:new Set([records[0].id])});
 expect(result).toEqual({removed:1,kept:1});
 expect([...port.files.keys()].filter(path=>path.startsWith("r/")).length).toBe(P.retain+1);
 const star=makeOwnerRecordV1({row:w.rowOf(name),reads:undefined,inference:"9".repeat(64),fragment:"f",implementation,seq:9,at:1,by:"t"},w.index1);
 expect(star.keys).toEqual(["*"]);expect(movedComponentV1(star,w.index1,implementation)).toBeUndefined();
 expect(movedComponentV1(star,{...w.index2,tableDigest:"changed"},implementation)).toBe("*");
 expect(movedComponentV1(star,w.index1,"0".repeat(64))).toBe("implementation");
});

test("both languages declare the same messages with the same fields and no language is assumed",()=>{
 expect(Object.keys(OWNER_RECORD_MESSAGES_V1.de).sort()).toEqual(Object.keys(OWNER_RECORD_MESSAGES_V1.en).sort());
 for(const key of Object.keys(OWNER_RECORD_MESSAGES_V1.en))expect((OWNER_RECORD_MESSAGES_V1.de as any)[key].match(/\{\w+\}/gu).sort()).toEqual((OWNER_RECORD_MESSAGES_V1.en as any)[key].match(/\{\w+\}/gu).sort());
 expect(()=>renderOwnerRecordMessageV1("verified",{name:"a",id:"b"},undefined as any)).toThrow();
 expect(renderOwnerRecordMessageV1("usable",{usable:3,total:4,percent:75,environment:"abc"},"de")).toBe("Graph: 3 von 4 Ownern nutzbar (75 %) unter Umgebung abc");
});

test("publishing owner rows writes a record per untagged project row with recorded reads, exactly once; an environment edit writes only the owners whose components moved; progress and cancellation hold",async()=>{
 const w=await world(),port=memory(),store=createOwnerRecordStoreV1({fs:port.fs,root:"r"}),implementation="9".repeat(64),owners:Record<string,any>={};
 for(const name of w.names)owners[name]={...w.rowOf(name),kind:"project",fragment:String(w.names.indexOf(name)%10).repeat(64),reads:w.readsOf(name)};
 owners[w.names[0]].tag="tests";delete owners[w.names[1]].reads;owners[w.names[2]].kind="unavailable";
 const wanted=w.names.length-3,steps:number[]=[];
 const first=await publishOwnerRowsV1({owners,index:w.index1,implementation,store,at:1,by:"t",progress:row=>{steps.push(row.done);}});
 expect(first).toEqual({published:wanted,skipped:0,total:wanted});expect(steps.at(-1)).toBe(wanted);
 const again=await publishOwnerRowsV1({owners,index:w.index1,implementation,store,at:2,by:"t"});expect(again).toEqual({published:0,skipped:wanted,total:wanted});
 const edited=await publishOwnerRowsV1({owners,index:w.index2,implementation,store,at:3,by:"t"});
 const moved=w.first.flagged.filter((name:string)=>owners[name]&&!owners[name].tag&&owners[name].reads&&owners[name].kind==="project");
 expect(edited.published).toBe(moved.length);
 const controller=new AbortController();controller.abort();
 await expect(publishOwnerRowsV1({owners,index:w.index1,implementation,store,at:4,by:"t",signal:controller.signal})).rejects.toThrow();
});

test("a record holds under facts only when the pin observed its owner with the digest the record carries; a record without facts never holds under a pin with facts and always under a pin without",async()=>{
 const w=await world(),name=w.names[0]!,implementation="a".repeat(64),make=(inputs?:string|null)=>makeOwnerRecordV1({row:w.rowOf(name),reads:w.readsOf(name),inference:"b".repeat(64),inputs,fragment:"f",implementation,seq:0,at:1,by:"t"},w.index1);
 const seen=make("c".repeat(64)),blind=make(),view=(record:any,facts?:(owner:string)=>string|undefined)=>assembleOwnerViewV1({heads:new Map([[name,[record]]]),index:w.index1,implementation,names:[name],facts});
 expect(view(seen).usable).toBe(1);expect(view(blind).usable).toBe(1);
 expect(view(seen,()=>"c".repeat(64)).usable).toBe(1);expect(view(seen,()=>"d".repeat(64)).stale).toEqual([{name,component:"facts"}]);
 expect(view(seen,()=>undefined).usable).toBe(0);expect(view(blind,()=>"c".repeat(64)).usable).toBe(0);expect(view(blind,()=>undefined).usable).toBe(0);
 expect(seen.id).not.toBe(make("d".repeat(64)).id);expect(seen.id).not.toBe(blind.id);expect(movedComponentV1(seen,w.index1,implementation,()=>"d".repeat(64))).toBe("facts");
 expect(()=>readOwnerRecordV1(Buffer.from(JSON.stringify({...JSON.parse(JSON.stringify(seen)),inputs:"zz"})))).toThrow();
 expect(readOwnerRecordV1(Buffer.from(JSON.stringify(blind))).inputs).toBeNull();
});
