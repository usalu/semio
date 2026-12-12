import {measureNativeImageCommitmentV1,nativeImageCommitmentRowCostV1,NATIVE_IMAGE_COMMITMENT_V1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧮️commitment/🟦️.ts";
const r=measureNativeImageCommitmentV1("/Users/ueli/Library/Caches/semio/state/3f08bbea/b");
const G=1024**3,g=(n:number)=>(n/G).toFixed(1);
console.log("host",g(r.hostCapacityBytes),"free",g(r.hostFreeBytes),"allocated",g(r.allocatedBytes),"declared",g(r.declaredBytes),"committed",g(r.committedBytes),"ceiling",g(r.ceilingBytes),"room",g(r.roomBytes),"growthReserve",g(NATIVE_IMAGE_COMMITMENT_V1.growthReserveBytes),"reserve",g(NATIVE_IMAGE_COMMITMENT_V1.reserveFloorBytes),NATIVE_IMAGE_COMMITMENT_V1.reservePercent,NATIVE_IMAGE_COMMITMENT_V1.overcommitPercent);
for(const x of r.rows)console.log(x.id,"decl",g(x.capacityBytes),"alloc",g(x.allocatedBytes),"cost",g(nativeImageCommitmentRowCostV1(x)));
