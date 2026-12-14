import{test,expect}from"bun:test";
import{mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";import{tmpdir}from"node:os";import{join}from"node:path";
import policy from"../../../🔣️policy.json"with{type:"json"};
import{repositoryCacheBudgetV1,repositoryElasticPartitionsV1,repositoryPartitionElasticV1}from"../../../🟦️.ts";import{repositoryCacheChargeDriftsV1}from"../../🏪️store/🎟️reservation/🟦️.ts";

test("exactly the partitions that have an elastic rule settle the charge of their regrown image: the rule table owns the list, not the opening",()=>{
 const elastic=Object.keys(policy.elastic).sort();
 expect(elastic).toEqual(["graph","products","rust"]);
 for(const id of Object.keys(policy.partitions))expect(repositoryPartitionElasticV1(id),id).toBe(elastic.includes(id));
});
test("the opening asks that table and keeps no id list of its own",()=>{
 const opening=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8");
 expect(opening).toContain("repositoryPartitionElasticV1(id)?await openRepositoryElasticChargeV1(workspace,id,control,open):await open()");
 expect(opening).not.toContain('id==="graph"||id==="rust"');
});
test("the collector sees a stale receipt before any census, without opening an image: a foreign receipt and a missing one are not named",()=>{
 const workspace=mkdtempSync(join(tmpdir(),"drifts-"));try{
  const partitions=repositoryCacheBudgetV1(workspace).partitions;expect(repositoryElasticPartitionsV1).toEqual(["graph","products","rust"]);
  const write=(id:"graph"|"products"|"rust",owner:string,bytes:number)=>{const root=join(partitions[id].directory,"m");mkdirSync(root,{recursive:true});writeFileSync(join(root,id+".json"),JSON.stringify({version:1,allocation:"a".repeat(32),owner,bytes})+"\n");};
  expect(repositoryCacheChargeDriftsV1(workspace)).toEqual([]);
  const stale=partitions.products.maximumArtifactBytes-1048576;write("graph","repository:other-store",stale);write("products","repository:products-store",stale);
  const rows=repositoryCacheChargeDriftsV1(workspace);expect(rows.map(row=>row.partition)).toEqual(["products"]);expect(rows[0]!.receipt).toBe(stale);expect(rows[0]!.policy).not.toBe(stale);
 }finally{rmSync(workspace,{recursive:true,force:true});}
});
