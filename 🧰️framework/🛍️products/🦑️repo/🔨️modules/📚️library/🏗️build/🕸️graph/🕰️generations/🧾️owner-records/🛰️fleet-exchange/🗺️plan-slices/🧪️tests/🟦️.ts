import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createFileLeasePortV1,createGenerationStoreV1,createNodeFilePortV1} from "../../../../🟨️.mjs";
import {IDENTITY,IMPLEMENTATION,createCompute,createHolds,createMembership,ringFiles,seed} from "../../../../🧪️tests/🏃️world/🟦️.ts";
import {rootRewriterV1} from "../../../../🌐️remote-exchange/🧳️portable/🟦️.ts";
import {FLEET_POLICY_V1 as P,createFleetExchangeV1,sliceRequestDigestV1} from "../../🟨️.mjs";
import {createSliceCodecV1,fleetTreesOfStoreV1,withFleetSliceV1} from "../🟨️.mjs";

const sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
type Slice={graph:{root:string;projects:Record<string,{file:string;args:readonly string[]}>};generationPin?:string;stats?:unknown};
const store=()=>{
 const blobs=new Map<string,Uint8Array>(),heads=new Map<string,Uint8Array>(),calls={getHead:0,putHead:0};
 return{blobs,heads,calls,port:{
  async missing(digests:readonly {hash:string;size:number}[]){return digests.filter(digest=>!blobs.has(digest.hash));},
  async put(digest:{hash:string},bytes:Uint8Array){blobs.set(digest.hash,bytes);},
  async get(digest:{hash:string}){return blobs.get(digest.hash);},
  async putHead(key:string,note:Uint8Array,digests:readonly {hash:string}[]){calls.putHead++;for(const digest of digests)if(!blobs.has(digest.hash))throw Error("missing");heads.set(key,note);},
  async getHead(key:string){calls.getHead++;return heads.get(key);},
 }};
};
const machine=(shared:ReturnType<typeof store>,root:string,trees:readonly string[],options:{upload?:boolean;trees?:()=>Promise<readonly string[]|undefined>}={})=>{
 const exchange=createFleetExchangeV1({port:shared.port,documents:{neutral:async()=>undefined,install:async()=>undefined},platform:"p",...options.upload===undefined?{}:{upload:options.upload}}),calls={plans:0},codec=createSliceCodecV1({neutralize:rootRewriterV1(root,"neutralize"),expand:rootRewriterV1(root,"expand")});
 const plan=async(_control:unknown,request:{arguments:readonly string[]}):Promise<Slice>=>{calls.plans++;return{graph:{root,projects:{a:{file:root+"/a/src/lib.rs",args:request.arguments}}},generationPin:"local-pin",stats:{load:1}};};
 const load=withFleetSliceV1(plan,{exchange,identity:async()=>"id",treesOf:options.trees??(async()=>trees),codec});
 return{load,calls,exchange};
};
const request=(extra:object={})=>({arguments:["run","a:build"],tool:"nx",graphPolicy:"current" as const,...extra});
const T="t".repeat(64);

test("a plan graph one machine planned is taken by a machine of the same tree whose checkout lies elsewhere: nothing is planned there, the root is the machine's own and the local generation pin is not carried over",async()=>{
 const shared=store(),a=machine(shared,"/work/a",[T]),b=machine(shared,"/other/b",[T]);
 const planned=await a.load(undefined,request());await a.load.idle();
 expect(planned.generationPin).toBe("local-pin");expect(a.calls.plans).toBe(1);expect(shared.heads.size).toBe(1);
 const taken=await b.load(undefined,request());
 expect(b.calls.plans).toBe(0);expect(taken.graph).toEqual({root:"/other/b",projects:{a:{file:"/other/b/a/src/lib.rs",args:["run","a:build"]}}});expect(taken.generationPin).toBeUndefined();expect(taken.stats).toEqual({served:"fleet"});
 const again=await a.load(undefined,request());await a.load.idle();expect(a.calls.plans).toBe(1);expect(shared.calls.putHead).toBe(1);expect(again.graph.root).toBe("/work/a");
});

test("another tree, other arguments, a fresh request, a tree nobody can state, a damaged document and a machine that may not write each plan locally or publish nothing; a planner publishes under every tree it can state and a machine that knows one of them takes it",async()=>{
 const shared=store(),a=machine(shared,"/work/a",[T]);await a.load(undefined,request());await a.load.idle();
 const other=machine(shared,"/other/b",["u".repeat(64)]);await other.load(undefined,request());await other.load.idle();expect(other.calls.plans).toBe(1);expect(shared.heads.size).toBe(2);
 const same=machine(shared,"/other/b",[T]);
 await same.load(undefined,request({arguments:["test","a:test"]}));expect(same.calls.plans).toBe(1);
 const before=shared.calls.getHead;await same.load(undefined,request({graphPolicy:"fresh"}));expect(shared.calls.getHead).toBe(before);expect(same.calls.plans).toBe(2);
 const unknown=machine(shared,"/other/b",[T],{trees:async()=>undefined}),empty=machine(shared,"/other/b",[T],{trees:async()=>[]});await unknown.load(undefined,request());await empty.load(undefined,request());expect(unknown.calls.plans+empty.calls.plans).toBe(2);
 const pinned=machine(shared,"/x/p",["p".repeat(64),"s".repeat(64)]);await pinned.load(undefined,request());await pinned.load.idle();expect(pinned.calls.plans).toBe(1);
 const sealedOnly=machine(shared,"/x/q",["s".repeat(64)]);await sealedOnly.load(undefined,request());expect(sealedOnly.calls.plans).toBe(0);
 const bad=Buffer.from("not brotli");shared.blobs.set(sha(bad),bad);
 for(const[key,note]of shared.heads)shared.heads.set(key,Buffer.from(JSON.stringify({...JSON.parse(Buffer.from(note).toString()),document:{hash:sha(bad),size:bad.length}})));
 const broken=machine(shared,"/other/b",[T]);await broken.load(undefined,request());expect(broken.calls.plans).toBe(1);
 const readonly=machine(shared,"/ro",["r".repeat(64)],{upload:false}),heads=shared.heads.size;await readonly.load(undefined,request());await readonly.load.idle();expect(shared.heads.size).toBe(heads);
});

test("the request digest ignores scheduling fields and the codec refuses a document that is not a plan graph",async()=>{
 expect(sliceRequestDigestV1({arguments:["a"],tool:"nx",graphPolicy:"current"})).toBe(sliceRequestDigestV1({arguments:["a"],tool:"nx",graphPolicy:"current",priority:3,grant:"g"} as {arguments:string[]}));
 expect(sliceRequestDigestV1({arguments:["a"]})).not.toBe(sliceRequestDigestV1({arguments:["b"]}));
 const codec=createSliceCodecV1({neutralize:text=>text,expand:text=>text}),{brotliCompressSync}=await import("node:zlib");
 expect(codec.decode(codec.encode({graph:{x:1}}))).toEqual({graph:{x:1}});
 expect(()=>codec.decode(brotliCompressSync(Buffer.from("{\"version\":2}")))).toThrow();expect(()=>codec.decode(brotliCompressSync(Buffer.from("null")))).toThrow();
 expect(P.maximumSliceBytes).toBeGreaterThan(P.maximumDocumentBytes/4);
});

test("two checkouts at different roots, each with its own sealed generation of the same tree: the first plans and publishes, the second takes the plan from the exchange and its planner is called zero times",async()=>{
 const a=mkdtempSync(join(realpathSync(tmpdir()),"slice-a-")),b=mkdtempSync(join(realpathSync(tmpdir()),"slice-b-")),shared=store();
 try{
  const seal=async(dir:string)=>{
   await seed(dir,ringFiles(5));
   const root=join(dir,".gen"),fs=createNodeFilePortV1(),generations=createGenerationStoreV1({root,fs,lease:createFileLeasePortV1(join(dir,".leases")),holds:createHolds(dir),resources:{facts:"repository-graph-facts:synthetic",builder:"repository-graph-build:synthetic"}});
   await generations.refresh({identity:IDENTITY,implementation:IMPLEMENTATION,membership:createMembership(dir),compute:createCompute(dir,[])});
   return{root,fs};
  };
  const first=await seal(a),second=await seal(b),identity=async()=>"registry",trees=(m:{root:string;fs:ReturnType<typeof createNodeFilePortV1>})=>()=>fleetTreesOfStoreV1({fs:m.fs,root:m.root,identity,platform:"p",code:"c"});
  const treesA=await trees(first)(),treesB=await trees(second)();
  expect(treesA).toHaveLength(1);expect(treesB).toEqual(treesA);expect(await fleetTreesOfStoreV1({fs:createNodeFilePortV1(),root:join(a,".none"),identity,platform:"p",code:"c"})).toEqual([]);
  expect(await fleetTreesOfStoreV1({fs:first.fs,root:first.root,identity,platform:"p",code:"other"})).not.toEqual(treesA);
  const planner=machine(shared,a,treesA,{trees:trees(first)}),small=machine(shared,b,treesB,{trees:trees(second)});
  await planner.load(undefined,request());await planner.load.idle();expect(planner.calls.plans).toBe(1);
  const taken=await small.load(undefined,request());
  expect(small.calls.plans).toBe(0);expect(taken.graph.root).toBe(b);expect(taken.graph.projects.a!.file).toBe(b+"/a/src/lib.rs");expect(taken.generationPin).toBeUndefined();
 }finally{rmSync(a,{recursive:true,force:true});rmSync(b,{recursive:true,force:true});}
});
