/** 📈️ Tests for the re-quote of a cache charge after an in-place regrow of its image. */
import{test,expect}from"bun:test";
import{mkdtempSync,readFileSync,writeFileSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{loadProductFunctionsSyncV1}from"../../../../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
const OLD=19326304256,GROWN=28990021632,OWNER="repository:graph-store",ALLOCATION="57b1bb5aa98e86a1047a88fa4f7982da";
const productUrl=new URL("../../🟦️.ts",import.meta.url);
type Row={id:string;owner:string;kind:string;bytes:number;phase:string};
const build=(options:{partition?:"graph"|"products";receiptOwner?:string;rowOwner?:string;rowId?:string;journalBytes?:number;policyBytes?:number;rowMissing?:boolean;busy?:boolean})=>{
 const root=mkdtempSync(join(tmpdir(),"requote-")),policyBytes={value:options.policyBytes??GROWN},calls:string[]=[],said:string[]=[],partition=options.partition??"graph",owner=`repository:${partition}-store`,receipt=join(root,partition+".json");
 writeFileSync(receipt,JSON.stringify({version:1,allocation:ALLOCATION,owner:options.receiptOwner??owner,bytes:OLD})+"\n");
 const flags={busy:options.busy??false},state={sequence:7,allocations:options.rowMissing?[]as Row[]:[{id:options.rowId??ALLOCATION,owner:options.rowOwner??owner,kind:"artifact-publication",bytes:options.journalBytes??OLD,phase:"committed"}as Row]};
 const apply=(label:string)=>async(request:{request:{bytes:number}})=>{calls.push(label+":"+request.request.bytes);state.allocations[0]!.bytes=request.request.bytes;state.sequence++;};
 const ports={checkResourceLeaseControl:()=>{},repositoryCacheBudgetV1:()=>({partitions:{[partition]:{capacityBytes:policyBytes.value+1048576,filesystemBytes:policyBytes.value,maximumArtifactBytes:policyBytes.value}}}),persistentStateArtifactBudgetV1:(value:number)=>value,machinePathV1:(_root:string,path:string)=>path,requireNativeStoragePathV1:(_root:string,path:string)=>path,
  observeNativeStorageStateV1:async()=>({sequence:state.sequence,allocations:state.allocations.map(row=>({...row}))}),regrowNativeStorageAllocationV1:apply("regrow"),rebudgetNativeStorageAllocationV1:apply("rebudget")};
 const api=loadProductFunctionsSyncV1(productUrl,["repositoryCacheChargeStaleV1","repositoryCacheChargeDriftV1","requoteRepositoryCacheChargeV1","openRepositoryElasticChargeV1"],ports) as{repositoryCacheChargeStaleV1:Function;repositoryCacheChargeDriftV1:Function;requoteRepositoryCacheChargeV1:Function;openRepositoryElasticChargeV1:Function};
 const image={root,withExclusiveMaintenance:async(request:{wait:boolean},run:Function)=>flags.busy&&!request.wait?{acquired:false}:({acquired:true,value:await run({observe:async()=>({identity:"1:2:3"}),syncMetadata:async()=>{},recheck:async()=>{}},{kind:"kernel-ex",control:{},proof:{}})})};
 return{root,receipt,state,calls,said,api,image,policyBytes,flags};
};
test("a regrown image: the stale charge is detected, re-quoted under EX with a bilingual line, and then agrees with the policy",async()=>{
 const fixture=build({});try{
  expect(fixture.api.repositoryCacheChargeStaleV1("/w","graph",fixture.image)).toBe(true);
  expect(await fixture.api.requoteRepositoryCacheChargeV1("/w","graph",fixture.image,{},(line:string)=>fixture.said.push(line))).toBe("requoted");
  expect(fixture.calls).toEqual(["regrow:"+GROWN]);
  expect(JSON.parse(readFileSync(fixture.receipt,"utf8"))).toEqual({version:1,allocation:ALLOCATION,owner:OWNER,bytes:GROWN});
  expect(fixture.api.repositoryCacheChargeStaleV1("/w","graph",fixture.image)).toBe(false);
  expect(fixture.said.length).toBe(1);expect(fixture.said[0]).toContain("follows the regrown image: "+OLD+" -> "+GROWN);expect(fixture.said[0]).toContain("folgt dem gewachsenen Image");
  expect(await fixture.api.requoteRepositoryCacheChargeV1("/w","graph",fixture.image,{})).toBe("current");expect(fixture.calls.length).toBe(1);
 }finally{rmSync(fixture.root,{recursive:true,force:true});}
});
test("a journal that already grew only gets its receipt replaced; a shrink uses the rebudget event",async()=>{
 const done=build({journalBytes:GROWN});try{await done.api.requoteRepositoryCacheChargeV1("/w","graph",done.image,{});expect(done.calls).toEqual([]);expect(JSON.parse(readFileSync(done.receipt,"utf8")).bytes).toBe(GROWN);}finally{rmSync(done.root,{recursive:true,force:true});}
 const shrink=build({policyBytes:OLD-1048576});try{await shrink.api.requoteRepositoryCacheChargeV1("/w","graph",shrink.image,{});expect(shrink.calls).toEqual(["rebudget:"+(OLD-1048576)]);}finally{rmSync(shrink.root,{recursive:true,force:true});}
});
test("a foreign owner or allocation or a missing journal row is not re-quoted, nothing is changed and nothing throws",async()=>{
 for(const options of[{rowOwner:"repository:other-store"},{rowId:"b".repeat(32)},{rowMissing:true}]){
  const fixture=build(options);try{
   const before=readFileSync(fixture.receipt,"utf8");
   expect(await fixture.api.requoteRepositoryCacheChargeV1("/w","graph",fixture.image,{},(line:string)=>fixture.said.push(line))).toBe("foreign");
   expect(fixture.calls).toEqual([]);expect(fixture.said).toEqual([]);expect(readFileSync(fixture.receipt,"utf8")).toBe(before);
  }finally{rmSync(fixture.root,{recursive:true,force:true});}
 }
 const foreign=build({receiptOwner:"repository:other-store"});try{expect(foreign.api.repositoryCacheChargeStaleV1("/w","graph",foreign.image)).toBe(false);}finally{rmSync(foreign.root,{recursive:true,force:true});}
});
test("an image whose custody is not free skips the re-quote without waiting and changes nothing",async()=>{
 const fixture=build({busy:true});try{
  const before=readFileSync(fixture.receipt,"utf8");
  expect(await fixture.api.requoteRepositoryCacheChargeV1("/w","graph",fixture.image,{})).toBe("busy");
  expect(fixture.calls).toEqual([]);expect(readFileSync(fixture.receipt,"utf8")).toBe(before);
 }finally{rmSync(fixture.root,{recursive:true,force:true});}
});
test("the read path: open, detect, close, re-quote, reopen and the charge agrees",async()=>{
 const fixture=build({}),log:string[]=[];try{
  const open=async()=>{log.push("open");return{...fixture.image,close:async()=>{log.push("close");}};};
  const image=await fixture.api.openRepositoryElasticChargeV1("/w","graph",{},open);
  expect(log).toEqual(["open","close","open","close","open"]);expect(typeof image.close).toBe("function");
  expect(fixture.api.repositoryCacheChargeStaleV1("/w","graph",image)).toBe(false);
  log.length=0;await fixture.api.openRepositoryElasticChargeV1("/w","graph",{},open);expect(log).toEqual(["open"]);
 }finally{rmSync(fixture.root,{recursive:true,force:true});}
});
test("the charge of the Products image that was regrown in place is re-quoted like the one of Graph: 12/13 products.json quoted 24692916224 bytes against a policy of 25768755200",async()=>{
 const stale=24692916224,policy=25768755200,fixture=build({partition:"products",policyBytes:policy,journalBytes:stale});
 writeFileSync(fixture.receipt,JSON.stringify({version:1,allocation:ALLOCATION,owner:"repository:products-store",bytes:stale})+"\n");
 try{
  expect(fixture.api.repositoryCacheChargeStaleV1("/w","products",fixture.image)).toBe(true);
  expect(await fixture.api.requoteRepositoryCacheChargeV1("/w","products",fixture.image,{})).toBe("requoted");
  expect(fixture.calls).toEqual(["regrow:"+policy]);
  expect(JSON.parse(readFileSync(fixture.receipt,"utf8"))).toEqual({version:1,allocation:ALLOCATION,owner:"repository:products-store",bytes:policy});
  expect(fixture.api.repositoryCacheChargeStaleV1("/w","products",fixture.image)).toBe(false);
 }finally{rmSync(fixture.root,{recursive:true,force:true});}
});
test("a stale receipt without its journal row never breaks the opening: the image is returned and the stale receipt is reported bilingually with both numbers and the remedy",async()=>{
 const fixture=build({rowMissing:true}),log:string[]=[];try{
  const before=readFileSync(fixture.receipt,"utf8"),open=async()=>{log.push("open");return{...fixture.image,close:async()=>{log.push("close");}};};
  const image=await fixture.api.openRepositoryElasticChargeV1("/w","graph",{},open,(line:string)=>fixture.said.push(line));
  expect(typeof image.close).toBe("function");expect(log.at(-1)).toBe("open");expect(log.filter(entry=>entry==="open").length).toBe(log.filter(entry=>entry==="close").length+1);
  expect(fixture.calls).toEqual([]);expect(readFileSync(fixture.receipt,"utf8")).toBe(before);
  expect(fixture.said.length).toBe(1);const line=fixture.said[0]!;
  expect(line).toContain("quotes "+OLD+" bytes but the policy is "+GROWN+" bytes");expect(line).toContain("nennt "+OLD+" Bytes, die Richtlinie aber "+GROWN+" Bytes");expect(line).toContain("cache-reset-graph");expect(line).toContain("Das Öffnen läuft weiter");
 }finally{rmSync(fixture.root,{recursive:true,force:true});}
});
test("an image whose custody is not free opens as today, reports the skip bilingually and is re-quoted at the next opening",async()=>{
 const fixture=build({busy:true});try{
  const before=readFileSync(fixture.receipt,"utf8"),open=async()=>({...fixture.image,close:async()=>{}});
  const image=await fixture.api.openRepositoryElasticChargeV1("/w","graph",{},open,(line:string)=>fixture.said.push(line));
  expect(typeof image.close).toBe("function");expect(fixture.calls).toEqual([]);expect(readFileSync(fixture.receipt,"utf8")).toBe(before);
  expect(fixture.said.length).toBe(1);expect(fixture.said[0]).toContain("the re-quote is skipped and tried at the next opening");expect(fixture.said[0]).toContain("beim nächsten Öffnen versucht");expect(fixture.said[0]).toContain(String(OLD));expect(fixture.said[0]).toContain(String(GROWN));
  fixture.flags.busy=false;fixture.said.length=0;
  await fixture.api.openRepositoryElasticChargeV1("/w","graph",{},open,(line:string)=>fixture.said.push(line));
  expect(fixture.calls).toEqual(["regrow:"+GROWN]);expect(JSON.parse(readFileSync(fixture.receipt,"utf8")).bytes).toBe(GROWN);expect(fixture.said.length).toBe(1);expect(fixture.said[0]).toContain("follows the regrown image");
 }finally{rmSync(fixture.root,{recursive:true,force:true});}
});
