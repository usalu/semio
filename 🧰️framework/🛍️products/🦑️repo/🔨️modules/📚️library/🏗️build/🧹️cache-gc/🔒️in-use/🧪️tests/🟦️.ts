/** 🔒️ Contract: a path is in use when a live pin, a lease or a symlink consumer claims it, anything below it or a directory above it; the first kind in the declared order names the claim; an unreadable source keeps everything; a symlink under a consumer root that resolves into the path claims it.
 * @see ../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {IN_USE_POLICY_V1,createInUseRegistryV1,inUseSymlinkClaimsV1,inUseVerdictV1,requireNotInUseV1,type InUseClaimV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const python=testPythonV1()??"python3";

test("the policy equals the schema",()=>{expect(IN_USE_POLICY_V1).toEqual(schema.policy);});

test("every recorded vector holds",()=>{
 for(const vector of schema.vectors)expect(inUseVerdictV1(vector.path,vector.claims as readonly InUseClaimV1[]),vector.name).toEqual({action:vector.verdict[0],reason:vector.verdict[1]});
});

test("the verdict equals an independent Python model on every combination of three kinds and four relations",()=>{
 const relations=["/c/b/r","/c/b/r/m/u","/c/b","/c/b/rx"],kinds=schema.policy.kinds,cases:{path:string;claims:InUseClaimV1[]}[]=[];
 for(let mask=0;mask<(1<<12);mask++){
  const claims:InUseClaimV1[]=[];
  kinds.forEach((kind,k)=>relations.forEach((target,r)=>{if(mask&(1<<(k*4+r)))claims.push({kind:kind as InUseClaimV1["kind"],target,holder:"h"+k+r});}));
  cases.push({path:"/c/b/r",claims});
 }
 const run=spawnSync(python,["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(cases),encoding:"utf8",maxBuffer:1<<26});
 expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout) as [string,string][];
 expect(model).toHaveLength(cases.length);
 cases.forEach((row,index)=>expect(Object.values(inUseVerdictV1(row.path,row.claims)),JSON.stringify(row)).toEqual(model[index]!));
});

test("the registry reads every source, names the first claim bilingually and refuses a deletion in use",async()=>{
 const registry=createInUseRegistryV1({
  livePins:async()=>[{kind:"live-pin",target:"/c/b/d",holder:"pid 7"}],
  leases:async()=>[{kind:"lease",target:"/c/b/n",holder:"native-fixed-image:/c/b/n"}],
  consumers:async()=>[{kind:"symlink-consumer",target:"/c/b/g/m",holder:"/w/node_modules"}]
 });
 expect(await registry.verdict("/c/b/free")).toEqual({action:"delete",reason:"free"});
 for(const [path,kind] of [["/c/b/d","live-pin"],["/c/b/n/m","lease"],["/c/b/g","symlink-consumer"]] as const){
  const error=await requireNotInUseV1(registry,path).then(()=>undefined,reason=>reason as Error);
  expect(error?.message).toContain(path);expect(error?.message).toContain(kind);expect(error?.message).toContain(" / ");expect(error?.message).toContain("nicht gelöscht");
 }
 await requireNotInUseV1(registry,"/c/b/free");
});

test("an unreadable source keeps everything: the deletion is refused with the unknown text",async()=>{
 const registry=createInUseRegistryV1({livePins:async()=>{throw new Error("table unreadable");},leases:async()=>[],consumers:async()=>[]});
 expect(await registry.verdict("/c/b/x")).toEqual({action:"keep",reason:"unknown"});
 const error=await requireNotInUseV1(registry,"/c/b/x").then(()=>undefined,reason=>reason as Error);
 expect(error?.message).toContain("/c/b/x");expect(error?.message).toContain("nicht lesbar");
});

test("a real symlink under a consumer root claims the image it resolves into, a dangling or foreign one does not",async()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"in-use-")));
 try{
  const image=join(root,"cache","b","d","m","node_modules"),other=join(root,"cache","b","o"),work=join(root,"work");
  mkdirSync(image,{recursive:true});mkdirSync(other,{recursive:true});mkdirSync(work,{recursive:true});
  symlinkSync(image,join(work,"node_modules"));symlinkSync(join(root,"gone"),join(work,"dangling"));
  const claims=await inUseSymlinkClaimsV1([work]);
  expect(claims).toEqual([{kind:"symlink-consumer",target:image,holder:join(work,"node_modules")}]);
  expect(inUseVerdictV1(join(root,"cache","b","d"),claims)).toEqual({action:"keep",reason:"symlink-consumer"});
  expect(inUseVerdictV1(other,claims)).toEqual({action:"delete",reason:"free"});
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the symlink walk is bounded by the declared entry count and depth",async()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"in-use-bound-")));
 try{
  let deep=root;for(let level=0;level<IN_USE_POLICY_V1.maximumSymlinkDepth+3;level++){deep=join(deep,"d");}
  mkdirSync(deep,{recursive:true});symlinkSync(root,join(deep,"too-deep"));
  expect(await inUseSymlinkClaimsV1([root])).toEqual([]);
  const error=await inUseSymlinkClaimsV1([root],{maximumEntries:1}).then(()=>undefined,reason=>reason as Error);
  expect(error?.message).toContain("entries");
 }finally{rmSync(root,{recursive:true,force:true});}
});
