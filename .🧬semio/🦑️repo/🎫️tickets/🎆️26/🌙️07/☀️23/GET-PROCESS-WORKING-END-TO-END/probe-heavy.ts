import {heavyDiskAdmissionV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts";
import {expectedDiskGrowthBytesV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/💽️disk/🟦️.ts";
for(const t of ["os-hub:build-dev:prototype","os-hub:lint"])console.log(t,heavyDiskAdmissionV1("run",[t]),expectedDiskGrowthBytesV1({},"run",heavyDiskAdmissionV1("run",[t]))/2**30);
