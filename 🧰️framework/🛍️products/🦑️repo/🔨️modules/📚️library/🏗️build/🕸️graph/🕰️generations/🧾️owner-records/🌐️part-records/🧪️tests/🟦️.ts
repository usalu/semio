import {afterAll,expect,test} from "bun:test";
import {copyFileSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {createHash} from "node:crypto";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {canonicalJsonV1} from "../../../🧮️fact-codec/🟨️.mjs";
import {ownerFactDigestsV1} from "../../📌️env-pins/🟨️.mjs";
import {PART_RECORD_POLICY_V1 as P,assemblePartV1,createPartRecordStoreV1,makePartRecordV1,mergePartV1,partsOfEnvironmentV1,partsOfManifestV1,planPartV1,publishPartsOfManifestV1,retainedPartsV1,readPartRecordV1,renderPartRecordMessageV1,sliceDigestV1} from "../🟨️.mjs";

const ORACLE=fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url)),scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const run=async(seed:number,count:number):Promise<any[]>=>{
 const directory=mkdtempSync(join(tmpdir(),"part-records-oracle-"));scratch.push(directory);const script=join(directory,"o.py"),file=join(directory,"w.json");copyFileSync(ORACLE,script);
 const child=Bun.spawn(["python3","-I",script,file,String(seed),String(count)],{stdout:"pipe",stderr:"pipe"});expect(await child.exited).toBe(0);return JSON.parse(readFileSync(file,"utf8")).worlds;
};
const sha=(text:string)=>createHash("sha256").update(text).digest("hex"),hex=(character:string)=>character.repeat(64);
const memory=()=>{
 const files=new Map<string,Uint8Array>();
 const fs={async read(path:string){return files.get(path);},async write(path:string,bytes:Uint8Array,options?:{ifAbsent?:boolean}){if(options?.ifAbsent&&files.has(path))return false;files.set(path,bytes);return true;},async names(directory:string){return[...new Set([...files.keys()].filter(path=>path.startsWith(directory+"/")).map(path=>path.slice(directory.length+1).split("/")[0]!))];},async list(){return[];},async remove(path:string){files.delete(path);}};
 return{files,fs:fs as any};
};

test("a part assembled step by step equals the plain whole merge of the CPython oracle on random edit sequences and derives exactly the contributors that moved",async()=>{
 let derivedTotal=0,keptTotal=0,steps=0;
 for(const w of await run(4242,40)){
  const port=memory(),store=createPartRecordStoreV1({fs:port.fs,root:"/parts"});let env=0;
  for(const step of w.steps){
   const asked:string[][]=[],contributions=new Map<string,string>(Object.entries(step.digests));
   const out=await assemblePartV1({part:w.part,env:hex(String(env++%10)),store,contributions,by:"t",derive:async(names:string[])=>{asked.push(names);return new Map(names.map(name=>[name,step.slices[name]]));},persist:async(value:any)=>sha(canonicalJsonV1(value))});
   expect(out.record.value).toBe(step.value);expect(out.derived).toEqual(step.derive);expect(out.dropped).toEqual(step.drop);expect(out.kept).toBe(contributions.size-step.derive.length);
   expect(asked.flat()).toEqual(step.derive);
   if(w.part==="facts"){const merged=mergePartV1("facts",step.slices);expect(ownerFactDigestsV1(merged,Object.keys(step.slices))).toEqual(step.ownerDigests);}
   derivedTotal+=out.derived.length;keptTotal+=out.kept;steps++;
  }
 }
 expect(steps).toBeGreaterThan(300);expect(keptTotal).toBeGreaterThan(derivedTotal/4);
});

test("an unchanged world derives nothing and writes no second record, a lost slice is derived again and the value stays the same",async()=>{
 const[w]=await run(7,1),step=w.steps[0],port=memory(),store=createPartRecordStoreV1({fs:port.fs,root:"/parts"}),env=hex("1"),contributions=new Map<string,string>(Object.entries(step.digests));
 const make=(counter:{n:number})=>({part:w.part,env,store,contributions,by:"t",derive:async(names:string[])=>{counter.n+=names.length;return new Map(names.map(name=>[name,step.slices[name]]));},persist:async(value:any)=>sha(canonicalJsonV1(value))});
 const first={n:0},second={n:0},third={n:0};
 const one=await assemblePartV1(make(first));expect(first.n).toBe(contributions.size);
 const two=await assemblePartV1(make(second));expect(second.n).toBe(0);expect(two.record.id).toBe(one.record.id);expect(two.record.seq).toBe(0);expect(port.files.size).toBeGreaterThan(1);
 for(const path of[...port.files.keys()])if(path.includes("/slices/")){port.files.delete(path);break;}
 const three=await assemblePartV1(make(third));expect(third.n).toBe(1);expect(three.record.value).toBe(one.record.value);
 await expect(assemblePartV1({...make({n:0}),contributions:new Map([["x",hex("9")]]),derive:async()=>new Map([["x",{}]])})).rejects.toThrow("digest");
 await expect(assemblePartV1({...make({n:0}),contributions:new Map([["y",hex("9")]]),derive:async()=>new Map()})).rejects.toThrow("required");
});

test("records are immutable, the newest of an environment is picked by sequence, damaged files and records of other parts are skipped, slices must hash to their name and the sweep keeps what is named",async()=>{
 const port=memory(),store=createPartRecordStoreV1({fs:port.fs,root:"/parts"}),a=hex("a"),b=hex("b");
 const make=(env:string,seq:number,value:string,part:any="global")=>makePartRecordV1({part,env,inputs:{x:hex("1")},value,seq,at:1,by:"t"});
 expect(await store.newest("global",a)).toBeUndefined();expect(await store.nextSeq("global")).toBe(0);
 const first=make(a,0,"v1");expect(await store.put(first)).toBe(true);expect(await store.put(first)).toBe(false);
 await store.put(make(b,1,"v2"));await store.put(make(a,2,"v3"));await store.put(make(a,3,"v4","facts"));
 expect((await store.newest("global",a))!.value).toBe("v3");expect((await store.newest("global",b))!.value).toBe("v2");expect((await store.latest("global"))!.value).toBe("v3");expect(await store.nextSeq("global")).toBe(3);
 const names=[...port.files.keys()].filter(path=>path.startsWith("/parts/global/")).sort();port.files.set(names[2]!,new TextEncoder().encode("{}"));
 expect((await store.newest("global",a))!.value).toBe("v1");
 expect(()=>readPartRecordV1(new Uint8Array(P.maximumRecordBytes+1))).toThrow();expect(()=>readPartRecordV1(new TextEncoder().encode(JSON.stringify({...first,value:"other"})))).toThrow("digest");expect(()=>readPartRecordV1(new TextEncoder().encode(JSON.stringify({...first,part:"owners"})))).toThrow();
 const digest=await store.putSlice({a:1}),other=await store.putSlice({b:2});expect(await store.slice(digest)).toEqual({a:1});
 port.files.set(`/parts/slices/${digest.slice(0,2)}/${digest}.json`,new TextEncoder().encode('{"a":2}'));expect(await store.slice(digest)).toBeUndefined();
 expect((await store.sweepSlices({keep:new Set([other])})).removed).toBe(1);expect(await store.slice(other)).toEqual({b:2});
});

test("the plan separates moved, kept and dropped contributors in code point order and the sealed manifest is only the cache of the parts of its own environment",async()=>{
 expect(planPartV1({previous:{inputs:{b:hex("1"),a:hex("2"),z:hex("3")}},contributions:{c:hex("4"),a:hex("2"),b:hex("5")}})).toEqual({derive:["b","c"],keep:["a"],drop:["z"]});
 expect(planPartV1({contributions:{y:hex("1"),x:hex("1")}})).toEqual({derive:["x","y"],keep:[],drop:[]});
 const port=memory(),store=createPartRecordStoreV1({fs:port.fs,root:"/parts"}),env=hex("e"),manifest={env,global:"g0",factIndex:"f0",frontier:"r0",membership:"m0"};
 expect(partsOfManifestV1(manifest)).toEqual({global:"g0",facts:"f0",frontier:"r0",membership:"m0"});
 expect(await partsOfEnvironmentV1({store,env,manifest})).toMatchObject({complete:true,sealed:true,global:"g0",facts:"f0",frontier:"r0"});
 const moved=hex("d");let seq=0;
 expect(await partsOfEnvironmentV1({store,env:moved,manifest})).toMatchObject({complete:false,sealed:false,missing:["frontier","facts","global"]});
 await store.put(makePartRecordV1({part:"global",env:moved,inputs:{},value:"g1",seq:seq++,at:1,by:"t"}));await store.put(makePartRecordV1({part:"facts",env:moved,inputs:{},value:"f1",seq:seq++,at:1,by:"t"}));
 expect((await partsOfEnvironmentV1({store,env:moved,manifest})).missing).toEqual(["frontier"]);
 expect(await partsOfEnvironmentV1({store,env:moved,manifest:{...manifest,frontier:null}})).toMatchObject({complete:true,global:"g1",facts:"f1",frontier:null});
 await store.put(makePartRecordV1({part:"frontier",env:moved,inputs:{},value:"r1",membership:"m1",seq:seq++,at:1,by:"t"}));
 expect(await partsOfEnvironmentV1({store,env:moved,manifest})).toMatchObject({complete:true,sealed:false,global:"g1",facts:"f1",frontier:"r1",membership:"m1"});
 expect(sliceDigestV1({b:1,a:2})).toBe(sha('{"a":2,"b":1}'));
 expect(renderPartRecordMessageV1("assembled",{part:"facts",environment:"abc",derived:1,total:3,kept:2},"en")).toContain("1 of 3");expect(renderPartRecordMessageV1("assembled",{part:"facts",environment:"abc",derived:1,total:3,kept:2},"de")).toContain("1 von 3");expect(()=>renderPartRecordMessageV1("assembled",{},"fr" as any)).toThrow();
});

test("the parts of an engine manifest are published once per environment, a changed part writes only itself and the retirement keeps what the newest records name",async()=>{
 const port=memory(),store=createPartRecordStoreV1({fs:port.fs,root:"/parts"}),manifest={env:hex("e"),global:hex("1"),factIndex:hex("2"),frontier:hex("3"),membership:"m1"},facts={a:hex("1"),b:hex("2")};
 expect(await publishPartsOfManifestV1({store,manifest,facts,by:"t"})).toEqual(["global","facts","frontier"]);
 expect(await publishPartsOfManifestV1({store,manifest,facts,by:"t"})).toEqual([]);
 expect(await publishPartsOfManifestV1({store,manifest:{...manifest,factIndex:hex("4")},facts:{...facts,b:hex("3")},by:"t"})).toEqual(["facts"]);
 expect(await partsOfEnvironmentV1({store,env:hex("e"),manifest:{env:hex("d")}})).toMatchObject({complete:true,global:hex("1"),facts:hex("4"),frontier:hex("3"),membership:"m1"});
 expect((await store.newest("facts",hex("e")))!.inputs).toEqual({a:hex("1"),b:hex("3")});
 expect(await retainedPartsV1(store)).toEqual({fragments:[hex("1")],indexes:[hex("4")],frontiers:[hex("3")]});
 expect(await publishPartsOfManifestV1({store,manifest:{...manifest,env:hex("f"),frontier:null},by:"t"})).toEqual(["global","facts"]);
 expect(await retainedPartsV1(createPartRecordStoreV1({fs:memory().fs,root:"/none"}))).toEqual({fragments:[],indexes:[],frontiers:[]});
});
