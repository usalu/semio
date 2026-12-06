import {statfsSync} from "node:fs";
import {resolve} from "node:path";
import {checkoutSnapshotBaseV1,retireCheckoutSnapshotV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const workspace=process.cwd(),base=checkoutSnapshotBaseV1(workspace),floor=14.8*1024**3;
if(workspace!=="/Users/ueli/Documents/semio")throw Error("Unexpected workspace");
for(const id of ["239ce0437020","12a8e4138d88"]){
 const volume=statfsSync(base);
 if(Number(volume.bavail)*Number(volume.bsize)>=floor)break;
 console.log(JSON.stringify({id,retired:await retireCheckoutSnapshotV1({workspace,id})}));
}
