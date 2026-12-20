import {expect,test} from "bun:test";
import selection from "../../../../../../🕸️graph/🕰️generations/🧾️owner-records/🛰️fleet-exchange/🔌️remote/🧪️tests/🔣️.json" with {type:"json"};
import {createFleetExchangeV1} from "../../../../../../🕸️graph/🕰️generations/🧾️owner-records/🛰️fleet-exchange/🟨️.mjs";
import {workerFleetSliceV1} from "../🟦️.ts";

type Slice={graph:{root:string;file:string}};
const shared=()=>{
 const blobs=new Map<string,Uint8Array>(),heads=new Map<string,Uint8Array>();
 return{port:{
  async missing(digests:readonly {hash:string;size:number}[]){return digests.filter(digest=>!blobs.has(digest.hash));},
  async put(digest:{hash:string},bytes:Uint8Array){blobs.set(digest.hash,bytes);},
  async get(digest:{hash:string}){return blobs.get(digest.hash);},
  async putHead(key:string,note:Uint8Array){heads.set(key,note);},
  async getHead(key:string){return heads.get(key);},
 }};
};

test("a slice worker without a remote cache plans alone; with an exchange a second checkout root gets the plan graph of the first without calling its planner",async()=>{
 const trees=async()=>["f".repeat(64)],plan=(root:string,count:{calls:number})=>async():Promise<Slice>=>{count.calls++;return{graph:{root,file:root+"/a/lib.rs"}};};
 for(const row of selection){
  const count={calls:0};
  const fleet=workerFleetSliceV1({root:"/work/a",environment:row.environment,code:"c",trees,plan:plan("/work/a",count)});
  expect(fleet!==undefined,row.name).toBe(row.exchange);
  expect(count.calls,row.name).toBe(0);
 }
 const store=shared(),exchange=createFleetExchangeV1({port:store.port,documents:{neutral:async()=>undefined,install:async()=>undefined},platform:"p"}),first={calls:0},second={calls:0};
 const a=workerFleetSliceV1({root:"/work/a",environment:{},code:"c",trees,plan:plan("/work/a",first),exchange})!,b=workerFleetSliceV1({root:"/other/b",environment:{},code:"c",trees,plan:plan("/other/b",second),exchange})!;
 const request={arguments:["run","a:build"],tool:"nx",graphPolicy:"current"};
 await a(undefined,request);await a.idle();expect(first.calls).toBe(1);
 const taken=await b(undefined,request);
 expect(second.calls).toBe(0);expect(taken.graph).toEqual({root:"/other/b",file:"/other/b/a/lib.rs"});
});
