/** 🧒️ A second process on the store of the test, with rules of its own that keep more room free: it sweeps, announces a write and collects, then says how many bytes its rules would leave. */
import {CAS_POLICY_V1} from "../../../🧬️schema/🟦️.ts";
import {createCasGuardV1} from "../../🟦️.ts";

const {root,home,capBytes,heldBytes}=JSON.parse(process.argv[2]!) as {root:string;home:string;capBytes:number;heldBytes:number};
const guard=createCasGuardV1({root,home,policy:{...CAS_POLICY_V1,capBytes,minimumCapBytes:1,minAgeMs:1000},partition:()=>undefined,usage:async()=>heldBytes});
await guard.sweep();
await guard.admit(1);
await guard.settle();
console.log("done");
process.exit(0);
