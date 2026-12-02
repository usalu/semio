import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {copyFileSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {GENERATION_POLICY_V1,createNodeFilePortV1} from "../../../🟨️.mjs";
import {environmentPartsV1} from "../../../🌍️environment/🟨️.mjs";
import {indexEnvironmentV1} from "../../../🧩️environment-components/🟨️.mjs";
import {OWNER_RECORD_POLICY_V1,createOwnerRecordStoreV1,makeOwnerRecordV1,ownerRecordHoldsV1,retargetOwnerRecordV1} from "../../🟨️.mjs";
import {createPartRecordStoreV1,makePartRecordV1} from "../../🌐️part-records/🟨️.mjs";
import {FLEET_MESSAGES_V1,FLEET_POLICY_V1 as P,createFleetExchangeV1,createFleetPublisherV1,fleetKeyV1,mergeHeadV1,readOwnerNoteV1,renderFleetMessageV1,treeFingerprintV1} from "../🟨️.mjs";

const ORACLE=fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url)),scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(bytes:Uint8Array|string)=>createHash("sha256").update(bytes).digest("hex");
const fixture=async(seed:number,count:number):Promise<any>=>{
 const directory=mkdtempSync(join(tmpdir(),"fleet-exchange-oracle-"));scratch.push(directory);const script=join(directory,"o.py"),file=join(directory,"w.json");copyFileSync(ORACLE,script);
 const child=Bun.spawn(["python3","-I",script,file,String(seed),String(count)],{stdout:"pipe",stderr:"pipe"});expect(await child.exited).toBe(0);return JSON.parse(readFileSync(file,"utf8"));
};
const memory=()=>{
 const files=new Map<string,Uint8Array>();
 return{files,fs:{
  async read(path:string){return files.get(path);},
  async write(path:string,bytes:Uint8Array,options?:{ifAbsent?:boolean}){if(options?.ifAbsent&&files.has(path))return false;files.set(path,bytes);return true;},
  async names(directory:string){return[...files.keys()].filter(path=>path.startsWith(directory+"/")&&!path.slice(directory.length+1).includes("/")).map(path=>path.slice(directory.length+1));},
  async list(directory:string){return[...files.keys()].filter(path=>path.startsWith(directory+"/")).map(path=>({name:path.slice(directory.length+1),modifiedMs:0}));},
  async remove(path:string){files.delete(path);},
 } as any};
};
const store=()=>{
 const blobs=new Map<string,Uint8Array>(),heads=new Map<string,Uint8Array>(),calls={missing:0,put:0,get:0,putHead:0,getHead:0},fault={on:false};
 const gate=()=>{if(fault.on)throw Error("store unavailable");};
 return{blobs,heads,calls,fault,port:{
  async missing(digests:any[]){calls.missing++;gate();return digests.filter(digest=>!blobs.has(digest.hash));},
  async put(digest:any,bytes:Uint8Array){calls.put++;gate();if(sha(bytes)!==digest.hash)throw Error("digest");blobs.set(digest.hash,bytes);},
  async get(digest:any){calls.get++;gate();return blobs.get(digest.hash);},
  async putHead(key:string,note:Uint8Array,digests:any[]){calls.putHead++;gate();for(const digest of digests)if(!blobs.has(digest.hash))throw Error("missing output "+digest.hash);heads.set(key,note);},
  async getHead(key:string){calls.getHead++;gate();return heads.get(key);},
 }};
};
const machine=(root:string)=>{
 const generation=memory(),documents=new Map<string,Uint8Array>(),directory="g";
 const key=(input:{directory:string;extension:string;name:string})=>`${directory}/${input.directory}/${input.name}${input.extension}`;
 const port={
  async neutral(input:{directory:string;extension:string;name:string}){const bytes=documents.get(key(input));if(!bytes)return undefined;const moved=Buffer.from(Buffer.from(bytes).toString("utf8").replaceAll(root,"⟦root⟧"));return{hash:sha(moved),bytes:moved};},
  async install(input:{directory:string;extension:string;bytes:Uint8Array}){const moved=Buffer.from(Buffer.from(input.bytes).toString("utf8").replaceAll("⟦root⟧",root)),name=sha(moved);documents.set(key({...input,name}),moved);return name;},
 };
 const records=createOwnerRecordStoreV1({fs:generation.fs,root:"/r"}),parts=createPartRecordStoreV1({fs:generation.fs,root:"/p"});
 const document=(directory:string,extension:string,text:string)=>{const bytes=Buffer.from(text.replaceAll("@",root)),name=sha(bytes);documents.set(key({directory,extension,name}),bytes);return name;};
 return{records,parts,port,documents,document,root};
};
const environment=(taxonomy="t")=>indexEnvironmentV1(environmentPartsV1({owners:[["a","a",null],["b","b",null],["c","c",null]],packages:[],modules:[],workspaces:[],lock:null,taxonomy}) as any);
const IMPLEMENTATION="2".repeat(64);
const clock=()=>{const time={now:1000};return{time,now:()=>time.now};};
const publish=async(source:ReturnType<typeof machine>,index:any,names:string[],options:{at?:number;facts?:string}={})=>{
 for(const name of names){
  const fragment=source.document(P.ownerDirectory,P.ownerExtension,"{\"root\":\"@/"+name+"\",\"at\":"+(options.at??1)+"}");
  await source.records.put(makeOwnerRecordV1({row:{name,root:name},reads:undefined,inference:fragment,inputs:options.facts??null,fragment,implementation:IMPLEMENTATION,seq:await source.records.nextSeq(name),at:options.at??1,by:"t"},index));
 }
};
const fleet=(shared:ReturnType<typeof store>,source:ReturnType<typeof machine>,extra:{upload?:boolean;say?:any;now?:()=>number}={})=>createFleetExchangeV1({port:shared.port,documents:source.port as any,platform:"p",...extra});

test("head keys, tree fingerprints, head merges and retargeted record ids equal the CPython oracle",async()=>{
 const w=await fixture(2911,60);
 for(const row of w.keys)expect(fleetKeyV1(row.kind,row.fields)).toBe(row.key);
 for(const row of w.trees){
  const index={rows:new Map<string,any>(row.names.map((name:string)=>[name,[name,name,null]])),tableDigest:row.table} as any;
  expect(treeFingerprintV1({identity:row.identity,platform:row.platform,code:row.code,index,facts:row.facts?(name:string)=>row.facts[name]??undefined:undefined})).toBe(row.tree);
 }
 for(const row of w.merges){
  const entry=(e:any)=>({...e,record:{hash:"a".repeat(64),size:1},fragment:{hash:"b".repeat(64),size:1}});
  expect(mergeHeadV1(row.existing.map(entry),row.fresh.map(entry),row.limit).map(e=>[e.id,e.at])).toEqual(row.expected);
 }
 for(const row of w.retargets){
  const record={version:1,kind:"edges",name:row.name,id:"0".repeat(64),inference:row.inference,inputs:row.inputs,fragment:row.fragment,implementation:row.implementation,keys:["*"],stamps:["0".repeat(12)],readsDigest:row.readsDigest,seq:3,at:1,by:"t"};
  const moved=retargetOwnerRecordV1(record as any,{fragment:row.moved});
  expect([moved.inference,moved.id,moved.fragment,moved.seq]).toEqual([row.expected.inference,row.expected.id,row.moved,3]);
  expect(retargetOwnerRecordV1(record as any,{fragment:row.moved,seq:9}).seq).toBe(9);
 }
});

test("a record one machine planned is fetched by a machine whose checkout lies elsewhere: the fragment is installed under the name of its own bytes and the record holds there",async()=>{
 const shared=store(),a=machine("/work/a"),b=machine("/other/b"),index=environment(),said:any[]=[];
 await publish(a,index,["a","b","c"]);
 const sent=await fleet(shared,a,{say:(key:string,fields:any)=>said.push({key,...fields})}).publishOwners({identity:"id",names:["a","b","c"],records:a.records});
 expect(sent).toMatchObject({wanted:3,records:3,skipped:0,unchanged:0});expect(sent.sent).toBe(6);expect(said[0]).toMatchObject({key:"published",records:3});
 const neutral=readOwnerNoteV1(shared.heads.get(fleetKeyV1("owner",["id","p","a"]))!,"a");expect(neutral.entries).toHaveLength(1);
 expect(Buffer.from(shared.blobs.get(neutral.entries[0]!.fragment.hash)!).toString()).toBe("{\"root\":\"⟦root⟧/a\",\"at\":1}");
 const got=await fleet(shared,b,{say:(key:string,fields:any)=>said.push({key,...fields})}).fetchOwners({identity:"id",names:["c","b","a"],holds:record=>ownerRecordHoldsV1(record,index,IMPLEMENTATION),records:b.records});
 expect(got).toMatchObject({wanted:3,fetched:3,absent:0,stale:0,invalid:0});expect(said.at(-1)).toMatchObject({key:"fetched",fetched:3});
 const{heads}=await b.records.heads(["a","b","c"]);
 for(const name of["a","b","c"]){
  const record=heads.get(name)![0]!,local=Buffer.from(b.documents.get(`g/${P.ownerDirectory}/${record.fragment}${P.ownerExtension}`)!).toString();
  expect(local).toBe("{\"root\":\"/other/b/"+name+"\",\"at\":1}");expect(record.fragment).toBe(sha(local));expect(record.inference).toBe(record.fragment);expect(ownerRecordHoldsV1(record,index,IMPLEMENTATION)).toBe(true);
 }
 const again=await fleet(shared,b).publishOwners({identity:"id",names:["a","b","c"],records:b.records});
 expect(again).toMatchObject({records:0,sent:0,unchanged:3});expect(shared.calls.putHead).toBe(3);
});

test("a record made for another tree is judged by the reader, not trusted: it is counted stale and nothing is installed or written",async()=>{
 const shared=store(),a=machine("/work/a"),b=machine("/work/b");
 await publish(a,environment("t"),["a","b"]);await fleet(shared,a).publishOwners({identity:"id",names:["a","b"],records:a.records});
 const other=environment("moved"),got=await fleet(shared,b).fetchOwners({identity:"id",names:["a","b","zzz"],holds:record=>ownerRecordHoldsV1(record,other,IMPLEMENTATION),records:b.records});
 expect(got).toMatchObject({fetched:0,stale:2,absent:1});expect(b.documents.size).toBe(0);expect((await b.records.heads(["a","b"])).heads.size).toBe(0);
 const foreign=await fleet(shared,b).fetchOwners({identity:"id2",names:["a"],holds:()=>true,records:b.records});expect(foreign).toMatchObject({fetched:0,absent:1});
 const facts=await fleet(shared,b).fetchOwners({identity:"id",names:["a"],holds:record=>ownerRecordHoldsV1(record,environment("t"),IMPLEMENTATION,()=>"f".repeat(64)),records:b.records});expect(facts).toMatchObject({fetched:0,stale:1});
});

test("heads of several producers merge to the newest three, a damaged blob or note is invalid and never installed, a lost blob is sent again",async()=>{
 const shared=store(),index=environment(),producers=[1,2,3,4].map(at=>machine("/m"+at));
 for(const[at,producer]of producers.entries()){await publish(producer,index,["a"],{at:at+1,facts:String(at).repeat(64)});await fleet(shared,producer).publishOwners({identity:"id",names:["a"],records:producer.records});}
 const key=fleetKeyV1("owner",["id","p","a"]),note=readOwnerNoteV1(shared.heads.get(key)!,"a");expect(note.entries.map(entry=>entry.at)).toEqual([4,3,2]);
 const reader=machine("/r"),holds=()=>true;
 const entry=note.entries[0]!,good=shared.blobs.get(entry.record.hash)!;
 shared.blobs.set(entry.record.hash,Buffer.from("x".repeat(good.length)));
 const second=entry.fragment.hash;
 expect((await fleet(shared,reader).fetchOwners({identity:"id",names:["a"],holds,records:reader.records})).fetched).toBe(1);
 expect((await reader.records.heads(["a"])).heads.get("a")![0]!.at).toBe(3);
 shared.blobs.set(entry.record.hash,good);shared.blobs.delete(second);
 const lost=await fleet(shared,producers[3]!).publishOwners({identity:"id",names:["a"],records:producers[3]!.records});
 expect(lost).toMatchObject({sent:1,unchanged:1});expect(shared.blobs.has(second)).toBe(true);
 shared.heads.set(key,Buffer.from("{\"version\":1}"));
 const broken=await fleet(shared,machine("/q")).fetchOwners({identity:"id",names:["a"],holds,records:machine("/q").records});expect(broken).toMatchObject({invalid:1,fetched:0});
 const recovered=await fleet(shared,producers[3]!).publishOwners({identity:"id",names:["a"],records:producers[3]!.records});expect(recovered.records).toBe(1);
});

test("an unreachable store pauses the exchange once and answers what it has; the pause ends after the retry interval; an aborted signal throws; a reader without upload writes nothing",async()=>{
 const shared=store(),a=machine("/work/a"),index=environment(),said:any[]=[],time=clock();
 await publish(a,index,["a"]);shared.fault.on=true;
 const exchange=fleet(shared,a,{say:(key:string,fields:any)=>said.push({key,...fields}),now:time.now}),input={identity:"id",names:["a"],holds:()=>true,records:a.records};
 expect(await exchange.fetchOwners(input)).toMatchObject({fetched:0,paused:true});expect(said).toHaveLength(1);expect(said[0]).toMatchObject({key:"failed",reason:"store unavailable"});
 const calls=shared.calls.getHead;
 expect(await exchange.fetchOwners(input)).toMatchObject({paused:true});expect(await exchange.publishOwners({identity:"id",names:["a"],records:a.records})).toMatchObject({paused:true});expect(shared.calls.getHead).toBe(calls);expect(exchange.paused()).toBe(true);
 time.time.now+=P.retryMilliseconds+1;shared.fault.on=false;expect(exchange.paused()).toBe(false);
 expect((await exchange.publishOwners({identity:"id",names:["a"],records:a.records})).records).toBe(1);
 const control=new AbortController();control.abort();await expect(exchange.fetchOwners({...input,signal:control.signal})).rejects.toBeDefined();
 const reader=fleet(shared,a,{upload:false}),before=shared.calls.putHead;expect(await reader.publishOwners({identity:"id",names:["a"],records:a.records})).toMatchObject({records:0});expect(shared.calls.putHead).toBe(before);
});

test("the part records of an environment are published under the fingerprint of the tree and fetched by a machine with the same tree, with their documents installed; another tree or environment gets nothing",async()=>{
 const shared=store(),a=machine("/work/a"),b=machine("/work/b"),env="e".repeat(64),tree="7".repeat(64);
 for(const[part,spec]of Object.entries(P.parts)){
  const value=a.document(spec.directory,spec.extension,"{\"part\":\""+part+"\",\"root\":\"@\"}");
  await a.parts.put(makePartRecordV1({part:part as any,env,inputs:{x:"1".repeat(64)},value,membership:part==="frontier"?"m".repeat(8):null,seq:0,at:5,by:"t"}));
 }
 const sent=await fleet(shared,a).publishParts({identity:"id",env,tree,parts:a.parts});expect(sent).toMatchObject({parts:3,sent:6});
 expect(await fleet(shared,a).publishParts({identity:"id",env,tree,parts:a.parts})).toMatchObject({parts:0,sent:0});
 const said:any[]=[];
 expect(await fleet(shared,b).fetchParts({identity:"id",env,tree:"8".repeat(64),parts:b.parts})).toMatchObject({parts:0,absent:3});
 expect(await fleet(shared,b).fetchParts({identity:"id",env:"d".repeat(64),tree,parts:b.parts})).toMatchObject({parts:0,invalid:3});
 expect(await fleet(shared,b,{say:(key:string,fields:any)=>said.push({key,...fields})}).fetchParts({identity:"id",env,tree,parts:b.parts})).toMatchObject({parts:3,absent:0,invalid:0});expect(said[0]).toMatchObject({key:"partsFetched",parts:3,tree:"77777777"});
 for(const[part,spec]of Object.entries(P.parts)){
  const record=(await b.parts.newest(part as any,env))!,text=Buffer.from(b.documents.get(`g/${spec.directory}/${record.value}${spec.extension}`)!).toString();
  expect(text).toBe("{\"part\":\""+part+"\",\"root\":\"/work/b\"}");expect(record.value).toBe(sha(text));expect(record.inputs).toEqual({x:"1".repeat(64)});
 }
 expect(await fleet(shared,b).fetchParts({identity:"id",env,tree,parts:b.parts})).toMatchObject({parts:0});
});

test("the background publisher publishes a queued name once, in batches, never throws into the build and stops on its signal",async()=>{
 const calls:string[][]=[];let fail=false;
 const exchange={publishOwners:async(input:any)=>{calls.push([...input.names]);if(fail)throw Error("x");return{};}} as any,publisher=createFleetPublisherV1({exchange,records:{} as any,identity:async()=>"id",batch:2});
 publisher.schedule(["a","b","c"]);publisher.schedule(["c","d"]);await publisher.idle();expect(calls.flat().sort()).toEqual(["a","b","c","d"]);expect(calls.every(call=>call.length<=2)).toBe(true);
 fail=true;publisher.schedule(["e"]);await publisher.idle();expect(calls.at(-1)).toEqual(["e"]);
 const control=new AbortController(),stopped=createFleetPublisherV1({exchange,records:{} as any,identity:async()=>"id",signal:control.signal});control.abort();const before=calls.length;stopped.schedule(["f"]);await stopped.idle();expect(calls.length).toBe(before);
});

test("the declared policy names the part directories of the generation store and every message exists in both languages with the same fields",()=>{
 expect(P.parts.global.directory).toBe(GENERATION_POLICY_V1.fragments);expect(P.ownerDirectory).toBe(GENERATION_POLICY_V1.fragments);
 expect(P.parts.facts.directory).toBe(GENERATION_POLICY_V1.indexes);expect(P.parts.frontier.directory).toBe(GENERATION_POLICY_V1.frontiers);
 expect(Object.keys(FLEET_MESSAGES_V1.en).sort()).toEqual(Object.keys(FLEET_MESSAGES_V1.de).sort());
 for(const key of Object.keys(FLEET_MESSAGES_V1.en)){
  const fields=(text:string)=>[...text.matchAll(/\{(\w+)\}/gu)].map(match=>match[1]).sort();
  expect(fields((FLEET_MESSAGES_V1.de as any)[key])).toEqual(fields((FLEET_MESSAGES_V1.en as any)[key]));
 }
 expect(renderFleetMessageV1("fetched",{fetched:2,wanted:3,absent:1,stale:0},"de")).toBe("Graph: 2 von 3 Owner-Einträgen aus der Flotte übernommen (1 nicht veröffentlicht, 0 für einen anderen Baum gemacht)");
 expect(()=>renderFleetMessageV1("fetched",{},"fr" as any)).toThrow();
 const entry=(size:number,document:number)=>({id:"a".repeat(64),at:1,record:{hash:"b".repeat(64),size},fragment:{hash:"c".repeat(64),size:document}}),note=(row:object)=>Buffer.from(JSON.stringify({version:1,kind:"owner",name:"a",entries:[row]}));
 expect(readOwnerNoteV1(note(entry(P.maximumRecordBytes,P.maximumDocumentBytes)),"a").entries).toHaveLength(1);
 expect(()=>readOwnerNoteV1(note(entry(P.maximumRecordBytes+1,1)),"a")).toThrow();expect(()=>readOwnerNoteV1(note(entry(1,P.maximumDocumentBytes+1)),"a")).toThrow();expect(()=>readOwnerNoteV1(note(entry(0,1)),"a")).toThrow();expect(()=>readOwnerNoteV1(note(entry(1,1)),"b")).toThrow();
});

test("the store names the fragment documents of the retained records of every owner, so the retirement of old generations keeps what a fetched or derived record points at",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"owner-fragments-"));scratch.push(directory);
 const records=createOwnerRecordStoreV1({fs:createNodeFilePortV1(),root:join(directory,"owner-records")}),index=environment(),digest=(text:string)=>sha(text),expected=new Set<string>();
 expect(await records.fragments()).toEqual(new Set());
 for(const name of["a","b"])for(let seq=0;seq<OWNER_RECORD_POLICY_V1.retain+2;seq++){
  const fragment=digest(name+seq);
  await records.put(makeOwnerRecordV1({row:{name,root:name},reads:undefined,inference:fragment,fragment,implementation:IMPLEMENTATION,seq,at:seq,by:"t"},index));
  if(seq>=2)expected.add(fragment);
 }
 expect(await records.fragments()).toEqual(expected);
 const control=new AbortController();control.abort();await expect(records.fragments({signal:control.signal})).rejects.toBeDefined();
});
