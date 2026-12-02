import {afterAll,expect,test} from "bun:test";
import {copyFileSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {environmentDigestV1,environmentPartsV1} from "../../../🌍️environment/🟨️.mjs";
import {createOwnerRecordStoreV1,makeOwnerRecordV1} from "../../🟨️.mjs";
import {createPartRecordStoreV1,makePartRecordV1} from "../../🌐️part-records/🟨️.mjs";
import {ownerTableOfManifestV1,withOwnerViewV1} from "../../🪞️reader/🟨️.mjs";
import {pinOfManifestV1} from "../../🪞️reader/🟨️.mjs";
import {ENV_PIN_POLICY_V1 as P,createEnvPinStoreV1,ownerFactDigestsV1,readEnvPinV1} from "../🟨️.mjs";

const FACTS=fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url)),READER=fileURLToPath(new URL("../../🪞️reader/🧪️tests/🐍️oracle/🐍️.py",import.meta.url)),scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const run=async(source:string,seed:number,count:number):Promise<any[]>=>{
 const directory=mkdtempSync(join(tmpdir(),"env-pins-oracle-"));scratch.push(directory);const script=join(directory,"o.py"),file=join(directory,"w.json");copyFileSync(source,script);
 const child=Bun.spawn(["python3","-I",script,file,String(seed),String(count)],{stdout:"pipe",stderr:"pipe"});expect(await child.exited).toBe(0);return JSON.parse(readFileSync(file,"utf8")).worlds;
};
const memory=()=>{
 const files=new Map<string,Uint8Array>();
 const fs={async read(path:string){return files.get(path);},async write(path:string,bytes:Uint8Array,options?:{ifAbsent?:boolean}){if(options?.ifAbsent&&files.has(path))return false;files.set(path,bytes);return true;},async names(directory:string){return[...files.keys()].filter(path=>path.startsWith(directory+"/")&&!path.slice(directory.length+1).includes("/")).map(path=>path.slice(directory.length+1));},async list(){return[];},async remove(path:string){files.delete(path);}};
 return{files,fs:fs as any};
};
const moved=(manifest:any,taxonomy:string)=>{const parts=environmentPartsV1({...manifest.envParts,taxonomy,owners:ownerTableOfManifestV1(manifest)});return{...manifest,envParts:{...manifest.envParts,taxonomy},env:environmentDigestV1(parts)};};
const hex=(character:string)=>character.repeat(64);

test("the facts digest of each owner equals the CPython oracle on random fact indexes, owners outside the index are not observed",async()=>{
 let seen=0;
 for(const w of await run(FACTS,5151,60)){
  const out=ownerFactDigestsV1(w.index,w.names);expect(out).toEqual(w.expected);expect(out["not-in-index"]).toBeUndefined();seen+=Object.keys(out).length;
 }
 expect(seen).toBeGreaterThan(100);
});

test("a pin names the overlay manifest its read stored: the same head writes nothing, another head is a new pin, a pin without head says null and a head that is no digest is refused",async()=>{
 const[w]=await run(READER,77,1),port=memory(),store=createEnvPinStoreV1({fs:port.fs,root:"/p"}),identity=hex("1");
 const bare=(await store.put({manifest:w.manifest,identity,base:5,by:"t"}))!;expect(bare.head).toBeNull();
 const headed=(await store.put({manifest:w.manifest,identity,base:5,head:hex("a"),by:"t"}))!;expect(headed.seq).toBe(1);expect(headed.head).toBe(hex("a"));
 expect((await store.put({manifest:w.manifest,identity,base:5,head:hex("a"),by:"t"}))!.seq).toBe(1);expect(port.files.size).toBe(2);
 expect((await store.put({manifest:w.manifest,identity,base:5,head:hex("b"),by:"t"}))!.seq).toBe(2);expect((await store.newest())!.head).toBe(hex("b"));
 expect((await store.put({manifest:w.manifest,identity,base:5,by:"t"}))!.head).toBe(hex("b"));expect(port.files.size).toBe(3);expect((await store.put({manifest:w.manifest,identity,base:6,by:"t"}))!.head).toBeNull();
 expect(()=>readEnvPinV1(new TextEncoder().encode(JSON.stringify({...headed,head:"zz"})))).toThrow();expect(()=>readEnvPinV1(new TextEncoder().encode(JSON.stringify({...headed,head:undefined})))).toThrow();
});

test("a published pin carries the facts of the pin before it across environments, an unchanged read writes nothing, damaged files are skipped and a tampered manifest pins nothing",async()=>{
 const[w]=await run(READER,77,1),port=memory(),clock={now:1},store=createEnvPinStoreV1({fs:port.fs,root:"/p",now:()=>clock.now}),identity=hex("1");
 expect(await store.newest()).toBeUndefined();expect(await store.pin()).toBeUndefined();
 const first=(await store.put({manifest:w.manifest,identity,base:5,facts:{a:hex("a"),b:hex("b")},by:"t"}))!;
 expect(first.seq).toBe(0);expect(first.env).toBe(w.manifest.env);expect(first.facts).toEqual({a:hex("a"),b:hex("b")});
 expect((await store.put({manifest:w.manifest,identity,base:5,facts:{a:hex("a")},by:"t"}))!.seq).toBe(0);expect(port.files.size).toBe(1);
 const second=(await store.put({manifest:moved(w.manifest,"other"),identity,base:5,facts:{b:hex("c"),c:hex("d")},by:"t"}))!;
 expect(second.seq).toBe(1);expect(second.env).not.toBe(first.env);expect(second.facts).toEqual({a:hex("a"),b:hex("c"),c:hex("d")});
 const other=(await store.put({manifest:w.manifest,identity:hex("2"),base:6,facts:{z:hex("e")},by:"t"}))!;expect(other.facts).toEqual({z:hex("e")});
 const pin=(await store.pin())!;expect(pin.identity).toBe(hex("2"));expect(pin.base).toBe(6);expect(pin.facts("z")).toBe(hex("e"));expect(pin.facts("a")).toBeUndefined();
 const names=[...port.files.keys()].sort();port.files.set(names[2]!,new TextEncoder().encode("{}"));expect((await store.newest())!.seq).toBe(1);
 expect(await store.put({manifest:w.tampered,identity,base:5,by:"t"})).toBeUndefined();expect(await store.put({manifest:{owners:{},env:"x"},identity,base:5,by:"t"})).toBeUndefined();
 expect(()=>readEnvPinV1(new Uint8Array(P.maximumBytes+1))).toThrow();expect(()=>readEnvPinV1(new TextEncoder().encode(JSON.stringify({...first,facts:{a:"zz"}})))).toThrow();expect(()=>readEnvPinV1(new TextEncoder().encode(JSON.stringify({...first,env:hex("0")})))).toThrow();
});

const reading=async(options:{pin?:"moved"|"older"|"facts"|"same-facts"|"none";under?:"moved";parts?:boolean}={})=>{
 const[w]=await run(READER,77,1),names=Object.keys(w.manifest.owners).filter((name:string)=>w.manifest.owners[name].kind==="project"&&!w.manifest.owners[name].tag),sealed=pinOfManifestV1(w.manifest)!;
 const port=memory(),movedManifest=moved(w.manifest,"other"),recordsIndex=options.under==="moved"?pinOfManifestV1(movedManifest)!:sealed,parts=createPartRecordStoreV1({fs:port.fs,root:"/parts"}),records=createOwnerRecordStoreV1({fs:port.fs,root:"/r"}),pins=createEnvPinStoreV1({fs:port.fs,root:"/p"}),base={pointer:{generation:5,manifest:"m"},manifest:{...w.manifest,identity:hex("1"),generation:5,global:"g-base",factIndex:"f-base",frontier:"r-base",membership:"m-base"}},inputs=(name:string)=>hex(String(name.length%10));
 for(const name of names){const row=base.manifest.owners[name];await records.put(makeOwnerRecordV1({row:{name,root:row.root,nativeRoot:row.nativeRoot},reads:undefined,inference:hex("1"),inputs:inputs(name),fragment:row.fragment,implementation:hex("2"),seq:0,at:1,by:"t"},recordsIndex.index));}
 const facts=Object.fromEntries(names.map((name:string)=>[name,inputs(name)]));
 if(options.pin==="moved")await pins.put({manifest:moved(w.manifest,"other"),identity:hex("1"),base:5,facts,by:"t"});
 if(options.pin==="older")await pins.put({manifest:moved(w.manifest,"other"),identity:hex("1"),base:4,facts,by:"t"});
 if(options.pin==="same-facts")await pins.put({manifest:w.manifest,identity:hex("1"),base:5,facts,by:"t"});
 if(options.pin==="facts")await pins.put({manifest:w.manifest,identity:hex("1"),base:5,facts:{...facts,[names[0]!]:hex("f")},by:"t"});
 const calls={inner:0},engine={read:async()=>base,closureOf:async(_base:any,roots:string[])=>new Set(roots),readFragment:async()=>undefined,refreshClosure:async()=>{calls.inner++;return{served:"current"};},refresh:async()=>{calls.inner++;return{served:"current"};}};
 if(options.parts)for(const[part,value]of[["global","g-moved"],["facts","f-moved"],["frontier","r-moved"]]as const)await parts.put(makePartRecordV1({part,env:movedManifest.env,inputs:{},value,membership:part==="frontier"?"m-moved":null,seq:0,at:1,by:"t"}));
 return{view:withOwnerViewV1(engine,{records,pins,parts,implementation:hex("2")}),calls,names,base};
};
const ask=(h:any,roots=h.names)=>h.view.refreshClosure({roots,identity:hex("1"),policy:"current"});

test("law: a record derived under an older environment is never served once a newer published pin moved a component of its closure, while a pin older than the sealed generation is ignored",async()=>{
 const sealed=await reading({pin:"none"});expect((await ask(sealed)).served).toBe("records");expect(sealed.calls.inner).toBe(0);
 const newer=await reading({pin:"moved"});expect((await ask(newer)).served).toBe("current");expect(newer.calls.inner).toBe(1);
 const older=await reading({pin:"older"});expect((await ask(older)).served).toBe("records");expect(older.calls.inner).toBe(0);
 const same=await reading({pin:"same-facts"});expect((await ask(same)).served).toBe("records");expect(same.calls.inner).toBe(0);
});

test("law: under a newer pin the global parts of the answer are the part records of that environment, never the sealed manifest's, and the engine answers while one of them is missing",async()=>{
 const missing=await reading({pin:"moved",under:"moved"});expect((await ask(missing)).served).toBe("current");expect(missing.calls.inner).toBe(1);
 const held=await reading({pin:"moved",under:"moved",parts:true}),answer:any=await ask(held);
 expect(answer.served).toBe("records");expect(held.calls.inner).toBe(0);
 expect(answer.current.manifest).toMatchObject({global:"g-moved",factIndex:"f-moved",frontier:"r-moved",membership:"m-moved"});
 expect(answer.current.manifest.global).not.toBe(held.base.manifest.global);
 const sealed=await reading({pin:"none",parts:true}),same:any=await ask(sealed);expect(same.current.manifest.global).toBe(sealed.base.manifest.global);expect(same.current.manifest.factIndex).toBe(sealed.base.manifest.factIndex);
});

test("law: under a pin with facts a record is served only for owners the pin observed with the facts of the record, the engine answers a closure that holds an owner whose facts moved",async()=>{
 const h=await reading({pin:"facts"}),moved=h.names[0]!,rest=h.names.slice(1);
 expect((await ask(h)).served).toBe("current");expect(h.calls.inner).toBe(1);
 if(rest.length){expect((await ask(h,rest)).served).toBe("records");expect(h.calls.inner).toBe(1);}
 expect((await ask(h,[moved])).served).toBe("current");expect(h.calls.inner).toBe(2);
});
