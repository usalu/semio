import {captureCheckoutSnapshotV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {mkdirSync,rmSync} from "node:fs";
import {join} from "node:path";
const lean=process.argv[2]==="lean",dir=join("/Users/ueli/Documents/semio/.cache/scratch","snapmeasure-"+process.argv[2]);
rmSync(dir,{recursive:true,force:true});mkdirSync(dir,{recursive:true});
const t=performance.now();
const s=await captureCheckoutSnapshotV1({workspace:"/Users/ueli/Documents/semio",state:join(dir,"state"),environment:{SEMIO_LAND_CACHE:join(dir,"base"),SEMIO_LANGUAGE:"en"},churn:"tolerant",settle:false,omitGeneratedOutputs:lean,retention:{minimumFreeBytes:0,maximumTotalBytes:1e12},observation:{settleMilliseconds:0}});
console.log(process.argv[2],JSON.stringify({files:s.files,mib:Math.round(s.bytes/1048576),seconds:Math.round((performance.now()-t)/100)/10,attempts:s.attempts}));
rmSync(dir,{recursive:true,force:true});
