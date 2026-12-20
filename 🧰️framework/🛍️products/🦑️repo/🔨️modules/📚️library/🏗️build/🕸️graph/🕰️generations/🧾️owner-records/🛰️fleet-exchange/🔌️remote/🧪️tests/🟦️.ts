import {expect,test} from "bun:test";
import selection from "./🔣️.json" with {type:"json"};
import {createHash} from "node:crypto";
import {join} from "node:path";
import {brotliCompressSync,brotliDecompressSync} from "node:zlib";
import {environmentPartsV1} from "../../../../🌍️environment/🟨️.mjs";
import {indexEnvironmentV1} from "../../../../🧩️environment-components/🟨️.mjs";
import {createOwnerRecordStoreV1,makeOwnerRecordV1,ownerRecordHoldsV1} from "../../../🟨️.mjs";
import {FLEET_POLICY_V1 as P,createFleetExchangeV1} from "../../🟨️.mjs";
import {fleetPortOfContentV1,generationDocumentsV1,remoteOwnerExchangeV1} from "../🟦️.ts";

const sha=(bytes:Uint8Array|string)=>createHash("sha256").update(bytes).digest("hex"),at=(root:string,name:string)=>join(root,P.ownerDirectory,name+P.ownerExtension);
const content=()=>{
 const blobs=new Map<string,Uint8Array>(),results=new Map<string,Uint8Array>();
 return{blobs,results,value:{
  async has(_i:string,hash:string){return blobs.has(hash);},
  async missing(_i:string,digests:any[]){return digests.filter(digest=>!blobs.has(digest.hash));},
  async read(_i:string,digest:any){return blobs.get(digest.hash);},
  async stream(){return undefined;},
  async write(_i:string,digest:any,source:Uint8Array){if(sha(source)!==digest.hash)throw Error("digest");blobs.set(digest.hash,source);},
  async readActionResult(_i:string,hash:string){return results.get(hash);},
  async writeActionResult(_i:string,hash:string,bytes:Uint8Array){results.set(hash,bytes);},
 } as any};
};
const generation=()=>{
 const files=new Map<string,Uint8Array>();
 return{files,fs:{async read(path:string){return files.get(path);},async write(path:string,bytes:Uint8Array,options?:{ifAbsent?:boolean}){if(options?.ifAbsent&&files.has(path))return false;files.set(path,bytes);return true;},async names(directory:string){return[...files.keys()].filter(path=>path.startsWith(directory+"/")&&!path.slice(directory.length+1).includes("/")).map(path=>path.slice(directory.length+1));},async list(){return[];},async remove(path:string){files.delete(path);}} as any};
};

test("the fleet port keeps blobs by content and a head as the action result whose stdout is the note and whose outputs are the blobs it names; an absent head is undefined",async()=>{
 const store=content(),port=fleetPortOfContentV1(store.value,"fleet"),bytes=Buffer.from("blob");
 const digest={hash:sha(bytes),size:bytes.length};
 expect(await port.missing([digest])).toEqual([digest]);await port.put(digest,bytes);expect(await port.missing([digest])).toEqual([]);expect(Buffer.from((await port.get(digest))!).toString()).toBe("blob");
 expect(await port.getHead("k".repeat(64))).toBeUndefined();
 await port.putHead("k".repeat(64),Buffer.from("{\"note\":1}"),[digest,digest]);expect(Buffer.from((await port.getHead("k".repeat(64)))!).toString()).toBe("{\"note\":1}");
});

test("owner records planned under one checkout root are fetched under another through the production port and documents: the fragment is brotli JSON whose root is rewritten and renamed after its own bytes",async()=>{
 const store=content(),port=fleetPortOfContentV1(store.value,"fleet"),index=indexEnvironmentV1(environmentPartsV1({owners:[["a","a",null]],packages:[],modules:[],workspaces:[],lock:null,taxonomy:"t"}) as any),implementation="3".repeat(64);
 const a={root:"/work/a",gen:generation()},b={root:"/other/b",gen:generation()},fragmentText=(root:string)=>JSON.stringify({root:"a",file:root+"/a/src/lib.rs"});
 const aStore=createOwnerRecordStoreV1({fs:a.gen.fs,root:"/a/r"}),bStore=createOwnerRecordStoreV1({fs:b.gen.fs,root:"/b/r"});
 const stored=brotliCompressSync(Buffer.from(fragmentText(a.root))),name=sha(stored);a.gen.files.set(at("/a/g",name),stored);
 await aStore.put(makeOwnerRecordV1({row:{name:"a",root:"a"},reads:undefined,inference:name,fragment:name,implementation,seq:0,at:1,by:"t"},index));
 const exchange=(m:typeof a)=>createFleetExchangeV1({port,documents:generationDocumentsV1({root:"/"+(m===a?"a":"b")+"/g",workspace:m.root,fs:m.gen.fs}),platform:"p"});
 expect(await exchange(a).publishOwners({identity:"id",names:["a"],records:aStore})).toMatchObject({records:1,sent:2});
 const neutral=[...store.blobs.values()].map(bytes=>{try{return Buffer.from(brotliDecompressSync(bytes)).toString();}catch{return undefined;}}).find(text=>text?.includes("⟦semio-root⟧"));
 expect(neutral).toBe(JSON.stringify({root:"a",file:"⟦semio-root⟧/a/src/lib.rs"}));
 expect(await exchange(b).fetchOwners({identity:"id",names:["a"],holds:record=>ownerRecordHoldsV1(record,index,implementation),records:bStore})).toMatchObject({fetched:1});
 const record=(await bStore.heads(["a"])).heads.get("a")![0]!,installed=b.gen.files.get(at("/b/g",record.fragment))!;
 expect(Buffer.from(brotliDecompressSync(installed)).toString()).toBe(fragmentText(b.root));expect(sha(installed)).toBe(record.fragment);
 expect(await exchange(b).publishOwners({identity:"id",names:["a"],records:bStore})).toMatchObject({records:0,unchanged:1});
 expect(await generationDocumentsV1({root:"/a/g",workspace:a.root,fs:a.gen.fs}).neutral({directory:P.ownerDirectory,extension:P.ownerExtension,name:"0".repeat(64)})).toBeUndefined();
 a.gen.files.set(at("/a/g",name),Buffer.from("damaged"));
 expect(await generationDocumentsV1({root:"/a/g",workspace:a.root,fs:a.gen.fs}).neutral({directory:P.ownerDirectory,extension:P.ownerExtension,name})).toBeUndefined();
});

for(const row of selection){
 test(`owner exchange selection: ${row.name}`,()=>{
  const exchange=remoteOwnerExchangeV1({environment:row.environment,workspace:"/w",root:"/w/g",fs:generation().fs});
  expect(exchange!==undefined).toBe(row.exchange);
 });
}
