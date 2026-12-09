import{acquireResourceLease}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>{},yieldContinuation:async()=>{}};
const lease=await acquireResourceLease({directory:process.argv[2]!,resource:process.argv[3]!,mode:"shared",control,signal:control.signal});
process.stdout.write("ready\n");process.stdin.once("data",()=>{lease.release();process.exit(0);});
