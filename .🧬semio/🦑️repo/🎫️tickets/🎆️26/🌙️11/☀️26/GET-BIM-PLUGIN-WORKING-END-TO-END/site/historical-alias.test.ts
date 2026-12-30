import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { deriveHistoricalAliasesV1 } from "./historical-alias.mjs";
const sha=(x:Buffer|string)=>createHash("sha256").update(x).digest("hex");
test("historical aliases require pinned inventory, cohort, descriptor and exact asset bytes",async()=>{
 const asset=Buffer.from("historical bytes"), path="old.1234567890abcdef/asset", full=sha(asset), prefix=full.slice(0,16);
 const baselineBytes=Buffer.from(JSON.stringify({schema:"bim-pages-checkout/v1",committedTrees:["old.1234567890abcdef"],currentTrees:[],files:[{path,bytes:asset.length,sha256:full}]}));
 const releaseBytes=Buffer.from(JSON.stringify({trees:["/old.1234567890abcdef/"],large:{["/"+path]:prefix}}));
 const args={baselineBytes,baselineSha256:sha(baselineBytes),releaseBytes,releaseSha256:sha(releaseBytes),cohort:"committed",readAsset:async()=>asset};
 expect(await deriveHistoricalAliasesV1(args)).toEqual({aliases:{[prefix]:full},paths:{["/"+path]:full}});
 for (const changed of [{baselineSha256:"0".repeat(64)},{releaseSha256:"0".repeat(64)},{cohort:"current"},{readAsset:async()=>Buffer.from("tampered")},{releaseBytes:Buffer.from("{}") }]) await expect(deriveHistoricalAliasesV1({...args,...changed})).rejects.toThrow();
});
