import {expect,test} from "bun:test";
import {environmentDigestV1,environmentPartsV1} from "../../../🌍️environment/🟨️.mjs";
import {createOwnerRecordStoreV1} from "../../🟨️.mjs";
import {createWaveRecordPublisherV1} from "../🟨️.mjs";

const memory=()=>{
 const files=new Map<string,Uint8Array>();
 return{fs:{async read(path:string){return files.get(path);},async write(path:string,bytes:Uint8Array,options?:{ifAbsent?:boolean}){if(options?.ifAbsent&&files.has(path))return false;files.set(path,bytes);return true;},async names(directory:string){return[...files.keys()].filter(path=>path.startsWith(directory+"/")&&!path.slice(directory.length+1).includes("/")).map(path=>path.slice(directory.length+1));},async list(directory:string){return[...files.keys()].filter(path=>path.startsWith(directory+"/")).map(path=>({name:path.slice(directory.length+1),modifiedMs:0}));},async remove(path:string){files.delete(path);}} as any,files};
};
const row=(root:string,config:string,fragment:string,extra:object={})=>({root,kind:"project",fragment,bytes:1,targets:{},config,reads:{owners:[],paths:[],packages:[],modules:[],workspaces:[]},...extra});
const world=()=>{
 const owners={a:row("r/a","r/a/Cargo.toml","a".repeat(64)),b:row("r/b","r/b/project.json","b".repeat(64)),t:row("r/t","r/t/project.json","c".repeat(64),{tag:"test"}),c:{...row("r/c","r/c/project.json","d".repeat(64)),reads:undefined}};
 const table=Object.entries(owners).filter(([,value]:any)=>!value.tag).map(([name,value]:any)=>[name,value.root,null] as [string,string,string|null]),parts=environmentPartsV1({owners:table,packages:[],modules:[],workspaces:[],lock:null,taxonomy:null}),{owners:_t,...stored}=parts;
 return{owners,parts:stored,digest:environmentDigestV1(parts)};
};

test("a wave publishes the records of the returned untagged owners that recorded reads, one implementation id per row, and publishing the same wave again writes nothing",async()=>{
 const{fs}=memory(),records=createOwnerRecordStoreV1({fs,root:"/r"}),w=world(),said:any[]=[];
 const publish=createWaveRecordPublisherV1({records,implementationOf:(value:any)=>(value.config.endsWith("Cargo.toml")?"1":"2").repeat(64),now:()=>5,by:"t",say:(key,fields)=>said.push({key,...fields})});
 const first=await publish({owners:w.owners,names:new Set(["a","b","t","c"]),env:{digest:w.digest,parts:w.parts}});
 expect(first).toEqual({published:2,skipped:0});
 const{heads}=await records.heads(["a","b","t","c"]);expect([...heads.keys()].sort()).toEqual(["a","b"]);
 expect(heads.get("a")![0]!.implementation).toBe("1".repeat(64));expect(heads.get("b")![0]!.implementation).toBe("2".repeat(64));
 expect(await publish({owners:w.owners,names:new Set(["a","b"]),env:{digest:w.digest,parts:w.parts}})).toEqual({published:0,skipped:2});
 expect(said).toEqual([]);
});

test("a wave whose environment parts do not digest to its environment publishes nothing, and a failing store is told and never throws",async()=>{
 const{fs}=memory(),records=createOwnerRecordStoreV1({fs,root:"/r"}),w=world(),said:any[]=[];
 const publish=createWaveRecordPublisherV1({records,implementationOf:()=>"1".repeat(64),by:"t",say:(key,fields)=>said.push({key,...fields})});
 expect(await publish({owners:w.owners,names:new Set(["a"]),env:{digest:"0".repeat(64),parts:w.parts}})).toEqual({published:0,skipped:1,reason:"environment"});
 expect(await publish({owners:w.owners,names:new Set(["a"]),env:{digest:w.digest}})).toEqual({published:0,skipped:1,reason:"parts"});
 const broken=createWaveRecordPublisherV1({records:{heads:async()=>{throw new Error("disk full");}} as any,implementationOf:()=>"1".repeat(64),by:"t",say:(key,fields)=>said.push({key,...fields})});
 expect(await broken({owners:w.owners,names:new Set(["a"]),env:{digest:w.digest,parts:w.parts}})).toEqual({published:0,skipped:0,reason:"failed"});
 expect(said).toEqual([{key:"failed",name:"wave",reason:"disk full"}]);
 const control=new AbortController();control.abort();
 expect((await broken({owners:w.owners,names:new Set(["a"]),env:{digest:w.digest,parts:w.parts},signal:control.signal})).reason).toBe("cancelled");
});
