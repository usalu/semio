import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import{resolve}from"node:path";
import{readFileSync}from"node:fs";
import fixture from"./🔣️.json"with{type:"json"};

test("dependency child retains only a usable own stored group and never replaces an inherited pin",async()=>{
 const testing=await import(resolve("🧰️framework/🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts"));using db=new Database(":memory:");
 for(const row of fixture.cases){let released=0,active=false,acquires=0;const original=row.inherited?{SEMIO_SEALED_PARTITION_PIN:"original"}:{},controller=new AbortController(),signal=controller.signal;
  const {withStoredDependencyPinV1}=await testing.loadProductFunctionsV1(new URL("../🟦️.ts",import.meta.url),["withStoredDependencyPinV1"],{implementationModeV1:()=>"sealed",sealedCurrentCommandV1:()=>false,partitionEntryKeysV1:()=>({door:"door",kernels:["dependencies","other"]}),repositoryCommandKernelV1:()=>({kind:"dependencies",entry:"dependencies"}),repositoryCommandKernelKeyV1:(value:string)=>value,repositoryCommandKindNestsV1:()=>false,acquirePartitionGroupV1:(_:unknown,door:string,kernels:string[],candidate:unknown)=>{acquires++;expect([door,kernels,candidate]).toEqual(["door",["dependencies"],undefined]);if(row.state==="absent")throw Error("no group");active=true;return{token:"owned",group:{door:{digest:"digest"}},missing:row.state==="missing"?["dependencies"]:[]};},releasePartitionPinV1:()=>{released++;active=false;},partitionGroupDigestV1:()=>"group"});
  const action=withStoredDependencyPinV1("/repo",original,signal,async(env:Record<string,string>)=>{expect(env.SEMIO_SEALED_PARTITION_PIN??null).toBe(row.inherited?"original":row.pin?"owned":null);if(row.pin)expect(active).toBe(true);if(row.id==="failed-child")throw Error("child failed");if(row.id==="cancelled"){controller.abort(Error("cancelled"));signal.throwIfAborted();}});
  if(row.id==="failed-child"||row.id==="cancelled")await expect(action).rejects.toThrow(row.id==="cancelled"?"cancelled":"child failed");else await action;
  expect(released,row.id).toBe(row.released);expect(active).toBe(false);const expected=db.query("select case when ?1=1 or ?2='absent' then 0 else 1 end n").get(Number(row.inherited),row.state)as{n:number};expect(released).toBe(expected.n);expect(acquires).toBe(row.inherited?0:1);
 }
});

test("the issued root gate binds the stored pin around the actual owned child",()=>{const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8");expect(source).toContain("buildOwnedInvocationV1(root,invocation)");expect(source).toContain("requireIssuedScriptInvocationV1(invocation)");expect(source).toContain("pin.withStoredDependencyPinV1(root,child,signal,run)");expect(source).toContain("environment, ports, osLanguages,invocation");});
