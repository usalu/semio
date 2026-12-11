import {test, expect} from "bun:test";
import {declareBuildTestEnvelopeV1,registerBuildTestLawV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧪️testing/📥️invocation/🟦️.ts";
import {withIssuedResourceControlV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {withRetainedOperationsV1,withRetainedOperationV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🪢️lifetime/🟦️.ts";
import {ProductLaneBusyErrorV1,retryWhileProductLaneBusyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🎯️product/🟦️.ts";
declareBuildTestEnvelopeV1({owner:"lane-retry-diagnostic",maximumElapsedMilliseconds:60000,capabilities:{artifacts:true}});
registerBuildTestLawV1("retry inside actual issued scopes","sdk-fence",original=>withIssuedResourceControlV1(original,"diagnostic:lane-retry",0,async control=>{
 let attempts=0;
 const result=await retryWhileProductLaneBusyV1(()=>withRetainedOperationsV1(control,4,async(token,phase)=>withRetainedOperationV1(token,phase,async()=>{if(++attempts===1)throw new ProductLaneBusyErrorV1(process.env.SEMIO_TEST_ARTIFACT_DIR!,"a".repeat(64),"qaaaaaa","held");return "ok";})),{signal:control.signal});
 expect(attempts).toBe(2);expect(result).toBe("ok");
}));

registerBuildTestLawV1("retained parent catches child and still fails at settlement","sdk-fence",original=>withIssuedResourceControlV1(original,"diagnostic:retained-retry",0,async control=>{
 let attempts=0,produced=false;const busy=new ProductLaneBusyErrorV1(process.env.SEMIO_TEST_ARTIFACT_DIR!,"b".repeat(64),"qbbbbbb","held");
 const result=withRetainedOperationsV1(control,4,async(token,phase)=>retryWhileProductLaneBusyV1(async()=>{if(++attempts===1)return withRetainedOperationV1(token,phase,async()=>{throw busy;});produced=true;return "ok";},{signal:phase.signal}));
 await expect(result).rejects.toBe(busy);expect(attempts).toBe(2);expect(produced).toBe(true);
}));
