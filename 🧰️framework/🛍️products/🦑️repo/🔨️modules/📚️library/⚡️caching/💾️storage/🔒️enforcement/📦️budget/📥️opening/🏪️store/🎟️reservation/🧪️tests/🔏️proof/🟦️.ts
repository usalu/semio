import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{spawnSync}from"node:child_process";
import{mkdtempSync,readFileSync,writeFileSync,rmSync}from"node:fs";
import{join}from"node:path";
import{tmpdir}from"node:os";
import{loadProductFunctionsSyncV1}from"../../../../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import fixture from"./🔣️.json" with{type:"json"};
const owner="repository:products-store",allocation="57b1bb5aa98e86a1047a88fa4f7982da",url=new URL("../../🟦️.ts",import.meta.url);
test("Products re-quote rechecks release under exclusive custody at every effect",async()=>{
 for(const row of fixture.cases){const root=mkdtempSync(join(tmpdir(),"product-proof-")),receipt=join(root,"products.json"),events:string[]=[];writeFileSync(receipt,JSON.stringify({version:1,allocation,owner,bytes:104857600})+"\n");const state={sequence:1,allocations:[{id:allocation,owner,kind:"artifact-publication",bytes:104857600,phase:"committed"}]},port={observe:async()=>({identity:"original"}),syncMetadata:async()=>{events.push("sync");},recheck:async()=>{}},custody={kind:"kernel-ex",control:{},proof:{}};
  const ports={checkResourceLeaseControl:()=>{},repositoryCacheBudgetV1:()=>({partitions:{products:{capacityBytes:524288000,filesystemBytes:419430400,maximumArtifactBytes:209715200}}}),machinePathV1:(_root:string,name:string)=>name,requireNativeStoragePathV1:(_root:string,name:string)=>name,observeNativeStorageStateV1:async()=>({sequence:state.sequence,allocations:state.allocations.map(item=>({...item}))}),regrowNativeStorageAllocationV1:async(input:any)=>{events.push("grow");state.allocations[0]!.bytes=input.request.bytes;state.sequence++;},rebudgetNativeStorageAllocationV1:async()=>{throw Error("unexpected rebudget");}};
  const api=loadProductFunctionsSyncV1(url,["requoteRepositoryCacheChargeV1","requoteRepositoryCacheChargeOwnedV1"],ports) as Record<string,Function>;const image={root,withExclusiveMaintenance:async(_:unknown,run:Function)=>({acquired:true,value:await run(port,custody)})};let count=0;try{await expect(api.requoteRepositoryCacheChargeV1("/w","products",image,{})).rejects.toThrow("Products re-quote requires actual State release proof");const authorize=async(_:unknown,actual:unknown,held:unknown)=>{expect(actual).toBe(port);expect(held).toBe(custody);if(++count===row.failAt)throw Error("release proof changed");};const result=api.requoteRepositoryCacheChargeOwnedV1("/w","products",image,{},()=>{},authorize);if(row.failAt)await expect(result).rejects.toThrow("release proof changed");else expect(await result).toBe(true);expect(count).toBe(row.expectedChecks);expect(state.allocations[0]!.bytes).toBe(row.journal);expect(JSON.parse(readFileSync(receipt,"utf8")).bytes).toBe(row.receipt);if(row.failAt===3){expect(events).toEqual(["grow"]);await api.requoteRepositoryCacheChargeOwnedV1("/w","products",image,{},()=>{},async()=>{});expect(JSON.parse(readFileSync(receipt,"utf8")).bytes).toBe(209715200);}}finally{rmSync(root,{recursive:true,force:true});}}
});

test("Products admission refuses a forged partition before reaching the release route",()=>{const ports={partitionOwners:new WeakMap(),requireIssuedResourceControlInvocationV1:()=>{},requireRepositoryWorkspaceRootV1:()=>{}};const api=loadProductFunctionsSyncV1(new URL("../../../../🟦️.ts",import.meta.url),["requoteReleasedRepositoryProductsChargeV1"],ports) as Record<string,Function>;expect(()=>api.requoteReleasedRepositoryProductsChargeV1("/w",{}, {capabilities:{}},{},{})).toThrow("Actual Products partition owner required");});

test("independent Python model agrees on each release boundary",()=>{const program="import json,sys\ncases=json.loads(sys.argv[1])\nfor row in cases:\n n=row['failAt']; result={'checks':n if n else 3,'journal':104857600 if n in (1,2) else 209715200,'receipt':104857600 if n else 209715200}; print(json.dumps(result,sort_keys=True))";const run=spawnSync("repo",["tools","exec","--light","python","--","-c",program,JSON.stringify(fixture.cases)],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);expect(run.stdout.trim().split("\n").map(line=>JSON.parse(line))).toEqual(fixture.cases.map(row=>({checks:row.expectedChecks,journal:row.journal,receipt:row.receipt})));});

test("a stale ordinary charge consumes the old image even when maintenance is busy",async()=>{
 const api=loadProductFunctionsSyncV1(url,["healRepositoryCacheChargeV1"],{
  checkResourceLeaseControl:()=>{},
  repositoryCacheBudgetV1:()=>({partitions:{graph:{capacityBytes:524288000,filesystemBytes:419430400,maximumArtifactBytes:209715200}}}),
  machinePathV1:(_root:string,name:string)=>name,
  requireNativeStoragePathV1:(_root:string,name:string)=>name,
 }) as Record<string,Function>;
 const db=new Database(":memory:");
 const oracle=db.query("SELECT CASE WHEN ?1 = 'graph' AND ?2 <> 209715200 THEN 1 ELSE 0 END AS consumed");
 try{
  for(const row of fixture.autoRequoteCases){
   const root=mkdtempSync(join(tmpdir(),"ordinary-charge-"));
   let attempts=0;
   const image={root,withExclusiveMaintenance:async()=>{attempts++;return{acquired:false};}};
   try{
    if(row.receiptBytes!==null)writeFileSync(join(root,row.partition+".json"),JSON.stringify({version:1,allocation,owner:"repository:"+row.partition+"-store",bytes:row.receiptBytes}));
    const expected=oracle.get(row.partition,row.receiptBytes) as {consumed:number};
    expect(Boolean(expected.consumed)).toBe(row.consumed);
    expect(await api.healRepositoryCacheChargeV1("/w",row.partition,image,{})).toEqual({consumed:row.consumed});
    expect(attempts).toBe(Number(row.consumed));
   }finally{rmSync(root,{recursive:true,force:true});}
  }
 }finally{db.close();}
});
