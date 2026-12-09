import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {planPoolAcquireV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import cuts from "./source-cuts.json" with {type:"json"};
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {tmpdir} from "node:os";
import {acquireProductLaneV1,ProductLaneBusyErrorV1,retryWhileProductLaneBusyV1} from "../🟦️.ts";
import {acquirePooledLaneV1,trimPoolV1} from "../../🟦️.ts";
import {activeScriptProcessWaitsV1} from "../../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import {laneMessageV1} from "../../../../🚪️launch/🟦️.ts";
import {readLaneV1,recordLaneSizeV1} from "../../../🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../../../🔏️key/🟦️.ts";
import {compilerProductKeyV1,type CompilerProductIntentV1} from "../../../../../../💾️storage/🔒️enforcement/🏗️compiler/🎯️product/🟦️.ts";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,withIssuedResourceOperationV1,withScriptProcessEnvelope} from "../../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";

const scratch=()=>{const base=resolve(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir());mkdirSync(base,{recursive:true});return mkdtempSync(join(base,"product-"));},owner={session:"0123456789ab.p",agent:"product-tests"},key="a".repeat(64),request=(key:string)=>({key,crates:["same"],quotaBytes:Number.MAX_SAFE_INTEGER,owner});

test("held source cuts select distinct product identities and retain same-cut reuse",()=>withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:cut-product",maximumElapsedMilliseconds:30000},{workspaceRoot:process.cwd()},Date.now()),async original=>{
 const control=createIssuedResourceControlV1(original,"test:cut-product",0),intent=fixture.intent as CompilerProductIntentV1,base="semio.cargo.product/v1\n"+[intent.version,intent.root,intent.manifest,intent.mode,intent.command,intent.producer,intent.toolchain,...intent.arguments].map(value=>JSON.stringify(value)+"\n").join(""),keys:string[]=[];
 for(const sourceCutDigest of cuts.cuts){const actual=await compilerProductKeyV1({...intent,sourceCutDigest},control),oracle=new Bun.CryptoHasher("sha256").update(base+cuts.domain+sourceCutDigest+"\n").digest("hex");expect(actual).toBe(oracle);expect(await compilerProductKeyV1({...intent,sourceCutDigest},control)).toBe(actual);keys.push(actual);}expect(new Set(keys).size).toBe(2);expect(keys).not.toContain(await compilerProductKeyV1(intent,control));await expect(compilerProductKeyV1({...intent,sourceCutDigest:"bad"},control)).rejects.toThrow();
}));

test("product pre-wait refuses a forged source-cut capability",()=>withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:cut-product-forgery",maximumElapsedMilliseconds:30000},{workspaceRoot:process.cwd()},Date.now()),async original=>{
 const {awaitCompilerProductLaneV1}=await import("../../../../../../💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts"),control=createIssuedResourceControlV1(original,"test:cut-product-forgery",0);
 await expect(awaitCompilerProductLaneV1(process.cwd(),"prototype",control,{manifest:"Cargo.toml",command:"build",producer:"artifact",arguments:[],sourceCut:{sourceDigest:cuts.cuts[0]},invocation:original},{signal:control.signal})).rejects.toThrow("actual-held-playground-source-cut-required");
}));

test("ordinary acquisitions never repurpose a managed product namespace",()=>{
 const database=new Database(":memory:");
 try{for(const row of fixture.cases){
  const oracle=database.query("select case when exists(select 1 from json_each($lanes) where not coalesce(json_extract(value,'$.product'),0) and not json_extract(value,'$.claimed') and json_extract(value,'$.crateKey')=$key) then 'warm' when json_array_length($lanes)<$maximum and coalesce((select sum(json_extract(value,'$.bytes')) from json_each($lanes)),0)<=$quota then 'new' when exists(select 1 from json_each($lanes) where not coalesce(json_extract(value,'$.product'),0) and not json_extract(value,'$.claimed')) then 'lru' when json_array_length($lanes)<$live then 'new' else 'busy' end as kind").get({$lanes:JSON.stringify(row.lanes),$key:row.crateKey,$maximum:fixture.bounds.maximumLanes,$quota:fixture.bounds.quotaBytes,$live:fixture.bounds.maximumLiveLanes}) as {kind:string};
  expect(oracle.kind,row.id).toBe(row.kind);expect(String(planPoolAcquireV1(row.lanes,{crateKey:row.crateKey},fixture.bounds).kind),row.id).toBe(oracle.kind);
 }}finally{database.close();}
});

test("bounded exact product facts match an independent framework hash and preserve path and selection distinctions",()=>withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:compiler-product-facts",maximumElapsedMilliseconds:30000},{workspaceRoot:process.cwd()},Date.now()),async original=>{
 const control=createIssuedResourceControlV1(original,"test:product-facts",0),keys:string[]=[];
 for(const raw of[fixture.intent,...fixture.intentVariants.map(row=>({...fixture.intent,...row}))]){
  const intent=raw as CompilerProductIntentV1,actual=await compilerProductKeyV1(intent,control),preimage="semio.cargo.product/v1\n"+[intent.version,intent.root,intent.manifest,intent.mode,intent.command,intent.producer,intent.toolchain,...intent.arguments].map(value=>JSON.stringify(value)+"\n").join("");
  expect(actual).toBe(new Bun.CryptoHasher("sha256").update(preimage).digest("hex"));keys.push(actual);
 }
 expect(new Set(keys).size).toBe(keys.length);expect(await compilerProductKeyV1(fixture.intent as CompilerProductIntentV1,control)).toBe(keys[0]!);
}));

test("Cargo test execution policy reuses the compiler product lane",()=>withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:compiler-product-test-policy",maximumElapsedMilliseconds:30000},{workspaceRoot:process.cwd()},Date.now()),async original=>{
 const control=createIssuedResourceControlV1(original,"test:product-test-policy",0),keys:string[]=[];
 for(const row of fixture.testRunnerOptions){
  const intent={...fixture.intent,command:row.command,arguments:row.arguments} as CompilerProductIntentV1;
  const preimage="semio.cargo.product/v1\n"+[intent.version,intent.root,intent.manifest,intent.mode,intent.command,intent.producer,intent.toolchain,...row.productArguments].map(value=>JSON.stringify(value)+"\n").join("");
  const actual=await compilerProductKeyV1(intent,control);
  expect(actual).toBe(new Bun.CryptoHasher("sha256").update(preimage).digest("hex"));
  expect(await compilerProductKeyV1({...intent,arguments:row.productArguments},control)).toBe(actual);
  expect(intent.arguments).toEqual(row.arguments);
  keys.push(actual);
 }
 expect(new Set(keys).size).toBe(keys.length);
}));

test("exact product claims serialize and cancel only the waiting caller while other products proceed",async()=>{
 const root=scratch(),signal=new AbortController().signal;
 try{
  const first=await acquireProductLaneV1(root,request(key),{signal}),cancelled=new AbortController(),reason=Error("owned waiter cancelled"),waiting=acquireProductLaneV1(root,request(key),{signal:cancelled.signal});
  cancelled.abort(reason);await expect(waiting).rejects.toBe(reason);expect(existsSync(first.paths.build)).toBe(true);
  const other=await acquireProductLaneV1(root,request("b".repeat(64)),{signal});expect(other.paths.build).not.toBe(first.paths.build);other.release();
  const next=acquireProductLaneV1(root,request(key),{signal});first.release();const acquired=await next;expect(acquired.paths).toEqual(first.paths);acquired.release();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("short namespace collisions refuse the different full digest without rewriting its receipt",async()=>{
 const root=scratch(),signal=new AbortController().signal;
 try{
  const first=await acquireProductLaneV1(root,request(key),{signal}),receipt=join(first.paths.base,"product.json"),before=readFileSync(receipt,"utf8");first.release();
  await expect(acquireProductLaneV1(root,request(key.slice(0,6)+"b".repeat(58)),{signal})).rejects.toThrow("cargo-product-namespace-identity-collision");expect(readFileSync(receipt,"utf8")).toBe(before);
  const again=await acquireProductLaneV1(root,request(key),{signal});again.release();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("ordinary acquisition cannot repurpose product paths; idle product bytes are retained within the retention window of an open release generation and retired after it",async()=>{
 const root=scratch(),signal=new AbortController().signal;
 try{
  const product=await acquireProductLaneV1(root,request(key),{signal});product.release();
  const ordinary=await acquirePooledLaneV1(root,{crates:["same"],quotaBytes:Number.MAX_SAFE_INTEGER});expect(ordinary.paths.id).not.toBe(product.paths.id);
  recordLaneSizeV1(root,product.paths.id,4096,0,Date.now());const bounds={maximumLanes:16,maximumLiveLanes:32,quotaBytes:0},kept=trimPoolV1(root,bounds,Date.now());expect(kept.removed).toBe(0);expect(existsSync(product.paths.base)).toBe(true);const aged=new Date(Date.now()-UNIT_CACHE_POLICY_V1.pool.product.retainMilliseconds-1000);writeFileSync(product.paths.metadata,JSON.stringify({...readLaneV1(root,product.paths.id),usedMs:aged.getTime()}));utimesSync(product.paths.metadata,aged,aged);const result=trimPoolV1(root,bounds,Date.now());expect(result.removed).toBe(1);expect(existsSync(product.paths.base)).toBe(false);expect(existsSync(ordinary.paths.base)).toBe(true);ordinary.release();
  const recreated=await acquireProductLaneV1(root,request(key),{signal});expect(recreated.paths).toEqual(product.paths);recreated.release();
 }finally{rmSync(root,{recursive:true,force:true});}
});


test("a product namespace created by a sibling writer before its receipt is completed under the lane claim",async()=>{
 const root=scratch(),signal=new AbortController().signal;
 try{
  const first=await acquireProductLaneV1(root,request(key),{signal}),receipt=join(first.paths.base,"product.json"),before=readFileSync(receipt,"utf8");first.release();
  rmSync(receipt);mkdirSync(join(first.paths.base,"semio-digest-memo"),{recursive:true});
  const recovered=await acquireProductLaneV1(root,request(key),{signal});expect(recovered.paths).toEqual(first.paths);expect(readFileSync(receipt,"utf8")).toBe(before);expect(existsSync(join(first.paths.base,"semio-digest-memo"))).toBe(true);recovered.release();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a waiter for a held product lane declares its wait to the watchdog and names the holder, the one lane and the limit",async()=>{
 const root=scratch(),signal=new AbortController().signal,reports:{kind:string;parameters:Readonly<Record<string,string|number>>}[]=[];
 try{
  const first=await acquireProductLaneV1(root,request(key),{signal}),cancelled=new AbortController(),waiting=acquireProductLaneV1(root,request(key),{signal:cancelled.signal,report:(kind,parameters)=>{reports.push({kind,parameters});}});
  for(let round=0;round<100&&reports.length===0;round++)await new Promise(done=>setTimeout(done,20));
  expect(reports.map(row=>row.kind)).toEqual(["productLaneHeld"]);const row=reports[0]!.parameters;
  expect(String(row.holders)).toContain("pid "+process.pid);expect(String(row.holders)).toContain("agent "+owner.agent);expect(String(row.holders)).toContain("session "+owner.session);expect(row.maximum).toBe(UNIT_CACHE_POLICY_V1.pool.maximumLiveLanes);expect(row.live).toBe(1);
  for(const language of["en","de"] as const){const text=laneMessageV1("productLaneHeld",row,language);expect(text).toContain("pid "+process.pid);expect(text).not.toContain("{");}
  await new Promise(done=>setTimeout(done,150));expect(activeScriptProcessWaitsV1()).toBeGreaterThan(0);
  cancelled.abort(Error("stop waiting"));await expect(waiting).rejects.toThrow("stop waiting");expect(activeScriptProcessWaitsV1()).toBe(0);first.release();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("retained product lanes, idle or held, never fill the live bound: the next product is admitted at once",async()=>{
 const root=scratch(),limit=UNIT_CACHE_POLICY_V1.pool.maximumLiveLanes,signal=new AbortController().signal,lines:string[]=[];
 try{
  for(let index=0;index<limit+2;index++)(await acquireProductLaneV1(root,request(index.toString(16).padStart(6,"0").padEnd(64,"0")),{signal})).release();
  const held:Awaited<ReturnType<typeof acquireProductLaneV1>>[]=[];
  for(let index=0;index<limit;index++)held.push(await acquireProductLaneV1(root,request((index+4096).toString(16).padStart(6,"0").padEnd(64,"1")),{signal}));
  const next=await acquireProductLaneV1(root,request("f".repeat(64)),{signal,report:kind=>{lines.push(kind);}});expect(lines).toEqual([]);next.release();
  for(const lane of held)lane.release();
 }finally{rmSync(root,{recursive:true,force:true});}
},60000);

/** 🛎️ The install of 2026-12-08 failed with "Original process admission closed" because a busy product lane thrown through a tracked operation closed the process for its own retry; the busy refusal answers the caller and the retry in the same process then succeeds. */
test("a busy product lane thrown through a tracked operation never closes the process for the retry of the same process",()=>withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:product-lane-busy-retry",maximumElapsedMilliseconds:30000},{workspaceRoot:process.cwd()},Date.now()),async original=>{
 const root=scratch(),attempts:string[]=[];
 try{
  const result=await retryWhileProductLaneBusyV1(async()=>{
   const control=createIssuedResourceControlV1(original,"test:product-lane-busy-retry",0);
   return withIssuedResourceOperationV1(control,async()=>{attempts.push("attempt");if(attempts.length<3)throw new ProductLaneBusyErrorV1(root,key,"q"+key.slice(0,6),"nobody readable");return attempts.length;});
  },{signal:new AbortController().signal,noticeMilliseconds:1000000});
  expect(result).toBe(3);expect(attempts).toEqual(["attempt","attempt","attempt"]);
 }finally{rmSync(root,{recursive:true,force:true});}
}),60000);
