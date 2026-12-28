import {readFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import assert from "node:assert/strict";
const f=JSON.parse(await readFile(new URL("./🧪️package-open-receipt.json",import.meta.url)));
const digest=s=>createHash("sha256").update(Buffer.from(s,"utf8")).digest("hex");
function accepts(receipts, assets, owner, instance) {
  const seen=new Set();
  if(instance.id!==f.instance.id || instance.activationGeneration!==f.instance.activationGeneration) return false;
  for(const r of receipts) {
    const a=assets[r.assetIndex];
    if(!a || seen.has(r.assetIndex) || r.packageId!==owner.packageId || r.componentSha256!==owner.componentSha256 || r.name!==a.name || r.sizeBytes!==Buffer.byteLength(a.utf8) || r.sha256!==digest(a.utf8)) return false;
    seen.add(r.assetIndex);
  }
  return true;
}
const owner={packageId:f.packageId,componentSha256:f.componentSha256};
assert.equal(accepts([f.receipt],f.assets,owner,f.instance),f.expected.original);
assert.equal(accepts([f.receipt],[f.assets[0],f.replacement],owner,f.instance),f.expected.sameNameNewDigest);
assert.equal(accepts([f.receipt],f.assets,{...owner,packageId:"other"},f.instance),f.expected.wrongPackage);
assert.equal(accepts([f.receipt],f.assets,owner,{...f.instance,activationGeneration:5}),f.expected.wrongGeneration);
assert.equal(accepts([{...f.receipt,assetIndex:0}],f.assets,owner,f.instance),f.expected.wrongIndex);
assert.equal(accepts([f.receipt,f.receipt],f.assets,owner,f.instance),f.expected.duplicateReceipt);
console.log("package open receipt fixture verified");
