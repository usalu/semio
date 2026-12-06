import {expect,test} from "bun:test";
import {createNxGraphReadLifetimeV1} from "../../../../../../💾️storage/🔒️enforcement/🔌️nx/📦️graph/👓️reading/🟦️.ts";
import {createSelectedSdkAdmissionV1,selectedSdkAdmissionOfV1} from "../🟦️.ts";
import schema from "../../../🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.$defs.SdkReadPolicyV1.const;

test("neutral concurrent selected sdk reads queue below the shared reader limit instead of overflowing it",async()=>{
 const readers=createNxGraphReadLifetimeV1(),admission=selectedSdkAdmissionOfV1("shared-namespace",policy.maximumInFlightOperations);
 expect(selectedSdkAdmissionOfV1("shared-namespace",1)).toBe(admission);expect(policy.maximumInFlightOperations).toBeLessThan(policy.maximumPendingOperations);
 let resume!:()=>void,peak=0,running=0;const gate=new Promise<void>(accept=>{resume=accept;}),signal=new AbortController().signal;
 const reads=Array.from({length:policy.maximumPendingOperations*3},()=>admission.run(signal,()=>readers.accept(async()=>{running++;peak=Math.max(peak,running);await gate;running--;return 1;})));
 await new Promise(done=>setTimeout(done,10));expect(peak).toBe(policy.maximumInFlightOperations);
 resume();expect((await Promise.all(reads)).length).toBe(policy.maximumPendingOperations*3);expect(await readers.close()).toEqual([]);
});

test("neutral queued selected sdk reads leave the queue when their caller aborts",async()=>{
 const admission=createSelectedSdkAdmissionV1(1),abort=new AbortController();let resume!:()=>void;const gate=new Promise<void>(accept=>{resume=accept;});
 const first=admission.run(new AbortController().signal,()=>gate),queued=admission.run(abort.signal,async()=>2),reason=Error("stop");abort.abort(reason);
 await expect(queued).rejects.toBe(reason);resume();await first;expect(await admission.run(new AbortController().signal,async()=>3)).toBe(3);
});
