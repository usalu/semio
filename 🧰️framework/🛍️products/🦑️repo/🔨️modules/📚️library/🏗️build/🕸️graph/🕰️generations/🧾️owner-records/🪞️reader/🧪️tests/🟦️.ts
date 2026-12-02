import {afterAll,expect,test} from "bun:test";
import {copyFileSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {environmentPartsV1} from "../../../🌍️environment/🟨️.mjs";
import {indexEnvironmentV1} from "../../../🧩️environment-components/🟨️.mjs";
import {createOwnerRecordStoreV1,makeOwnerRecordV1} from "../../🟨️.mjs";
import {createPartRecordStoreV1} from "../../🌐️part-records/🟨️.mjs";
import {createHash} from "node:crypto";
import {createFleetExchangeV1} from "../../🛰️fleet-exchange/🟨️.mjs";
import {composeViewManifestV1,ownerTableOfManifestV1,pinOfManifestV1,renderViewCoverageV1,viewRowV1,withOwnerViewV1} from "../🟨️.mjs";

const ORACLE=fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url)),scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const worlds=async(seed:number,count:number):Promise<any[]>=>{
 const directory=mkdtempSync(join(tmpdir(),"reader-oracle-"));scratch.push(directory);const script=join(directory,"o.py"),file=join(directory,"w.json");copyFileSync(ORACLE,script);
 const child=Bun.spawn(["python3","-I",script,file,String(seed),String(count)],{stdout:"pipe",stderr:"pipe"});expect(await child.exited).toBe(0);return JSON.parse(readFileSync(file,"utf8")).worlds;
};
const memory=()=>{
 const files=new Map<string,Uint8Array>();
 const fs={async read(path:string){return files.get(path);},async write(path:string,bytes:Uint8Array,options?:{ifAbsent?:boolean}){if(options?.ifAbsent&&files.has(path))return false;files.set(path,bytes);return true;},async names(directory:string){return[...files.keys()].filter(path=>path.startsWith(directory+"/")&&!path.slice(directory.length+1).includes("/")).map(path=>path.slice(directory.length+1));},async list(directory:string){return[...files.keys()].filter(path=>path.startsWith(directory+"/")).map(path=>({name:path.slice(directory.length+1),modifiedMs:0}));},async remove(path:string){files.delete(path);}};
 return fs as any;
};

test("the environment pinned from a manifest equals the CPython oracle (owner table of untagged projects, digest of the parts) and a manifest whose parts do not digest to its environment pins nothing",async()=>{
 let pinned=0;
 for(const w of await worlds(2711,40)){
  expect(ownerTableOfManifestV1(w.manifest).sort((a,b)=>JSON.stringify(a)<JSON.stringify(b)?-1:1)).toEqual(w.expected.table);
  const pin=pinOfManifestV1(w.manifest);expect(pin?.environment).toBe(w.expected.digest);
  expect(pin?.index.tableDigest).toBe(indexEnvironmentV1(environmentPartsV1({...w.manifest.envParts,owners:w.expected.table})).tableDigest);pinned++;
  expect(pinOfManifestV1(w.tampered)).toBeUndefined();
 }
 expect(pinned).toBe(40);expect(pinOfManifestV1({owners:{},env:"x"})).toBeUndefined();
});

const world=async()=>{
 const[w]=await worlds(77,1),names=Object.keys(w.manifest.owners).filter(name=>w.manifest.owners[name].kind==="project"&&!w.manifest.owners[name].tag);
 return{w,names,pin:pinOfManifestV1(w.manifest)!};
};
const harness=async(options:{policy?:string;stale?:string;missing?:string;ownerChange?:boolean}={})=>{
 const{w,names,pin}=await world(),fs=memory(),records=createOwnerRecordStoreV1({fs,root:"/r"}),base={pointer:{generation:5,manifest:"m"},manifest:{...w.manifest,identity:"id"}};
 const target=names[0]!;
 for(const name of names){
  if(name===options.missing)continue;
  const row=base.manifest.owners[name],index=name===options.stale?indexEnvironmentV1({...environmentPartsV1({...w.manifest.envParts,owners:w.expected.table}),lock:"changed",taxonomy:"changed"}):pin.index;
  const fragment=name===target?"d".repeat(64):row.fragment;
  await records.put(makeOwnerRecordV1({row:{name,root:row.root,nativeRoot:row.nativeRoot},reads:undefined,inference:"1".repeat(64),fragment,implementation:"2".repeat(64),seq:0,at:1,by:"t"},index));
 }
 const calls={inner:0,fragments:[] as string[],said:[] as any[]};
 const engine={read:async()=>base,closureOf:async(_base:any,roots:string[])=>new Set(roots),readFragment:async(row:{fragment:string})=>{calls.fragments.push(row.fragment);return{root:"changed/root",kind:"project",targets:{b:{}}};},refreshClosure:async(_input?:unknown)=>{calls.inner++;return{served:"current"};},refresh:async(_input?:unknown)=>{calls.inner++;return{served:"current"};}};
 const view=withOwnerViewV1(engine,{records,parts:createPartRecordStoreV1({fs,root:"/parts"}),implementation:"2".repeat(64),say:(key,fields)=>calls.said.push({key,...fields}),fragmentSize:()=>321});
 return{view,calls,names,target,base};
};

test("a current closure whose owners all hold a record is answered from the records: changed rows come from the newer fragment, the others stay the base rows, the engine is not asked",async()=>{
 const h=await harness(),result:any=await h.view.refreshClosure({roots:h.names,identity:"id",policy:"current"});
 expect(result.served).toBe("records");expect(h.calls.inner).toBe(0);expect(result.names).toEqual(new Set(h.names));
 const owners=result.current.manifest.owners;expect(owners[h.target]).toMatchObject({fragment:"d".repeat(64),root:"changed/root",bytes:321,edgesReads:expect.stringMatching(/^[0-9a-f]{64}$/u)});
 for(const name of h.names.slice(1))expect(owners[name]).toBe(h.base.manifest.owners[name]);
 expect(h.calls.fragments).toEqual(["d".repeat(64)]);expect(result.current.pointer.view).toMatch(/^[0-9a-f]{64}$/u);expect(result.current.pointer.generation).toBe(5);
 expect(h.calls.said[0]).toMatchObject({key:"usable",usable:h.names.length,total:h.names.length,percent:100});
 expect(renderViewCoverageV1(h.calls.said[0],"en")).toContain("owners usable");expect(renderViewCoverageV1(h.calls.said[0],"de")).toContain("Ownern nutzbar");
 expect(composeViewManifestV1({base:h.base,view:{generation:"g"} as any,rows:new Map()}).manifest.owners).toEqual(h.base.manifest.owners);
 expect(viewRowV1({fragment:{root:"a",kind:"project",targets:{},config:"c",nativeRoot:"n"},record:{fragment:"f",readsDigest:"r"} as any,bytes:1})).toEqual({root:"a",kind:"project",fragment:"f",bytes:1,targets:{},edgesReads:"r",config:"c",nativeRoot:"n"});
});

test("the engine answers when a closure owner has no record, its record no longer holds under the pinned environment, the policy is not current, the identity differs or a signal aborted",async()=>{
 for(const options of[{missing:"last"},{stale:"last"}]){
  const probe=await harness(),name=probe.names[probe.names.length-1]!,h=await harness({...options,[Object.keys(options)[0]!]:name} as any);
  expect((await h.view.refreshClosure({roots:h.names,identity:"id",policy:"current"}) as any).served).toBe("current");expect(h.calls.inner).toBe(1);
 }
 const h=await harness();
 for(const request of[{identity:"id",policy:"fresh"},{identity:"other",policy:"current"}]){await h.view.refreshClosure({roots:h.names,...request});}
 expect(h.calls.inner).toBe(2);
 const control=new AbortController();control.abort();
 await expect(createOwnerRecordStoreV1({fs:memory(),root:"/r"}).heads(["a"],{signal:control.signal})).rejects.toBeDefined();
});

test("a whole current read is answered from the records when every untagged owner holds one",async()=>{
 const h=await harness(),result:any=await h.view.refresh({identity:"id",policy:"current"});
 expect(result.served).toBe("records");expect(result.current.manifest.owners[h.target].fragment).toBe("d".repeat(64));expect(h.calls.inner).toBe(0);
});

const fleetWorld=async(producerIndex:"same"|"other")=>{
 const{w,names,pin}=await world(),base={pointer:{generation:5,manifest:"m"},manifest:{...w.manifest,identity:"id"}},blobs=new Map<string,Uint8Array>(),heads=new Map<string,Uint8Array>(),sha=(bytes:Uint8Array|string)=>createHash("sha256").update(bytes).digest("hex");
 const port={
  async missing(digests:any[]){return digests.filter(digest=>!blobs.has(digest.hash));},
  async put(digest:any,bytes:Uint8Array){blobs.set(digest.hash,bytes);},
  async get(digest:any){return blobs.get(digest.hash);},
  async putHead(key:string,note:Uint8Array){heads.set(key,note);},
  async getHead(key:string){return heads.get(key);},
 },installed:string[]=[],documents={
  async neutral(input:{name:string}){const bytes=Buffer.from("fragment "+input.name);return{hash:sha(bytes),bytes};},
  async install(input:{bytes:Uint8Array}){const name=sha(input.bytes);installed.push(name);return name;},
 };
 const producer=createOwnerRecordStoreV1({fs:memory(),root:"/r"}),index=producerIndex==="same"?pin.index:indexEnvironmentV1({...environmentPartsV1({...w.manifest.envParts,owners:w.expected.table}),lock:"changed",taxonomy:"changed"});
 for(const name of names){const row=base.manifest.owners[name];await producer.put(makeOwnerRecordV1({row:{name,root:row.root,nativeRoot:row.nativeRoot},reads:undefined,inference:"1".repeat(64),fragment:row.fragment,implementation:"2".repeat(64),seq:0,at:1,by:"t"},index));}
 const exchange=createFleetExchangeV1({port:port as any,documents:documents as any,platform:"p"});
 await exchange.publishOwners({identity:"id",names,records:producer});
 const fs=memory(),records=createOwnerRecordStoreV1({fs,root:"/r"}),calls={inner:0,said:[] as any[]};
 const engine={read:async()=>base,closureOf:async(_base:any,roots:string[])=>new Set(roots),readFragment:async()=>({root:"changed/root",kind:"project",targets:{}}),refreshClosure:async(_input?:unknown)=>{calls.inner++;return{served:"current"};},refresh:async(_input?:unknown)=>{calls.inner++;return{served:"current"};}};
 const view=withOwnerViewV1(engine,{records,parts:createPartRecordStoreV1({fs,root:"/parts"}),implementation:"2".repeat(64),fleet:exchange,say:(key,fields)=>calls.said.push({key,...fields})});
 return{view,calls,names,records,installed};
};

test("owners this machine has no record for are fetched from the fleet and the closure is answered from the records without asking the engine; records made for another environment are judged stale and the engine answers",async()=>{
 const h=await fleetWorld("same"),result:any=await h.view.refreshClosure({roots:h.names,identity:"id",policy:"current"});
 expect(result.served).toBe("records");expect(h.calls.inner).toBe(0);expect(result.fleet).toEqual({owners:h.names.length,parts:0});expect(h.installed).toHaveLength(h.names.length);
 expect((await h.records.heads(h.names)).heads.size).toBe(h.names.length);
 const again:any=await h.view.refreshClosure({roots:h.names,identity:"id",policy:"current"});expect(again.fleet.owners).toBe(0);expect(h.installed).toHaveLength(h.names.length);
 const other=await fleetWorld("other"),answered:any=await other.view.refreshClosure({roots:other.names,identity:"id",policy:"current"});
 expect(answered.served).toBe("current");expect(other.calls.inner).toBe(1);expect((await other.records.heads(other.names)).heads.size).toBe(0);expect(other.installed).toHaveLength(0);
});
