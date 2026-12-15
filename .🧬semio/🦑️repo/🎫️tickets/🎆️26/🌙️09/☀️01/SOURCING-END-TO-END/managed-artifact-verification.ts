import { strict as assert } from "node:assert";
import { join } from "node:path";
import { withSourcingAcceptanceSourceV1, type SourcingAcceptanceCutV1 } from "./sourcing-acceptance-source.ts";

type Layout = ReturnType<typeof import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/🟦️.ts").serveInstanceLayoutV1>;
type Lease = NonNullable<ReturnType<typeof import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/🟦️.ts").readServeInstanceLeaseV1>>;
type Receipt = ReturnType<typeof import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts").readActivationReceipt>;

/** 🔐️ Verifies the exact served component artifacts while the selected source is held. */
export function managedArtifactVerifier(root:string,cut:SourcingAcceptanceCutV1,layout:Layout,lease:Lease,receipt:Receipt,retainedSourceRoot?:string):()=>Promise<string>{
 return async()=>{
  const activation=join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation"),plugin=join(activation,"../../🔌️plugin");
  const [{readActivationReceipt,preparedComponentVerdict},{stagedComponentFacts},{activationComponentDigestV1},{moduleDirectoryName},{runtimeCatalogBuildInventoryV1},{readServeInstanceLeaseV1}]=await Promise.all([
   import(join(activation,"🟦️.ts")),import(join(activation,"🔍️freshness/🟦️.ts")),import(join(activation,"🔖️identity/🟦️.ts")),import(join(plugin,"📇️registry/📦️deployment/🟦️.ts")),import(join(plugin,"📇️registry/📖️catalog-view/🟦️.ts")),import(join(activation,"🪪️instance/🟦️.ts")),
  ]);
  assert.deepEqual(readServeInstanceLeaseV1(layout),lease,"Managed serve lease changed");
  assert.deepEqual(readActivationReceipt(layout.activation),receipt,"Managed activation receipt changed");
  const directories=runtimeCatalogBuildInventoryV1().moduleDirectories;
  return withSourcingAcceptanceSourceV1(root,cut,async({sourceRoot,ingressSha256})=>{
   if(retainedSourceRoot!==undefined)assert.equal(sourceRoot,retainedSourceRoot,"Held source root differs");
   for(const row of receipt.plugins){
    const verdict=preparedComponentVerdict(stagedComponentFacts(layout.modules,row.pluginId,sourceRoot),{});
    assert.equal(verdict.kind,"prepared",`${row.pluginId}: ${verdict.detail??"not prepared"}`);
    assert.ok(row.sourceContentSha256&&/^[a-f0-9]{64}$/u.test(row.sourceContentSha256),`${row.pluginId} source identity required`);
    const directory=join(layout.modules,moduleDirectoryName(row.pluginId,directories));
    assert.equal(await activationComponentDigestV1(directory,AbortSignal.timeout(60_000)),row.artifactSha256,`${row.pluginId} served bytes differ from the instance receipt`);
   }
   assert.deepEqual(readServeInstanceLeaseV1(layout),lease,"Managed serve lease changed during artifact verification");
   assert.deepEqual(readActivationReceipt(layout.activation),receipt,"Managed activation receipt changed during artifact verification");
   return ingressSha256;
  });
 };
}
