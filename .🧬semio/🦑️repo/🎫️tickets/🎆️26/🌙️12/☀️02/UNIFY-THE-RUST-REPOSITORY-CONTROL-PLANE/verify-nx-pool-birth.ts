/** 🏦️ Verifies a fresh private Nx parent can fund one physical child using its actual Original. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {join} from "node:path";

const library="./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const storage=library+"/⚡️caching/💾️storage/🔒️enforcement",graph=storage+"/🔌️nx/📦️graph";
const {privateRepositoryWorkspaceV1}=await import(library+"/🧪️testing/🧫️private-repository/🟦️.ts");
const {createIssuedResourceControlV1}=await import("./🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const {prepareNxGraphCacheStorageV1,withNxGraphCacheStoreV1,acquireNxGraphNamespaceV1}=await import(graph+"/🟦️.ts");
const {repositoryPartitionNeedBytesV1}=await import(storage+"/📦️budget/🟦️.ts");
const {pinHostFreeBytesForSizingV1}=await import(storage+"/📦️budget/📐️elastic/🟦️.ts");

test("an issued Nx graph pool funds one child and retains both journal charges",async()=>{
 const workspace=await privateRepositoryWorkspaceV1("store"),root=workspace.root;
 pinHostFreeBytesForSizingV1(undefined);
 const partition=join(root,".cache/b/n");
 await workspace.invoke(async original=>{
  const control=createIssuedResourceControlV1(original,"nx:private-floor-proof",0);
  await prepareNxGraphCacheStorageV1(root,original,control,0);
  await withNxGraphCacheStoreV1(root,original,control,async store=>{
   const lease=await acquireNxGraphNamespaceV1(store,{version:1,toolingIdentity:"a".repeat(64),workspaceRoot:root,graphIdentity:null,implementationIdentity:"b".repeat(64)});
   try{
    await lease.recheck();
    const image=JSON.parse(await readFile(join(partition,"image.json"),"utf8"));
    const rows=(await readFile(join(store.root,"storage-events.jsonl"),"utf8")).trim().split("\n").map(line=>JSON.parse(line));
    const allocations=rows.filter(row=>row.type==="reserved").map(row=>row.allocation);
    const top=allocations.find(row=>row.owner==="repository:nx-store");
    const child=allocations.find(row=>row.owner==="repository:nx-namespace");
    expect(image.maximumPhysicalBytes).toBeGreaterThanOrEqual(repositoryPartitionNeedBytesV1("nx"));
    expect(top.bytes).toBe(536870912);
    expect(child.bytes).toBe(167903232);
    expect(top.bytes+child.bytes).toBeLessThanOrEqual(image.maximumPhysicalBytes);
    for(const allocation of [top,child])expect(rows.some(row=>row.type==="committed"&&row.id===allocation.id)).toBe(true);
    console.log(JSON.stringify({root,physicalBytes:image.maximumPhysicalBytes,publicationBytes:top.bytes,namespaceBytes:child.bytes}));
   }finally{await lease.release();}
  });
 },{owner:"private-nx-pool-birth",maximumElapsedMilliseconds:45000,arguments:["exec","--projects=app","--","node","--version"]});
},60000);
