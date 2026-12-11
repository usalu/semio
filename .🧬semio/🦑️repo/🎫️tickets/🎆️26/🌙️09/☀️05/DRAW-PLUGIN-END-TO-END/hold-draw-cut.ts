import {resolve} from "node:path";
import {withExistingCheckoutSnapshotV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
const cut=process.argv[2];if(!cut)throw Error("Snapshot root required");const controller=new AbortController();
await withExistingCheckoutSnapshotV1(process.cwd(),resolve(cut),controller.signal,async snapshot=>{process.stdout.write(JSON.stringify(snapshot)+"\n");await new Promise<void>(done=>{process.stdin.resume();process.stdin.once("data",()=>done());process.stdin.once("end",()=>done());});});
