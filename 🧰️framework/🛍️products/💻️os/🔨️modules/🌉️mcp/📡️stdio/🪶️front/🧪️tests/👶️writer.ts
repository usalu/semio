/** 👶️ Another process on the same claim: a publisher that queues for it exclusively and says when it got it, or a reader that holds it shared until its input ends. */
import {randomBytes} from "node:crypto";
import {acquireQueuedResourceLease} from "../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";

const [directory,resource,mode]=process.argv.slice(2) as[string,string,"shared"|"exclusive"];
process.stdout.write("asking\n");
const lease=await acquireQueuedResourceLease({directory,resource,mode,owner:randomBytes(8).toString("hex"),signal:new AbortController().signal});
process.stdout.write("acquired\n");
if(mode==="shared")await new Promise(done=>process.stdin.on("end",done).resume());
lease.release();
