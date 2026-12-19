import {sweepLeakedBirthsV1,realLeakedBirthPortsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🥚️leaked-births/🟦️.ts";
import {compactSparseImagesV1,realImageCompactionPortsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🗜️image-compaction/🟦️.ts";
const dryRun=process.argv[2]!=="apply",root=process.cwd(),report=(line:string)=>console.log(line);
await sweepLeakedBirthsV1(root,realLeakedBirthPortsV1(),{dryRun,language:"en",report});
await compactSparseImagesV1(root,realImageCompactionPortsV1(),{dryRun,language:"en",report});
