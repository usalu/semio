import * as m from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧮️commitment/🟦️.ts";
const max=12349079552, fs=12348030976;
for(const k of Object.keys(m).filter(k=>/Commitment|Sparse/.test(k))) console.log(k);
console.log("cost",(m as any).nativeImageCommitmentRequestCostBytesV1(max),"max",max);
console.log("hostCharge",(m as any).hostCommitmentChargeBytesV1?.(max));
