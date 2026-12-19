import{test,expect}from"bun:test";
import{mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";import{tmpdir}from"node:os";import{join}from"node:path";
import{repositoryCacheBudgetV1}from"../../../🟦️.ts";import{repositoryCacheChargeDriftsV1}from"../../🏪️store/🎟️reservation/🟦️.ts";

test("partition opening uses the configured finite backing and keeps charge ownership",()=>{
 const opening=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8");
 expect(opening).toContain("const options={directory:declaration.directory,leaseDirectory,filesystemBytes:declaration.filesystemBytes,maximumPhysicalBytes:declaration.capacityBytes,control};");expect(opening).toContain("image=await openNativePlatformStorageV1(options);");
 expect(opening).toContain("requoteRepositoryCacheChargeOwnedV1");
});
test("the collector sees a stale receipt before any census, without opening an image: a foreign receipt and a missing one are not named",()=>{
 const workspace=mkdtempSync(join(tmpdir(),"drifts-"));try{
  const partitions=repositoryCacheBudgetV1(workspace).partitions;
  const write=(id:"graph"|"products"|"rust",owner:string,bytes:number)=>{const root=join(partitions[id].directory,"m");mkdirSync(root,{recursive:true});writeFileSync(join(root,id+".json"),JSON.stringify({version:1,allocation:"a".repeat(32),owner,bytes})+"\n");};
  expect(repositoryCacheChargeDriftsV1(workspace)).toEqual([]);
  const stale=partitions.products.maximumArtifactBytes-1048576;write("graph","repository:other-store",stale);write("products","repository:products-store",stale);
  const rows=repositoryCacheChargeDriftsV1(workspace);expect(rows.map(row=>row.partition)).toEqual(["products"]);expect(rows[0]!.receipt).toBe(stale);expect(rows[0]!.policy).not.toBe(stale);
 }finally{rmSync(workspace,{recursive:true,force:true});}
});
