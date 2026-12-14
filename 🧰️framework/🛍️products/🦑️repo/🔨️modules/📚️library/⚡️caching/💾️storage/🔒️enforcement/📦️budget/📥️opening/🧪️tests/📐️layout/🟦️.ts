import{test,expect}from"bun:test";
import{readFileSync}from"node:fs";
import{Database}from"bun:sqlite";
import policy from"../../../🔣️policy.json"with{type:"json"};
import{readRepositoryCacheBudgetV1}from"../../../🟦️.ts";
import{persistentStateArtifactBudgetV1,persistentStatePolicyV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/💾️state/📋️layout/🟦️.ts";

test("the machine state has an image of its own: its declared artifact budget leaves exactly the persistent state charge, agreeing with SQLite arithmetic",()=>{
 const budget=readRepositoryCacheBudgetV1(policy),state=budget.partitions.state,charge=persistentStatePolicyV1().chargeBytes,db=new Database(":memory:");
 try{
  const row=db.query("select ?1-?2 as artifact, ?3-1048576 as filesystem, ?1-?2>=0 as fits").get(state.filesystemBytes,charge,state.capacityBytes) as{artifact:number;filesystem:number;fits:number};
  expect(state.filesystemBytes).toBe(row.filesystem);expect(state.maximumArtifactBytes).toBe(row.artifact);expect(row.fits).toBe(1);
  expect(state.maximumArtifactBytes).toBe(persistentStateArtifactBudgetV1(state.filesystemBytes));
 }finally{db.close();}
});
test("no recomputable image shares its filesystem with the machine state: Products keeps its whole filesystem, State is neither essential nor elastic",()=>{
 const budget=readRepositoryCacheBudgetV1(policy),products=budget.partitions.products;
 expect(products.maximumArtifactBytes).toBe(products.filesystemBytes);
 expect((policy.partitions.state as{essential?:boolean}).essential).toBeUndefined();
 expect(Object.keys(policy.elastic)).not.toContain("state");
 expect(budget.partitions.state.directory).not.toBe(products.directory);
});
test("development State opens its own partition and Products opens without any layout reconciliation",()=>{
 const opening=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),store=readFileSync(new URL("../../🏪️store/🟦️.ts",import.meta.url),"utf8");
 expect(opening).toContain('image=repositoryPartitionElasticV1(id)?await openRepositoryElasticChargeV1(workspace,id,control,open):await open()');
 expect(opening).toContain('await open(workspace,"state",control)');expect(opening).toContain('parentPolicy:stateChargePolicyV1(workspace,scope.image.root)');
 expect(opening).not.toContain("productsChargePolicyV1");expect(opening).not.toContain("openRepositoryProductsLayoutV1");
 expect(store).toContain("await openRepositoryCachePartitionV1(workspace,id,");
});
