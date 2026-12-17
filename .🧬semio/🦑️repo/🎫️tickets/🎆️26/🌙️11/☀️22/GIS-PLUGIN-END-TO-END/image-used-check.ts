import {strict as assert} from "node:assert";
import {nativeImageVolumeUsedBytesSyncV1,nativeImageVolumeUsedBytesV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/⚖️availability/📏️usage/🟦️.ts";
const volume={blocks:100,bfree:35,bsize:4096};
assert.equal(nativeImageVolumeUsedBytesSyncV1("/",volume,"linux"),65*4096);
assert.equal(await nativeImageVolumeUsedBytesV1("/",volume,"linux"),65*4096);
assert.equal(nativeImageVolumeUsedBytesSyncV1("/",{...volume,bfree:101},"linux"),undefined);
assert.equal(nativeImageVolumeUsedBytesSyncV1("/",volume,"darwin",()=>undefined),undefined);
await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🖼️image-slack/🟦️.ts");
