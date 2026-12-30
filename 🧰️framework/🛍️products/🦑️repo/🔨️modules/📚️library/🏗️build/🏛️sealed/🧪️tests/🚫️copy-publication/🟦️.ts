/** 🚫️ Contract: a copy of a checkout whose store is a link to the real one leaves that store as it was, whatever its environment asks, and runs the stored tools.
 * @see ../../🚦️trampoline/🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{createHash}from"node:crypto";
import{mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,rmSync,symlinkSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{startImplementationV1}from"../../🚦️trampoline/🟦️.ts";
import{sealedEntryOfV1,type SealedPolicyV1}from"../../🟦️.ts";
import{resolveSealedImplementationV1}from"../../📤️promotion/🟦️.ts";
import{landOverlayMarkerV1}from"../../../🚉️land/🪟️overlay/🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1}from"../🧫️fixtures/🟦️.ts";
import fixture from"./🔣️.json";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const policy:SealedPolicyV1={...testPolicyV1,promotion:{...testPolicyV1.promotion,spreadMilliseconds:0}};
const cache=policy.cacheDirectory.split("/");
const snapshot=(directory:string,found:Record<string,string>={},at=""):Record<string,string>=>{
 for(const entry of readdirSync(join(directory,at),{withFileTypes:true})){
  const path=at?`${at}/${entry.name}`:entry.name;
  if(/^(?:partition\.sqlite|leases$)/u.test(entry.name))continue;
  if(entry.isDirectory())snapshot(directory,found,path);else found[path]=createHash("sha256").update(readFileSync(join(directory,path))).digest("hex");
 }
 return found;
};
const workspace=():string=>{const root=realpathSync(makeFixtureWorkspaceV1("A"));roots.push(root);return root;};
const scene=async(store:string)=>{
 const real=workspace(),copy=workspace(),entry=sealedEntryOfV1(real,fixtureEntryV1,policy),options={policy,capture:fixtureCaptureV1(real),loader:fixtureLoaderV1,environment:{SEMIO_LANGUAGE:"en"}};
 mkdirSync(join(real,...cache),{recursive:true});
 if(store!=="empty")await resolveSealedImplementationV1(real,entry,options);
 if(store==="torn")writeFileSync(entry.pointer,"{");
 rmSync(join(copy,...cache),{recursive:true,force:true});mkdirSync(dirname(join(copy,...cache)),{recursive:true});
 symlinkSync(join(real,...cache),join(copy,...cache),"junction");
 writeFileSync(join(copy,landOverlayMarkerV1),"1\n");
 setFixtureTreeV1(copy,"B");
 return{real,copy};
};
const start=async(root:string,environment:Record<string,string>):Promise<{code:number;published:number}>=>{
 const exit=process.exitCode,entry=sealedEntryOfV1(root,fixtureEntryV1,policy);let published=0;
 try{
  process.exitCode=0;
  await startImplementationV1(root,["repo","run","os-hub-ts:two-client-e2e"],environment,{entry:fixtureEntryV1,policy,backgroundAdmission:(env,_stage,body)=>body(env),promotionCapacity:async(admitted,_write,signal,work)=>work(admitted,signal??new AbortController().signal),
   promote:async(_root,_entry,env,_write,stage,_generation,demand)=>{published++;return resolveSealedImplementationV1(root,entry,{policy,capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,environment:env,signal:demand?.signal,stage}) as never;}});
  return{code:Number(process.exitCode??0),published};
 }finally{process.exitCode=exit??0;}
};

test("a copy whose store is the real one leaves it byte for byte, and runs the stored tools when they are there",async()=>{
 for(const row of fixture.starts){
  const{real,copy}=await scene(row.store),before=snapshot(join(real,...cache));
  const ran=await start(copy,{SEMIO_LANGUAGE:"en",SEMIO_REPO_SEAL:row.mode,...row.named?{SEMIO_REPO_STORED_ROOT:copy}:{},..."background" in row?{SEMIO_SEALED_BACKGROUND_PROMOTION:"1"}:{},..."pinned" in row?{SEMIO_SEALED_PARTITION_PIN:"gone",SEMIO_SEALED_PARTITION_ROOT:real}:{}});
  expect(snapshot(join(real,...cache)),row.name).toEqual(before);
  expect(ran.published,row.name).toBe(0);
  expect(ran.code===75,row.name).toBe(!row.served);
 }
},120_000);

test("the last lock refuses a publication from a copy without any variable",async()=>{
 const{real,copy}=await scene("held"),before=snapshot(join(real,...cache));
 await expect(resolveSealedImplementationV1(copy,sealedEntryOfV1(copy,fixtureEntryV1,policy),{policy,capture:fixtureCaptureV1(copy),loader:fixtureLoaderV1,environment:{SEMIO_LANGUAGE:"en"}})).rejects.toMatchObject({code:"SEMIO_IMPLEMENTATION_COPY"});
 expect(snapshot(join(real,...cache))).toEqual(before);
});

