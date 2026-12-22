import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
const processRoot=resolve("🧰️framework/🔨️modules/🏃️process");
test("the retained stage receipt reopens read-only across this real reboot",async()=>{
 const issuer=await import(processRoot+"/🧭️routing/📥️invocation/🏃️process/🟦️.ts");
 const {readPublishedNativeFundedStageReceiptV1,requireNativeFundedStageReceiptUnchangedV1}=await import(processRoot+"/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🧾️funded-receipt/🟦️.ts");
 const directory="/Users/ueli/.l/3f08/x/p-16c1dec9",raw=readFileSync(directory+"/image.json"),receipt=JSON.parse(raw.toString());
 await issuer.withScriptProcessEnvelope(issuer.createScriptProcessEnvelope({version:1,owner:"test:funded-reboot",maximumElapsedMilliseconds:20000},{},Date.now()),async original=>{const control=issuer.createIssuedResourceControlV1(original,"native-image:funded-reboot-proof",20000);const staged=await readPublishedNativeFundedStageReceiptV1(directory,directory+"/fixed.dmg",receipt,control);expect(staged?.publication.receiptSha256).toBe(receipt.fundedStageReceipt.receiptSha256);requireNativeFundedStageReceiptUnchangedV1(staged!);expect(readFileSync(directory+"/image.json").equals(raw)).toBe(true);});
});
