import {freemem} from "node:os";
import {remoteExecutionAvailableMegabytesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🌡️load/🟦️.ts";
const start=performance.now(),physical=await remoteExecutionAvailableMegabytesV1(process.env,AbortSignal.timeout(10000));
console.log(JSON.stringify({physicalMegabytes:physical,freePagesMegabytes:Math.floor(freemem()/1048576),milliseconds:performance.now()-start}));
